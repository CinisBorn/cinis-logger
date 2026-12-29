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

use crate::records::{LogLevel, Record};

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
    records: Vec<Record>,
}

impl LogFile {
    pub fn new(path: &str, capacity: usize) -> Self {
        let path = Path::new(path);

        fs::create_dir_all(path).expect("Failed to create missing directories");

        let date = OffsetDateTime::now_utc().date();

        let month = date.month().to_string();
        let day = date.day().to_string();
        let year = date.year().to_string();

        let mut date = [month, day, year].join(" ");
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
            self.file
                .write_all(record.create().as_bytes())
                .expect("Failed to record new log");
        }

        self.records.clear();
    }

    /// Creates a new log record with the specified level and message,
    /// then pushes it into the internal buffer.
    ///
    /// The record is not immediately written to the log file. It remains
    /// buffered until [`flush`](Self::flush) is called.
    ///
    /// # Arguments
    ///
    /// * `level` - The severity or informational level of the record.
    /// * `message` - The content of the log record.
    ///
    /// See more about records at [`Record`]
    pub fn new_record(&mut self, level: LogLevel, message: &str) {
        let mut record = Record::new();

        record.set_level(level);
        record.set_message(message);

        self.push(record);
    }

    /// Creates a new log record and immediately flushes the internal buffer.
    ///
    /// This method is equivalent to calling [`new_record`](Self::new_record)
    /// followed by [`flush`](Self::flush).
    ///
    /// # Arguments
    ///
    /// * `level` - The severity or informational level of the record.
    /// * `message` - The content of the log record.
    ///
    /// See more about records at [`Record`]
    pub fn new_record_and_flush(&mut self, level: LogLevel, message: &str) {
        self.new_record(level, message);
        self.flush();
    }
}

#[cfg(feature = "test")]
impl LogFile {
    /// Random `String` for testing log files.
    ///
    /// The random `String` is used as file name
    /// for temporary file creation.
    fn generate_random_string() -> String {
        use std::sync::atomic::{AtomicU64, Ordering};
        use std::time::{SystemTime, UNIX_EPOCH};

        let counter: AtomicU64 = AtomicU64::new(0);

        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();

        let counter = counter.fetch_add(1, Ordering::Relaxed);

        format!("{:010x}", timestamp ^ counter as u128)[..16].to_string()
    }

    /// Creates a new [`LogFile`] instance with a given
    /// file path.
    ///
    /// It works like [`LogFile::new`] function but the
    /// file is randomly generated for each new instance.
    ///
    /// Segments are created if missing.
    ///
    /// # Why?
    ///
    /// Each test must have its own file instance for preventing
    /// race conditions while testing.
    ///
    /// The `LogFile::new` creates a file if missing where the file
    /// name is the current date. It means that other threads reuse
    /// the file if it already exists causing problematic behavior.
    ///
    /// This should be used only for debugging purposes.
    pub fn new_with_file(path: &str, capacity: usize) -> (Self, String) {
        let path = Path::new(path);

        fs::create_dir_all(path).expect("Failed to create missing directories");

        let fs_name = Self::generate_random_string();
        let file = OpenOptions::new()
            .create(true)
            .read(true)
            .append(true)
            .open(path.join(&fs_name))
            .expect("Failed to open the log file");

        (
            Self {
                file,
                records: Vec::with_capacity(capacity),
            },
            fs_name,
        )
    }
}

#[cfg(test)]
mod log_file {
    use super::*;
    use crate::records::LogLevel;
    use std::io::{Read, Seek};

    fn read_logs(log: &mut LogFile) -> Vec<String> {
        let mut buf = String::new();

        log.file.seek(std::io::SeekFrom::Start(0)).unwrap();
        log.file.read_to_string(&mut buf).unwrap();

        let mut logs: Vec<&str> = buf.split("\r\n").collect();
        logs.pop().unwrap(); // pops empty string

        logs.iter().map(|item| item.to_string()).collect()
    }

    #[test]
    #[cfg(feature = "test")]
    fn file_is_created() {
        let (log, name) = LogFile::new_with_file("log/", 5);

        assert!(log.file.metadata().unwrap().is_file());

        fs::remove_file(format!("log/{}", name)).unwrap();
    }

    #[test]
    #[cfg(feature = "test")]
    fn write_record() {
        let (mut file, name) = LogFile::new_with_file("log/", 5);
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
            let segments = log.split(" ").collect::<Vec<&str>>().len();

            assert_eq!(segments, 3);
        }

        fs::remove_file(format!("log/{}", name)).unwrap();
    }

    #[test]
    #[cfg(feature = "test")]
    fn flush_in_max_capacity() {
        let (mut log, name) = LogFile::new_with_file("log/", 3);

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

        fs::remove_file(format!("log/{}", name)).unwrap();
    }

    #[test]
    #[cfg(feature = "test")]
    fn new_record_buffers_record() {
        let (mut log, name) = LogFile::new_with_file("log/", 5);

        log.new_record(LogLevel::Debug, "Testing");

        // The record should remain in the internal buffer.
        assert_eq!(log.records.len(), 1);

        // The record should not have been written yet.
        let logs = read_logs(&mut log);
        assert!(logs.is_empty());

        fs::remove_file(format!("log/{}", name)).unwrap();
    }

    #[test]
    #[cfg(feature = "test")]
    fn new_record_flushes_at_max_capacity() {
        let (mut log, name) = LogFile::new_with_file("log/", 2);

        log.new_record(LogLevel::Debug, "First record");
        log.new_record(LogLevel::Debug, "Second record");

        // The buffer should have been flushed automatically.
        assert!(log.records.is_empty());

        let logs = read_logs(&mut log);

        assert_eq!(logs.len(), 2);
        assert!(logs[0].contains("First record"));
        assert!(logs[1].contains("Second record"));

        fs::remove_file(format!("log/{}", name)).unwrap();
    }

    #[test]
    #[cfg(feature = "test")]
    fn new_record_and_flush() {
        let (mut log, name) = LogFile::new_with_file("log/", 5);

        log.new_record(LogLevel::Debug, "First record");

        // Verify that the first record is still buffered.
        assert_eq!(log.records.len(), 1);

        log.new_record_and_flush(LogLevel::Error, "Second record");

        // Both records should have been flushed.
        assert!(log.records.is_empty());

        let logs = read_logs(&mut log);

        assert_eq!(logs.len(), 2);
        assert!(logs[0].contains("First record"));
        assert!(logs[1].contains("Second record"));

        fs::remove_file(format!("log/{}", name)).unwrap();
    }
}
