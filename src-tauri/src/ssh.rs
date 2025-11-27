use std::fs;
use std::path::Path;
use std::os::unix::fs::PermissionsExt;
use std::process::Command;
use std::time::Instant;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PemFile {
    pub filename: String,
    pub path: String,
    pub permissions: String,
    pub is_valid: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionTestResult {
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_time: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

pub struct SSHManager;

impl SSHManager {
    /// Validates that a PEM file exists at the given path
    pub fn validate_pem_path(path: &str) -> Result<(), String> {
        let pem_path = Path::new(path);
        
        if !pem_path.exists() {
            return Err(format!(
                "PEM file not found at: {}. Please move the PEM file to ~/.ssh/ and update the server entry.",
                path
            ));
        }
        
        if !pem_path.is_file() {
            return Err(format!("Path is not a file: {}", path));
        }
        
        Ok(())
    }
    
    /// Checks and fixes PEM file permissions to 400 (read-only for owner)
    pub fn fix_pem_permissions(path: &str) -> Result<(), String> {
        let pem_path = Path::new(path);
        
        // First validate the file exists
        Self::validate_pem_path(path)?;
        
        // Get current permissions
        let metadata = fs::metadata(pem_path)
            .map_err(|e| format!("Failed to read file metadata: {}", e))?;
        
        let current_perms = metadata.permissions();
        let current_mode = current_perms.mode();
        
        // Check if permissions are already 400 (0o400 in octal)
        // We check the last 9 bits (user, group, other permissions)
        let permission_bits = current_mode & 0o777;
        
        if permission_bits != 0o400 {
            // Set permissions to 400 (read-only for owner)
            let mut new_perms = current_perms;
            new_perms.set_mode(0o400);
            
            fs::set_permissions(pem_path, new_perms)
                .map_err(|e| {
                    format!(
                        "Failed to set permissions to 400: {}. Please run manually: chmod 400 '{}'",
                        e, path
                    )
                })?;
        }
        
        Ok(())
    }
    
    /// Checks if PEM file has correct permissions (400)
    pub fn check_pem_permissions(path: &str) -> Result<bool, String> {
        let pem_path = Path::new(path);
        
        let metadata = fs::metadata(pem_path)
            .map_err(|e| format!("Failed to read file metadata: {}", e))?;
        
        let perms = metadata.permissions();
        let mode = perms.mode();
        let permission_bits = mode & 0o777;
        
        Ok(permission_bits == 0o400)
    }
    
    /// Builds an SSH command string for connecting to a server
    #[allow(dead_code)]
    pub fn build_ssh_command(
        pem_path: &str,
        user: &str,
        host: &str,
        port: u16,
    ) -> String {
        if port == 22 {
            format!("ssh -i {} {}@{}", pem_path, user, host)
        } else {
            format!("ssh -i {} -p {} {}@{}", pem_path, port, user, host)
        }
    }
    
    /// Builds an SSH command for connection testing with timeout
    #[allow(dead_code)]
    pub fn build_test_command(
        pem_path: &str,
        user: &str,
        host: &str,
        port: u16,
    ) -> String {
        let base_cmd = if port == 22 {
            format!("ssh -i {} {}@{}", pem_path, user, host)
        } else {
            format!("ssh -i {} -p {} {}@{}", pem_path, port, user, host)
        };
        
        format!("{} -o BatchMode=yes -o ConnectTimeout=5 exit", base_cmd)
    }
    
    /// Tests SSH connection to a server
    pub fn test_connection(
        pem_path: &str,
        user: &str,
        host: &str,
        port: u16,
    ) -> ConnectionTestResult {
        // First validate PEM file exists
        if let Err(e) = Self::validate_pem_path(pem_path) {
            return ConnectionTestResult {
                success: false,
                response_time: None,
                error: Some(e),
            };
        }
        
        // Check and fix permissions
        if let Err(e) = Self::fix_pem_permissions(pem_path) {
            return ConnectionTestResult {
                success: false,
                response_time: None,
                error: Some(e),
            };
        }
        
        // Build test command with BatchMode and ConnectTimeout
        let mut cmd = Command::new("ssh");
        cmd.arg("-i")
            .arg(pem_path)
            .arg("-o")
            .arg("BatchMode=yes")
            .arg("-o")
            .arg("ConnectTimeout=5");
        
        if port != 22 {
            cmd.arg("-p").arg(port.to_string());
        }
        
        cmd.arg(format!("{}@{}", user, host))
            .arg("exit");
        
        // Measure response time
        let start = Instant::now();
        let output = cmd.output();
        let duration = start.elapsed();
        
        match output {
            Ok(output) => {
                if output.status.success() {
                    ConnectionTestResult {
                        success: true,
                        response_time: Some(duration.as_millis() as u64),
                        error: None,
                    }
                } else {
                    let error_msg = String::from_utf8_lossy(&output.stderr);
                    ConnectionTestResult {
                        success: false,
                        response_time: None,
                        error: Some(error_msg.to_string()),
                    }
                }
            }
            Err(e) => ConnectionTestResult {
                success: false,
                response_time: None,
                error: Some(format!("Failed to execute SSH command: {}", e)),
            },
        }
    }
    
    /// Scans the ~/.ssh/ directory for PEM files
    pub fn scan_ssh_directory() -> Result<Vec<PemFile>, String> {
        let home_dir = dirs::home_dir()
            .ok_or_else(|| "Could not determine home directory".to_string())?;
        
        let ssh_dir = home_dir.join(".ssh");
        
        if !ssh_dir.exists() {
            return Ok(Vec::new());
        }
        
        let entries = fs::read_dir(&ssh_dir)
            .map_err(|e| format!("Failed to read .ssh directory: {}", e))?;
        
        let mut pem_files = Vec::new();
        
        for entry in entries {
            let entry = entry.map_err(|e| format!("Failed to read directory entry: {}", e))?;
            let path = entry.path();
            
            // Check if it's a file and has .pem extension
            if path.is_file() {
                if let Some(extension) = path.extension() {
                    if extension == "pem" {
                        let filename = path.file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("unknown")
                            .to_string();
                        
                        let path_str = path.to_str()
                            .ok_or_else(|| "Invalid path encoding".to_string())?
                            .to_string();
                        
                        // Check permissions
                        let metadata = fs::metadata(&path)
                            .map_err(|e| format!("Failed to read file metadata: {}", e))?;
                        
                        let perms = metadata.permissions();
                        let mode = perms.mode();
                        let permission_bits = mode & 0o777;
                        
                        let permissions = format!("{:o}", permission_bits);
                        let is_valid = permission_bits == 0o400;
                        
                        pem_files.push(PemFile {
                            filename,
                            path: path_str,
                            permissions,
                            is_valid,
                        });
                    }
                }
            }
        }
        
        Ok(pem_files)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_ssh_command_default_port() {
        let cmd = SSHManager::build_ssh_command(
            "/path/to/key.pem",
            "ubuntu",
            "example.com",
            22,
        );
        assert_eq!(cmd, "ssh -i /path/to/key.pem ubuntu@example.com");
    }

    #[test]
    fn test_build_ssh_command_custom_port() {
        let cmd = SSHManager::build_ssh_command(
            "/path/to/key.pem",
            "ubuntu",
            "example.com",
            2222,
        );
        assert_eq!(cmd, "ssh -i /path/to/key.pem -p 2222 ubuntu@example.com");
    }

    #[test]
    fn test_build_test_command() {
        let cmd = SSHManager::build_test_command(
            "/path/to/key.pem",
            "ubuntu",
            "example.com",
            22,
        );
        assert!(cmd.contains("-o BatchMode=yes"));
        assert!(cmd.contains("-o ConnectTimeout=5"));
        assert!(cmd.contains("exit"));
    }
}
