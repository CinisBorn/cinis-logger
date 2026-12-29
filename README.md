# Description

A simple file-based logging crate.

This project was originally created for my personal web server. It is intended to provide basic logging functionality rather than a production-ready logging solution. It does not include advanced log management features such as log rotation, compression, or retention policies.

# Features

This crate provides a `LogFile` type for managing log files.

- **Daily log files:** A new log file is created each day, using the current date as its filename.
- **Buffered logging:** Callers can push `Record`s into the `LogFile`'s internal buffer.
- **Automatic flushing:** When the buffer reaches its capacity, all buffered records are automatically written to the log file.
