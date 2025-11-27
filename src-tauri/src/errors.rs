use serde::{Deserialize, Serialize};

/// Structured error types for better error handling and user feedback
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "details")]
pub enum AppError {
    /// PEM file not found at the specified path
    PemFileNotFound {
        path: String,
        suggestion: String,
    },
    /// Failed to fix PEM file permissions
    PermissionFixFailed {
        path: String,
        error: String,
        manual_instructions: String,
    },
    /// Host is unreachable
    HostUnreachable {
        host: String,
        error: String,
        last_connected_at: Option<String>,
    },
    /// Configuration file is corrupted
    CorruptedConfig {
        backup_path: String,
        error: String,
    },
    /// Duplicate filenames in file picker
    DuplicateFilenames {
        files: Vec<FileInfo>,
    },
    /// Generic error with message
    Generic {
        message: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileInfo {
    pub filename: String,
    pub full_path: String,
}

impl AppError {
    pub fn pem_not_found(path: &str) -> Self {
        AppError::PemFileNotFound {
            path: path.to_string(),
            suggestion: format!(
                "The PEM file could not be found at '{}'. Please move the PEM file to ~/.ssh/ and update the server entry.",
                path
            ),
        }
    }

    pub fn permission_fix_failed(path: &str, error: &str) -> Self {
        AppError::PermissionFixFailed {
            path: path.to_string(),
            error: error.to_string(),
            manual_instructions: format!(
                "Failed to automatically fix permissions. Please run: chmod 400 '{}'",
                path
            ),
        }
    }

    pub fn host_unreachable(host: &str, error: &str, last_connected_at: Option<String>) -> Self {
        AppError::HostUnreachable {
            host: host.to_string(),
            error: error.to_string(),
            last_connected_at,
        }
    }

    pub fn corrupted_config(backup_path: &str, error: &str) -> Self {
        AppError::CorruptedConfig {
            backup_path: backup_path.to_string(),
            error: error.to_string(),
        }
    }

    pub fn duplicate_filenames(files: Vec<FileInfo>) -> Self {
        AppError::DuplicateFilenames { files }
    }

    pub fn generic(message: &str) -> Self {
        AppError::Generic {
            message: message.to_string(),
        }
    }

    /// Convert to a JSON string for sending to frontend
    pub fn to_json_string(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|_| {
            format!(r#"{{"type":"Generic","details":{{"message":"Unknown error"}}}}"#)
        })
    }
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AppError::PemFileNotFound { path, suggestion } => {
                write!(f, "PEM file not found at '{}'. {}", path, suggestion)
            }
            AppError::PermissionFixFailed { path, error, manual_instructions } => {
                write!(
                    f,
                    "Failed to fix permissions for '{}': {}. {}",
                    path, error, manual_instructions
                )
            }
            AppError::HostUnreachable { host, error, last_connected_at } => {
                if let Some(last_connected) = last_connected_at {
                    write!(
                        f,
                        "Host '{}' is unreachable: {}. Last successful connection: {}",
                        host, error, last_connected
                    )
                } else {
                    write!(f, "Host '{}' is unreachable: {}", host, error)
                }
            }
            AppError::CorruptedConfig { backup_path, error } => {
                write!(
                    f,
                    "Configuration file is corrupted: {}. A backup has been created at '{}'",
                    error, backup_path
                )
            }
            AppError::DuplicateFilenames { files } => {
                write!(f, "Multiple files with the same name found: ")?;
                for (i, file) in files.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{} ({})", file.filename, file.full_path)?;
                }
                Ok(())
            }
            AppError::Generic { message } => write!(f, "{}", message),
        }
    }
}

impl From<AppError> for String {
    fn from(error: AppError) -> Self {
        error.to_json_string()
    }
}
