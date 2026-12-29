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
use std::fmt::Display;

use time::OffsetDateTime;

/// The available message log levels.
///
/// By default, the `Warn` variant is used
/// if the caller doesn't set any value to [`Record`].
#[derive(Debug, Default)]
pub enum LogLevel {
    /// Important events describing
    /// normal application behavior.
    Info,
    /// Something unexpected happened,
    /// but execution can continue.
    #[default]
    Warn,
    /// An operation failed and requires
    /// attention.
    Error,
    /// For debugging application.
    Debug,
}

impl Display for LogLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LogLevel::Warn => write!(f, "WARM"),
            LogLevel::Info => write!(f, "INFO"),
            LogLevel::Debug => write!(f, "DEBUG"),
            LogLevel::Error => write!(f, "ERROR"),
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
    pub level: LogLevel,
    pub message: String,
    time: String,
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
            message: String::default(),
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

    pub(crate) fn create(&self) -> String {
        format!("{}: {} {}\r\n", self.level, self.time, self.message)
    }
}
