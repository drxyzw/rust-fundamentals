//! This module contains the configuration options for the application.
//! 

pub enum LogLevel {
    Debug,
    Info,
    Warn,
    Error,
}

pub enum LogOutput {
    Stdout,
    Stderr,
    File(String),
}

/// This struct contains hte configuration options for controlling logging.
/// # Examples:
/// ```
/// use CLI_UTILS::config::Logging;
/// let config = Logging::new();
/// ```
/// 
/// Create a new logging' struct with custom variables:
/// ```
/// use CLI_UTILS::config::{Logging, LogLevel, LogOutput};
/// //let config = Logging {
/// //    enabled: true,
/// //    level: LogLevel::Debug,
/// //    destination: LogOutput::File("log.txt".to_string()),
/// //};
/// let mut config = Logging::new();
/// config.enabled = true;
/// config.level = LogLevel::Debug;
/// config.destination = LogOutput::File("log.txt".to_string());
/// let internal_int0 = config.get_internal_int();
/// config.set_internal_int(10);
/// let internal_int = config.get_internal_int();
/// ```
pub struct Logging {
    pub enabled: bool,
    pub level: LogLevel,
    pub destination: LogOutput,
    internal_int: i64,
}

impl Logging {
    pub fn new() -> Self {
        Self {
            enabled: false,
            level: LogLevel::Info,
            destination: LogOutput::Stdout,
            internal_int: 0,
        }
    }
    pub fn get_internal_int(&self) -> i64 {
        self.internal_int
    }
    pub fn set_internal_int(&mut self, x: i64) {
        self.internal_int = x;
    }
}
/// struct User to mamage a user as a struct
/// # Examples:
/// ```
/// use CLI_UTILS::config::User;
/// let mut user = User::new("John".to_string(), 90);
/// user.set_member_id(120, None);
/// ```
pub struct User {
    pub name: String,
    pub age: u64,
    member_id: u64,
}

impl User {
    const MIN_MEMBER_ID: u64 = 100; // associated constant
    // associated function
    pub fn new(name: String, age: u64) -> Self {
        Self {
            name: name,
            age: age,
            member_id: User::MIN_MEMBER_ID,
        }
    }
    // associated function
    pub fn get_member_id(&self) -> u64 {
        self.member_id
    }
    // associated function
    pub fn set_member_id(&mut self, member_id: u64, contain_offset: Option<bool>) {
        match contain_offset {
            Some(contain_offset) => {
                if contain_offset {
                    self.member_id = member_id;
                } else {
                    self.member_id = member_id + User::MIN_MEMBER_ID
                }
            },
            None => self.member_id = member_id + User::MIN_MEMBER_ID,
        };
    }
}