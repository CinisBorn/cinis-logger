//! Provides tools for log records manipulation.
//! 
//! The main type of this module is `Record` that
//! contains necessary information about the 
//! content it will write out on log file.
//! 
//! This module provides the `LogLevel` type
//! for classification of log record.
//! 
//! In the present moment, a record consists
//! only of a log level, a message and the
//! current time in UTC.
//! 
//! A log is similar to:
//! 
//! `[ Warn ] message 13:56:16.0`
use time::OffsetDateTime;

/// The available message log levels. 
/// 
/// By default, the `Warn` variant is used 
/// if the caller doesn't set any value to [`Record`].
#[derive(Debug)]
pub enum LogLevel {
    /// Important events describing 
    /// normal application behavior.
    Info,
    /// Something unexpected happened, 
    /// but execution can continue.
    Warn,
    /// An operation failed and requires 
    /// attention.
    Error,
    /// For debugging application.
    Debug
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
            LogLevel::Info => "INFO".to_string(),
            LogLevel::Warn => "Warn".to_string(),
            LogLevel::Error => "Error".to_string(),
            LogLevel::Debug => "DEBUG".to_string()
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

    /// Sets the level of record. 
    /// 
    /// See [`LogLevel`] for more information.
    pub fn set_level(&mut self, level: LogLevel) {
        self.level = level;
    }

    /// Sets the message of record.
    pub fn set_message(&mut self, message: &str) {
        self.message = message.to_owned()
    }

    pub fn create(&self) -> String {
        format!(
            "{}: {} {}\r\n", 
            self.level.to_string(), 
            self.time, 
            self.message
        )
    }
}