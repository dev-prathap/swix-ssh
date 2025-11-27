use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use chrono::Utc;
use regex::Regex;

/// Secure logging system that excludes PEM paths and sensitive data
pub struct SecureLogger {
    log_dir: PathBuf,
    current_log_file: PathBuf,
    max_log_size: u64,
    max_log_files: usize,
}

impl SecureLogger {
    /// Creates a new secure logger instance
    pub fn new() -> Result<Self, String> {
        let home_dir = dirs::home_dir()
            .ok_or_else(|| "Could not determine home directory".to_string())?;
        
        let log_dir = home_dir.join(".config").join("swixx-ssh").join("logs");
        
        // Create logs directory if it doesn't exist
        if !log_dir.exists() {
            fs::create_dir_all(&log_dir)
                .map_err(|e| format!("Failed to create logs directory: {}", e))?;
        }
        
        // Create or get current log file
        let current_log_file = log_dir.join("app.log");
        
        let logger = SecureLogger {
            log_dir,
            current_log_file,
            max_log_size: 10 * 1024 * 1024, // 10 MB
            max_log_files: 5,
        };
        
        // Perform log rotation if needed
        logger.rotate_if_needed()?;
        
        Ok(logger)
    }
    
    /// Logs a message with the specified level
    pub fn log(&self, level: LogLevel, message: &str) -> Result<(), String> {
        // Sanitize the message to remove sensitive data
        let sanitized = self.sanitize_message(message);
        
        // Format log entry
        let timestamp = Utc::now().to_rfc3339();
        let log_entry = format!("[{}] [{}] {}\n", timestamp, level.as_str(), sanitized);
        
        // Write to log file
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.current_log_file)
            .map_err(|e| format!("Failed to open log file: {}", e))?;
        
        file.write_all(log_entry.as_bytes())
            .map_err(|e| format!("Failed to write to log file: {}", e))?;
        
        // Check if rotation is needed after writing
        self.rotate_if_needed()?;
        
