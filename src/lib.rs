/// The available message log levels. 
/// 
/// By default, the `Warn` variant is used 
/// if the caller doesn't set any value to [`Record`].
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

/// A log record.
/// 
/// This is the main type of crate. It contains
/// information about the record content such as
/// `message`, `date` and log `level`. 
pub struct Record {
    level: LogLevel, 
    date: String,
    message: String
}

impl Default for Record {
    fn default() -> Self {
        Self::new()
    }
}

impl Record {
    pub fn new() -> Self {
        Self {
            level: LogLevel::default(),
            date: String::default(),
            message: String::default()
        }
    }
}