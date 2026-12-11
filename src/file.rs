//! Provides tools for log file management.
//! 
//! The main type of this module is [`LogFile`]. 
//! 
//! `LogFile` is an instance of a regular log file
//! containing necessary metadata for log file handling.

use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::Path;

use time::OffsetDateTime;

use crate::records::Record;

/// The current log file. Every day a new log file is
/// created with the name of current date.
/// 
/// The caller must to pass a `path` for creating a
/// new file every day.
/// 
/// It contains a buffer of [`Record`]s that will
/// recorded on file log.
#[derive(Debug)]
pub struct LogFile {
    file: File,
    records: Vec<Record>
}

impl LogFile {
    pub fn new(path: &str, capacity: usize) -> Self {
        let path = Path::new(path);
        
        fs::create_dir_all(path)
            .expect("Failed to create missing directories");
        
        let date = OffsetDateTime::now_utc().date();
        
        let month = date.month().to_string();
        let day = date.day().to_string();
        let year = date.year().to_string();

        let mut date = vec![month, day, year].join(" ");
        date.push_str(".log");

        let file = OpenOptions::new()
            .create(true)
            .read(true)
            .append(true)
            .open(path.join(date))
            .expect("Failed to open the log file");

        Self { 
            file, 
            records: Vec::with_capacity(capacity), 
        }
    }

    /// Push a record to the internal buffer.
    /// 
    /// This function will automatically call
    /// [`LogFile::flush`] once the buffer
    /// length exceeds the buffer capacity.
    /// 
    /// ```no_run
    /// # use cinis_logger::file::LogFile;
    /// # use cinis_logger::records::Record;
    /// # fn main() {
    /// let mut log = LogFile::new("log/", 3); // the "3" is the buffer capacity.
    /// 
    /// log.push(Record::new()); // it will not flush
    /// log.push(Record::new()); // it will not flush
    /// log.push(Record::new()); // it will flush
    /// # }
    /// ```
    pub fn push(&mut self, record: Record) {
        self.records.push(record);

        if self.records.len() >= self.records.capacity() {
            self.flush();
        }
    }

    /// Writes out all buffered records
    /// on log file.
    /// 
    /// It may block the thread until the
    /// operation is finished.
    /// 
    /// # Panics
    /// 
    /// Panics if any adjancet I/O error occurs.
    pub fn flush(&mut self) {
        for record in &self.records {
            self
                .file
                .write_all(record.create().as_bytes())
                .expect("Failed to record new log");
        }

        self.records.clear();
    }
}

#[cfg(test)]
mod log_file {
    use super::*;
    use std::io::{Read, Seek};
    use crate::{records::LogLevel};

    fn read_logs(log: &mut LogFile) -> Vec<String> {
        let mut buf = String::new();
        
        log.file.seek(std::io::SeekFrom::Start(0)).unwrap();
        log.file.read_to_string(&mut buf).unwrap();
        
        let mut logs: Vec<&str> = buf.split("\r\n").collect();
        logs.pop().unwrap(); // pops empty string

        logs.iter().map(|item| item.to_string()).collect()
    }

    #[test]
    fn file_is_created() {
        let log = LogFile::new("log/", 5);
        
        assert!(log
            .file
            .metadata()
            .unwrap()
            .is_file()
        );
    }

    #[test]
    fn write_record() {
        let mut file = LogFile::new("log/", 5);
        let mut recd = Record::default();

        recd.set_level(LogLevel::Debug);
        recd.set_message("Testing");

        file.push(recd);
        file.flush();
        
        file.file.seek(std::io::SeekFrom::Start(0)).unwrap();
        
        let mut buf = String::new();
        file.file.read_to_string(&mut buf).unwrap();
        
        let mut logs: Vec<&str> = buf.split("\r\n").collect();
        logs.pop().unwrap(); // pops empty string
        
        for log in logs {
            let segments = log
                .split(" ")
                .collect::<Vec<&str>>()
                .len();

            assert_eq!(segments, 3);
        } 
    }

    #[test]
    fn flush_in_max_capacity() {
        let mut log = LogFile::new("log/", 3);

        log.push(Record::new());
        log.push(Record::new());
        log.push(Record::new());

        let logs = read_logs(&mut log);

        assert_eq!(logs.len(), 3);

        log.push(Record::new());
        log.push(Record::new());
        
        let logs = read_logs(&mut log);
        
        assert_eq!(logs.len(), 3);
        
        log.push(Record::new());
        
        let logs = read_logs(&mut log);
        assert_eq!(logs.len(), 6);
    }
}