use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::Path;
use time::OffsetDateTime;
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
    pub fn new(path: &str) -> Self {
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
            .append(true)
            .open(path.join(date))
            .expect("Failed to open the log file");

        Self { file, records: Vec::new() }
    }

    /// Push a record to the internal buffer.
    pub fn push(&mut self, record: Record) {
        self.records.push(record);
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

/// The available message log levels. 
/// 
/// By default, the `Warn` variant is used 
/// if the caller doesn't set any value to [`Record`].
#[derive(Debug)]
pub enum LogLevel {
    /// Operation level may be used for general operations
    /// where it's not an warn or error.
    Operation,
    /// Warn level may be used for exposing
    /// information about internal issue 
    /// it's not an error.
    Warn,
    /// Error level may be used for critical
    /// errors such as panicking.
    Error
}

impl Default for LogLevel {
    fn default() -> Self {
        Self::Warn
    }
}

impl LogLevel {
    /// Converts a `LogLevel` variant into a
    /// capitalized [`String`].
    pub fn to_string(&self) -> String {
        match self {
            LogLevel::Operation => "Operation".to_string(),
            LogLevel::Warn => "Warn".to_string(),
            LogLevel::Error => "Error".to_string()
        }
    }
}

/// A log record.
/// 
/// This is the main type of crate. It contains
/// information about the record content such as
/// `message`, `date` and log `level`. 
#[derive(Debug)]
pub struct Record {
    level: LogLevel, 
    time: String,
    message: String
}

impl Default for Record {
    fn default() -> Self {
        Self::new()
    }
}

impl Record {
    fn time() -> String {
        OffsetDateTime::now_utc()
            .time()
            .truncate_to_second()
            .to_string()
    }
    
    pub fn new() -> Self {
        Self {
            level: LogLevel::default(),
            time: Self::time(),
            message: String::default()
        }
    }

    pub fn create(&self) -> String {
        format!(
            "[ {} ] {} {}", 
            self.level.to_string(), 
            self.time, 
            self.message
        )
    }
}

#[cfg(test)]
mod log_file {
    use super::*;

    #[test]
    fn file_is_created() {
        let log = LogFile::new("log/");
        
        assert!(log
            .file
            .metadata()
            .unwrap()
            .is_file()
        );
    }
}