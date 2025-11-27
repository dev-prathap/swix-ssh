// SSH config integration module
use std::fs;
use std::path::PathBuf;

/// Represents an SSH config Host entry
#[derive(Debug, Clone)]
pub struct SshConfigEntry {
    pub alias: String,
    pub hostname: String,
    pub user: String,
    pub identity_file: String,
    pub port: u16,
}

impl SshConfigEntry {
    /// Format the entry as SSH config text
    pub fn to_config_text(&self) -> String {
        let mut lines = vec![
            format!("Host {}", self.alias),
            format!("    HostName {}", self.hostname),
            format!("    User {}", self.user),
            format!("    IdentityFile {}", self.identity_file),
        ];
        
        if self.port != 22 {
            lines.push(format!("    Port {}", self.port));
        }
        
        lines.join("\n")
    }
}

/// Get the path to the SSH config file
fn get_ssh_config_path() -> Result<PathBuf, String> {
    let home_dir = dirs::home_dir()
        .ok_or_else(|| "Could not determine home directory".to_string())?;
    Ok(home_dir.join(".ssh").join("config"))
}

/// Read the SSH config file
fn read_ssh_config() -> Result<String, String> {
    let config_path = get_ssh_config_path()?;
    
    if !config_path.exists() {
        return Ok(String::new());
    }
    
    fs::read_to_string(&config_path)
        .map_err(|e| format!("Failed to read SSH config: {}", e))
}

/// Write the SSH config file
fn write_ssh_config(content: &str) -> Result<(), String> {
    let config_path = get_ssh_config_path()?;
    
    // Ensure .ssh directory exists
    if let Some(parent) = config_path.parent() {
        if !parent.exists() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create .ssh directory: {}", e))?;
        }
    }
    
    fs::write(&config_path, content)
        .map_err(|e| format!("Failed to write SSH config: {}", e))
}

/// Check if an alias already exists in the SSH config
pub fn alias_exists(alias: &str) -> Result<bool, String> {
    let config = read_ssh_config()?;
    let host_pattern = format!("Host {}", alias);
    Ok(config.lines().any(|line| line.trim() == host_pattern))
}

/// Add an SSH config entry
pub fn add_ssh_config_entry(entry: SshConfigEntry) -> Result<(), String> {
    // Check if alias already exists
    if alias_exists(&entry.alias)? {
        return Err(format!("SSH config alias '{}' already exists", entry.alias));
    }
    
    let mut config = read_ssh_config()?;
    
    // Add a blank line before the new entry if config is not empty
    if !config.is_empty() && !config.ends_with('\n') {
        config.push('\n');
    }
    if !config.is_empty() {
        config.push('\n');
    }
    
    // Add the new entry
    config.push_str(&entry.to_config_text());
    config.push('\n');
    
    write_ssh_config(&config)
}

/// Remove an SSH config entry by alias
pub fn remove_ssh_config_entry(alias: &str) -> Result<(), String> {
    let config = read_ssh_config()?;
    
    let lines: Vec<&str> = config.lines().collect();
    let mut new_lines = Vec::new();
    let mut i = 0;
    
    while i < lines.len() {
        let line = lines[i].trim();
        
        // Check if this is the Host line we're looking for
        if line == format!("Host {}", alias) {
            // Skip this Host block (Host line + all indented lines that follow)
            i += 1;
            while i < lines.len() && (lines[i].starts_with(' ') || lines[i].starts_with('\t') || lines[i].trim().is_empty()) {
                i += 1;
            }
            // Remove trailing blank line if present
            if !new_lines.is_empty() && new_lines.last().map(|s: &&str| s.trim().is_empty()).unwrap_or(false) {
                new_lines.pop();
            }
        } else {
            new_lines.push(lines[i]);
            i += 1;
        }
    }
    
    let new_config = new_lines.join("\n");
    write_ssh_config(&new_config)
}

/// Generate an alias from server name (sanitize for SSH config)
pub fn generate_alias(name: &str) -> String {
    name.to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '-' })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_entry_to_config_text() {
        let entry = SshConfigEntry {
            alias: "my-server".to_string(),
            hostname: "example.com".to_string(),
            user: "ubuntu".to_string(),
            identity_file: "~/.ssh/key.pem".to_string(),
            port: 22,
        };
        
        let text = entry.to_config_text();
        assert!(text.contains("Host my-server"));
        assert!(text.contains("HostName example.com"));
        assert!(text.contains("User ubuntu"));
        assert!(text.contains("IdentityFile ~/.ssh/key.pem"));
        assert!(!text.contains("Port 22")); // Default port should not be included
    }
    
    #[test]
    fn test_entry_with_custom_port() {
        let entry = SshConfigEntry {
            alias: "my-server".to_string(),
            hostname: "example.com".to_string(),
            user: "ubuntu".to_string(),
            identity_file: "~/.ssh/key.pem".to_string(),
            port: 2222,
        };
        
        let text = entry.to_config_text();
        assert!(text.contains("Port 2222"));
    }
    
    #[test]
    fn test_generate_alias() {
        assert_eq!(generate_alias("My Server"), "my-server");
        assert_eq!(generate_alias("Production DB"), "production-db");
        assert_eq!(generate_alias("test@server"), "test-server");
        assert_eq!(generate_alias("server_123"), "server_123");
    }
}
