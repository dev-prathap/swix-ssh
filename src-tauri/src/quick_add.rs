// Quick-add parser for compact server creation
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct QuickAddResult {
    pub user: String,
    pub host: String,
    pub pem_path: String,
    pub tags: Vec<String>,
}

/// Parse quick-add format: "user@host:pemPath #tag1 #tag2"
/// 
/// Examples:
/// - "ubuntu@example.com:key.pem #production"
/// - "root@192.168.1.1:~/.ssh/server.pem #dev #testing"
/// - "admin@server.local:id_rsa #work"
pub fn parse_quick_add(input: &str) -> Result<QuickAddResult, String> {
    let input = input.trim();
    
    if input.is_empty() {
        return Err("Input cannot be empty".to_string());
    }
    
    // Split by whitespace to separate the main part from tags
    let parts: Vec<&str> = input.split_whitespace().collect();
    
    if parts.is_empty() {
        return Err("Invalid format: expected 'user@host:pemPath #tags'".to_string());
    }
    
    // First part should be user@host:pemPath
    let main_part = parts[0];
    
    // Parse user@host:pemPath
    let (user_host, pem_path) = main_part
        .split_once(':')
        .ok_or_else(|| "Invalid format: missing ':' separator for PEM path. Expected 'user@host:pemPath'".to_string())?;
    
    let (user, host) = user_host
        .split_once('@')
        .ok_or_else(|| "Invalid format: missing '@' separator. Expected 'user@host:pemPath'".to_string())?;
    
    // Validate user and host are not empty
    if user.is_empty() {
        return Err("Invalid format: user cannot be empty".to_string());
    }
    
    if host.is_empty() {
        return Err("Invalid format: host cannot be empty".to_string());
    }
    
    if pem_path.is_empty() {
        return Err("Invalid format: PEM path cannot be empty".to_string());
    }
    
    // Resolve PEM path (handle relative paths)
    let resolved_pem_path = resolve_pem_path(pem_path)?;
    
    // Parse tags (anything starting with #)
    let tags: Vec<String> = parts[1..]
        .iter()
        .filter(|part| part.starts_with('#'))
        .map(|tag| tag.trim_start_matches('#').to_string())
        .filter(|tag| !tag.is_empty())
        .collect();
    
    Ok(QuickAddResult {
        user: user.to_string(),
        host: host.to_string(),
        pem_path: resolved_pem_path,
        tags,
    })
}

/// Resolve PEM path, handling relative paths by resolving them relative to ~/.ssh/
fn resolve_pem_path(path: &str) -> Result<String, String> {
    let path_buf = PathBuf::from(path);
    
    // If path starts with ~, expand it
    if path.starts_with("~/") {
        let home_dir = dirs::home_dir()
            .ok_or_else(|| "Could not determine home directory".to_string())?;
        let expanded = home_dir.join(path.trim_start_matches("~/"));
        return Ok(expanded.to_string_lossy().to_string());
    }
    
    // If path is absolute, return as-is
    if path_buf.is_absolute() {
        return Ok(path.to_string());
    }
    
    // If path is relative, resolve it relative to ~/.ssh/
    let home_dir = dirs::home_dir()
        .ok_or_else(|| "Could not determine home directory".to_string())?;
    let ssh_dir = home_dir.join(".ssh");
    let resolved = ssh_dir.join(path);
    
    Ok(resolved.to_string_lossy().to_string())
}

/// Generate a name for the server based on user and host
pub fn generate_server_name(user: &str, host: &str) -> String {
    format!("{}@{}", user, host)
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_parse_basic_format() {
        let result = parse_quick_add("ubuntu@example.com:key.pem #production").unwrap();
        assert_eq!(result.user, "ubuntu");
        assert_eq!(result.host, "example.com");
        assert!(result.pem_path.ends_with("key.pem"));
        assert_eq!(result.tags, vec!["production"]);
    }
    
    #[test]
    fn test_parse_multiple_tags() {
        let result = parse_quick_add("root@192.168.1.1:server.pem #dev #testing #prod").unwrap();
        assert_eq!(result.user, "root");
        assert_eq!(result.host, "192.168.1.1");
        assert_eq!(result.tags, vec!["dev", "testing", "prod"]);
    }
    
    #[test]
    fn test_parse_no_tags() {
        let result = parse_quick_add("admin@server.local:id_rsa").unwrap();
        assert_eq!(result.user, "admin");
        assert_eq!(result.host, "server.local");
        assert!(result.tags.is_empty());
    }
    
    #[test]
    fn test_parse_tilde_path() {
        let result = parse_quick_add("user@host:~/.ssh/key.pem #tag").unwrap();
        assert!(result.pem_path.contains(".ssh"));
        assert!(result.pem_path.ends_with("key.pem"));
    }
    
    #[test]
    fn test_parse_missing_at_symbol() {
        let result = parse_quick_add("userhost:key.pem");
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("@"));
    }
    
    #[test]
    fn test_parse_missing_colon() {
        let result = parse_quick_add("user@host");
        assert!(result.is_err());
        assert!(result.unwrap_err().contains(":"));
    }
    
    #[test]
    fn test_parse_empty_user() {
        let result = parse_quick_add("@host:key.pem");
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("user"));
    }
    
    #[test]
    fn test_parse_empty_host() {
        let result = parse_quick_add("user@:key.pem");
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("host"));
    }
    
    #[test]
    fn test_parse_empty_pem_path() {
        let result = parse_quick_add("user@host:");
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("PEM path"));
    }
    
    #[test]
    fn test_generate_server_name() {
        let name = generate_server_name("ubuntu", "example.com");
        assert_eq!(name, "ubuntu@example.com");
    }
}