        Ok(())
    }
    
    /// Sanitizes a message by removing PEM paths and sensitive data
    fn sanitize_message(&self, message: &str) -> String {
        let mut sanitized = message.to_string();
        
        // Remove PEM file paths (anything ending in .pem)
        let pem_path_regex = Regex::new(r#"[/~][\w\-./]*\.pem"#).unwrap();
        sanitized = pem_path_regex.replace_all(&sanitized, "[PEM_PATH_REDACTED]").to_string();
        
        // Remove potential private key content
        let key_content_regex = Regex::new(r"-----BEGIN.*PRIVATE KEY-----[\s\S]*?-----END.*PRIVATE KEY-----").unwrap();
        sanitized = key_content_regex.replace_all(&sanitized, "[PRIVATE_KEY_REDACTED]").to_string();
        
        // Remove potential passwords (common patterns)
        let password_regex = Regex::new(r#"(?i)(password|passwd|pwd)[\s:=]+[\S]+"#).unwrap();
        sanitized = password_regex.replace_all(&sanitized, "$1=[PASSWORD_REDACTED]").to_string();
        
        // Remove SSH key fingerprints
        let fingerprint_regex = Regex::new(r"[0-9a-f]{2}(:[0-9a-f]{2}){15,}").unwrap();
        sanitized = fingerprint_regex.replace_all(&sanitized, "[FINGERPRINT_REDACTED]").to_string();
        
        // Remove absolute paths to home directory (but keep relative structure)
        if let Some(home) = dirs::home_dir() {
            if let Some(home_str) = home.to_str() {
                sanitized = sanitized.replace(home_str, "~");
            }
        }
        
        sanitized
    }
    
    /// Rotates log files if the current log exceeds max size
    fn rotate_if_needed(&self) -> Result<(), String> {
        // Check current log file size
        if let Ok(metadata) = fs::metadata(&self.current_log_file) {
            if metadata.len() > self.max_log_size {
                self.rotate_logs()?;
            }
        }
        
        Ok(())
    }
    
    /// Performs log rotation
    fn rotate_logs(&self) -> Result<(), String> {
        // Delete oldest log if we have too many
        let oldest_log = self.log_dir.join(format!("app.log.{}", self.max_log_files));
        if oldest_log.exists() {
            fs::remove_file(&oldest_log)
                .map_err(|e| format!("Failed to remove oldest log: {}", e))?;
        }
        
        // Rotate existing logs
        for i in (1..self.max_log_files).rev() {
            let old_name = if i == 1 {
                self.current_log_file.clone()
            } else {
                self.log_dir.join(format!("app.log.{}", i - 1))
            };
            
            let new_name = self.log_dir.join(format!("app.log.{}", i));
            
            if old_name.exists() {
                fs::rename(&old_name, &new_name)
                    .map_err(|e| format!("Failed to rotate log file: {}", e))?;
            }
        }
        
        Ok(())
    }
    
    /// Gets the path to the current log file
    #[allow(dead_code)]
    pub fn get_log_path(&self) -> &Path {
        &self.current_log_file
    }
}

/// Log levels
#[derive(Debug, Clone, Copy)]
pub enum LogLevel {
    Info,
    Warning,
    Error,
    Debug,
}

impl LogLevel {
    fn as_str(&self) -> &str {
        match self {
            LogLevel::Info => "INFO",
            LogLevel::Warning => "WARN",
            LogLevel::Error => "ERROR",
            LogLevel::Debug => "DEBUG",
        }
    }
}

use std::sync::{Mutex, Once};

/// Global logger instance
static LOGGER: Mutex<Option<SecureLogger>> = Mutex::new(None);
static INIT: Once = Once::new();

/// Initializes the global logger
pub fn init_logger() -> Result<(), String> {
    let mut result = Ok(());
    
    INIT.call_once(|| {
        match SecureLogger::new() {
            Ok(logger) => {
                if let Ok(mut guard) = LOGGER.lock() {
                    *guard = Some(logger);
                }
            }
            Err(e) => {
                result = Err(e);
            }
        }
    });
    
    result
}

/// Logs an info message
pub fn log_info(message: &str) {
    if let Ok(guard) = LOGGER.lock() {
        if let Some(logger) = &*guard {
            let _ = logger.log(LogLevel::Info, message);
        }
    }
}

/// Logs a warning message
pub fn log_warning(message: &str) {
    if let Ok(guard) = LOGGER.lock() {
        if let Some(logger) = &*guard {
            let _ = logger.log(LogLevel::Warning, message);
        }
    }
}

/// Logs an error message
pub fn log_error(message: &str) {
    if let Ok(guard) = LOGGER.lock() {
        if let Some(logger) = &*guard {
            let _ = logger.log(LogLevel::Error, message);
        }
    }
}

/// Logs a debug message
#[allow(dead_code)]
pub fn log_debug(message: &str) {
    if let Ok(guard) = LOGGER.lock() {
        if let Some(logger) = &*guard {
            let _ = logger.log(LogLevel::Debug, message);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sanitize_pem_paths() {
        let logger = SecureLogger::new().unwrap();
        
        let message = "Failed to read /Users/john/.ssh/mykey.pem";
        let sanitized = logger.sanitize_message(message);
        
        assert!(!sanitized.contains(".pem"));
        assert!(sanitized.contains("[PEM_PATH_REDACTED]"));
    }

    #[test]
    fn test_sanitize_private_key() {
        let logger = SecureLogger::new().unwrap();
        
        let message = "Key content: -----BEGIN RSA PRIVATE KEY-----\nMIIEpAIBAAKCAQEA...\n-----END RSA PRIVATE KEY-----";
        let sanitized = logger.sanitize_message(message);
        
        assert!(!sanitized.contains("BEGIN RSA PRIVATE KEY"));
        assert!(sanitized.contains("[PRIVATE_KEY_REDACTED]"));
    }

    #[test]
    fn test_sanitize_password() {
        let logger = SecureLogger::new().unwrap();
        
        let message = "Connection failed with password: mysecretpass123";
        let sanitized = logger.sanitize_message(message);
        
        assert!(!sanitized.contains("mysecretpass123"));
        assert!(sanitized.contains("[PASSWORD_REDACTED]"));
    }

    #[test]
    fn test_sanitize_home_directory() {
        let logger = SecureLogger::new().unwrap();
        
        if let Some(home) = dirs::home_dir() {
            if let Some(home_str) = home.to_str() {
                let message = format!("Reading file from {}/Documents/test.txt", home_str);
                let sanitized = logger.sanitize_message(&message);
                
                assert!(!sanitized.contains(home_str));
                assert!(sanitized.contains("~/Documents/test.txt"));
            }
        }
    }

    #[test]
    fn test_log_levels() {
        assert_eq!(LogLevel::Info.as_str(), "INFO");
        assert_eq!(LogLevel::Warning.as_str(), "WARN");
        assert_eq!(LogLevel::Error.as_str(), "ERROR");
        assert_eq!(LogLevel::Debug.as_str(), "DEBUG");
    }
}
