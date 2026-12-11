//! Records information on log file with simplicity:
//! ```no_run
//! # use cinis_logger::file::LogFile;
//! # use cinis_logger::records::{ LogLevel, Record };
//! 
//! fn main() {
//!     // "10" is the maximum capacity of internal log file buffer.
//!     // Once the buffer is full, the records are flushed. 
//!     let mut log = LogFile::new("log/", 10);
//!     let mut record = Record::new();
//! 
//!     record.set_level(LogLevel::Error);
//!     record.set_message("Somethin goes wrong...");
//!     
//!     log.push(record); // won't flush until ten record are buffered.
//!     log.flush(); // but you can flush it with flush()
//! }
//! ```
pub mod file;
pub mod records;