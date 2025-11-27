use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use chrono::Utc;
use aes_gcm::{
    aead::{Aead, KeyInit, OsRng},
    Aes256Gcm, Nonce,
};
use argon2::{Argon2, PasswordHasher};
use argon2::password_hash::SaltString;
use base64::{Engine as _, engine::general_purpose};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Server {
    pub id: String,
    pub name: String,
    pub host: String,
    pub user: String,
    pub port: u16,
    pub pem_path: String,
    pub tags: Vec<String>,
    pub preferred_terminal: String,
    pub notes: String,
    pub is_favorite: bool,
    pub created_at: String,
    pub last_connected_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ssh_alias: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ServerConfig {
    pub version: u32,
    pub updated_at: String,
    pub servers: Vec<Server>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    #[serde(rename = "autoLaunch")]
    pub auto_launch: bool,
    #[serde(rename = "showPopoverOnLogin")]
    pub show_popover_on_login: bool,
    #[serde(rename = "defaultTerminal")]
    pub default_terminal: String,
    pub theme: String,
}

pub struct StorageManager {
    config_path: PathBuf,
    settings_path: PathBuf,
}

impl StorageManager {
    pub fn new() -> Result<Self, String> {
        let home_dir = dirs::home_dir()
            .ok_or_else(|| "Could not determine home directory".to_string())?;
        
        let config_dir = home_dir.join(".config").join("swixx-ssh");
        
        // Create directory if it doesn't exist
        if !config_dir.exists() {
            fs::create_dir_all(&config_dir)
                .map_err(|e| format!("Failed to create config directory: {}", e))?;
        }
        
        let config_path = config_dir.join("servers.json");
        let settings_path = config_dir.join("settings.json");
        
        // Initialize with empty config if file doesn't exist
        if !config_path.exists() {
            let initial_config = ServerConfig {
                version: 1,
                updated_at: Utc::now().to_rfc3339(),
                servers: Vec::new(),
            };
            
            let json = serde_json::to_string_pretty(&initial_config)
                .map_err(|e| format!("Failed to serialize initial config: {}", e))?;
            
            fs::write(&config_path, json)
                .map_err(|e| format!("Failed to write initial config: {}", e))?;
        }
        
        // Initialize with default settings if file doesn't exist
        if !settings_path.exists() {
            let initial_settings = AppSettings {
                auto_launch: false,
                show_popover_on_login: false,
                default_terminal: "Terminal.app".to_string(),
                theme: "system".to_string(),
            };
            
            let json = serde_json::to_string_pretty(&initial_settings)
                .map_err(|e| format!("Failed to serialize initial settings: {}", e))?;
            
            fs::write(&settings_path, json)
                .map_err(|e| format!("Failed to write initial settings: {}", e))?;
        }
        
        Ok(StorageManager { config_path, settings_path })
    }
    
    pub fn read_servers(&self) -> Result<ServerConfig, String> {
        let contents = fs::read_to_string(&self.config_path)
            .map_err(|e| format!("Failed to read servers.json: {}", e))?;
        
        let config: ServerConfig = match serde_json::from_str(&contents) {
            Ok(config) => config,
            Err(e) => {
                // Config is corrupted, create backup and initialize new config
                return self.recover_corrupted_config(&contents, &e.to_string());
            }
        };
        
        Ok(config)
    }
    
    /// Recovers from a corrupted configuration file by creating a backup and initializing a new config
    fn recover_corrupted_config(&self, corrupted_contents: &str, error: &str) -> Result<ServerConfig, String> {
        // Create backup filename with timestamp
        let timestamp = Utc::now().format("%Y%m%d_%H%M%S");
        let backup_path = self.config_path.with_file_name(format!("servers.json.backup.{}", timestamp));
        
        // Write corrupted contents to backup
        fs::write(&backup_path, corrupted_contents)
            .map_err(|e| format!("Failed to create backup of corrupted config: {}", e))?;
        
        // Initialize new empty config
        let new_config = ServerConfig {
            version: 1,
            updated_at: Utc::now().to_rfc3339(),
            servers: Vec::new(),
        };
        
        // Write new config
        self.write_servers(&new_config)?;
        
        // Return error with backup path information
        Err(format!(
            "Configuration file was corrupted: {}. A backup has been created at '{}' and a new empty configuration has been initialized.",
            error,
            backup_path.display()
        ))
    }
    
    pub fn write_servers(&self, config: &ServerConfig) -> Result<(), String> {
        let json = serde_json::to_string_pretty(config)
            .map_err(|e| format!("Failed to serialize config: {}", e))?;
        
        fs::write(&self.config_path, json)
            .map_err(|e| format!("Failed to write servers.json: {}", e))?;
        
        Ok(())
    }
    
    pub fn add_server(&self, mut server: Server) -> Result<Server, String> {
        let mut config = self.read_servers()?;
        
        // Generate UUID if not provided
        if server.id.is_empty() {
            server.id = uuid::Uuid::new_v4().to_string();
        }
        
        // Set created_at timestamp
        server.created_at = Utc::now().to_rfc3339();
        
        config.servers.push(server.clone());
        config.updated_at = Utc::now().to_rfc3339();
        
        self.write_servers(&config)?;
        
        Ok(server)
    }
    
    pub fn update_server(&self, id: &str, updated_server: Server) -> Result<(), String> {
        let mut config = self.read_servers()?;
        
        let server = config.servers.iter_mut()
            .find(|s| s.id == id)
            .ok_or_else(|| format!("Server with id {} not found", id))?;
        
        // Preserve original id and created_at
        let original_id = server.id.clone();
        let original_created_at = server.created_at.clone();
        
        *server = updated_server;
        server.id = original_id;
        server.created_at = original_created_at;
        
        config.updated_at = Utc::now().to_rfc3339();
        
        self.write_servers(&config)?;
        
        Ok(())
    }
    
    pub fn delete_server(&self, id: &str) -> Result<(), String> {
        let mut config = self.read_servers()?;
        
        let initial_len = config.servers.len();
        config.servers.retain(|s| s.id != id);
        
        if config.servers.len() == initial_len {
            return Err(format!("Server with id {} not found", id));
        }
        
        config.updated_at = Utc::now().to_rfc3339();
        
        self.write_servers(&config)?;
        
        Ok(())
    }
    
    #[allow(dead_code)]
    pub fn get_config_path(&self) -> &PathBuf {
        &self.config_path
    }
    
    pub fn read_settings(&self) -> Result<AppSettings, String> {
        let contents = fs::read_to_string(&self.settings_path)
            .map_err(|e| format!("Failed to read settings.json: {}", e))?;
        
        let settings: AppSettings = serde_json::from_str(&contents)
            .map_err(|e| format!("Failed to parse settings.json: {}", e))?;
        
        Ok(settings)
    }
    
    pub fn write_settings(&self, settings: &AppSettings) -> Result<(), String> {
        let json = serde_json::to_string_pretty(settings)
            .map_err(|e| format!("Failed to serialize settings: {}", e))?;
        
        fs::write(&self.settings_path, json)
            .map_err(|e| format!("Failed to write settings.json: {}", e))?;
        
        Ok(())
    }
    
    /// Derive a 256-bit encryption key from a password using Argon2
    fn derive_key(password: &str, salt: &[u8]) -> Result<[u8; 32], String> {
        let argon2 = Argon2::default();
        let salt_string = SaltString::encode_b64(salt)
            .map_err(|e| format!("Failed to encode salt: {}", e))?;
        
        let password_hash = argon2
            .hash_password(password.as_bytes(), &salt_string)
            .map_err(|e| format!("Failed to hash password: {}", e))?;
        
        // Extract the hash bytes directly
        let hash_output = password_hash.hash
            .ok_or_else(|| "Failed to get hash output".to_string())?;
        
        let hash_bytes = hash_output.as_bytes();
        
        if hash_bytes.len() < 32 {
            return Err("Hash output too short".to_string());
        }
        
        let mut key = [0u8; 32];
        key.copy_from_slice(&hash_bytes[..32]);
        
        Ok(key)
    }
    
    /// Encrypt data using AES-256-GCM
    fn encrypt_data(data: &str, password: &str) -> Result<String, String> {
        // Generate random salt (16 bytes)
        let mut salt = [0u8; 16];
        use rand::RngCore;
        OsRng.fill_bytes(&mut salt);
        
        // Derive key from password
        let key = Self::derive_key(password, &salt)?;
        
        // Create cipher
        let cipher = Aes256Gcm::new_from_slice(&key)
            .map_err(|e| format!("Failed to create cipher: {}", e))?;
        
        // Generate random nonce (12 bytes for GCM)
        let mut nonce_bytes = [0u8; 12];
        OsRng.fill_bytes(&mut nonce_bytes);
        let nonce = Nonce::from_slice(&nonce_bytes);
        
        // Encrypt the data
        let ciphertext = cipher
            .encrypt(nonce, data.as_bytes())
            .map_err(|e| format!("Encryption failed: {}", e))?;
        
        // Combine salt + nonce + ciphertext and encode as base64
        let mut result = Vec::new();
        result.extend_from_slice(&salt);
        result.extend_from_slice(&nonce_bytes);
        result.extend_from_slice(&ciphertext);
        
        Ok(general_purpose::STANDARD.encode(&result))
    }
    
    /// Decrypt data using AES-256-GCM
    fn decrypt_data(encrypted: &str, password: &str) -> Result<String, String> {
        // Decode from base64
        let data = general_purpose::STANDARD
            .decode(encrypted)
            .map_err(|e| format!("Failed to decode base64: {}", e))?;
        
        // Extract salt (first 16 bytes)
        if data.len() < 16 + 12 {
            return Err("Invalid encrypted data: too short".to_string());
        }
        
        let salt = &data[0..16];
        let nonce_bytes = &data[16..28];
        let ciphertext = &data[28..];
        
        // Derive key from password
        let key = Self::derive_key(password, salt)?;
        
        // Create cipher
        let cipher = Aes256Gcm::new_from_slice(&key)
            .map_err(|e| format!("Failed to create cipher: {}", e))?;
        
        let nonce = Nonce::from_slice(nonce_bytes);
        
        // Decrypt the data
        let plaintext = cipher
            .decrypt(nonce, ciphertext)
            .map_err(|_| "Decryption failed: incorrect password or corrupted data".to_string())?;
        
        String::from_utf8(plaintext)
            .map_err(|e| format!("Failed to convert decrypted data to string: {}", e))
    }
    
    pub fn export_servers(&self, export_path: &str, password: &str) -> Result<(), String> {
        let config = self.read_servers()?;
        
        // Serialize to JSON
        let json = serde_json::to_string_pretty(&config)
            .map_err(|e| format!("Failed to serialize servers for export: {}", e))?;
        
        // Encrypt the JSON
        let encrypted = Self::encrypt_data(&json, password)?;
        
        // Write encrypted data to file
        fs::write(export_path, encrypted)
            .map_err(|e| format!("Failed to write export file: {}", e))?;
        
        Ok(())
    }
    
    pub fn import_servers(&self, import_path: &str, password: &str) -> Result<ImportResult, String> {
        // Read encrypted file
        let encrypted = fs::read_to_string(import_path)
            .map_err(|e| format!("Failed to read import file: {}", e))?;
        
        // Decrypt the data
        let json = Self::decrypt_data(&encrypted, password)?;
        
        // Parse JSON
        let import_config: ServerConfig = serde_json::from_str(&json)
            .map_err(|e| format!("Failed to parse import file: {}", e))?;
        
        let mut config = self.read_servers()?;
        
        let mut imported = 0;
        let mut updated = 0;
        let mut invalid_pem_paths = Vec::new();
        
        for import_server in import_config.servers {
            // Check if PEM path exists
            let pem_exists = Path::new(&import_server.pem_path).exists();
            if !pem_exists {
                invalid_pem_paths.push(InvalidPemEntry {
                    server_name: import_server.name.clone(),
                    pem_path: import_server.pem_path.clone(),
                });
            }
            
            // Check if server with same UUID already exists
            if let Some(existing) = config.servers.iter_mut().find(|s| s.id == import_server.id) {
                // Update existing server, preserving UUID
                *existing = import_server;
                updated += 1;
            } else {
                // Add new server
                config.servers.push(import_server);
                imported += 1;
            }
        }
        
        if imported > 0 || updated > 0 {
            config.updated_at = Utc::now().to_rfc3339();
            self.write_servers(&config)?;
        }
        
        Ok(ImportResult {
            imported,
            updated,
            invalid_pem_paths,
        })
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ImportResult {
    pub imported: usize,
    pub updated: usize,
    pub invalid_pem_paths: Vec<InvalidPemEntry>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct InvalidPemEntry {
    pub server_name: String,
    pub pem_path: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_export_import_round_trip() {
        // Create a test server config
        let test_config = ServerConfig {
            version: 1,
            updated_at: "2024-01-01T00:00:00Z".to_string(),
            servers: vec![
                Server {
                    id: "test-id-1".to_string(),
                    name: "Test Server 1".to_string(),
                    host: "example.com".to_string(),
                    user: "testuser".to_string(),
                    port: 22,
                    pem_path: "/path/to/key.pem".to_string(),
                    tags: vec!["production".to_string()],
                    preferred_terminal: "Terminal.app".to_string(),
                    notes: "Test notes".to_string(),
                    is_favorite: true,
                    created_at: "2024-01-01T00:00:00Z".to_string(),
                    last_connected_at: None,
                    ssh_alias: None,
                },
            ],
        };
        
        // Serialize to JSON
        let json = serde_json::to_string_pretty(&test_config).unwrap();
        
        // Test encryption
        let password = "test_password_123";
        let encrypted = StorageManager::encrypt_data(&json, password).unwrap();
        
        // Test decryption
        let decrypted = StorageManager::decrypt_data(&encrypted, password).unwrap();
        
        // Parse back to config
        let parsed_config: ServerConfig = serde_json::from_str(&decrypted).unwrap();
        
        // Verify round trip
        assert_eq!(parsed_config.version, test_config.version);
        assert_eq!(parsed_config.servers.len(), test_config.servers.len());
        assert_eq!(parsed_config.servers[0].id, test_config.servers[0].id);
        assert_eq!(parsed_config.servers[0].name, test_config.servers[0].name);
        assert_eq!(parsed_config.servers[0].host, test_config.servers[0].host);
    }
    
    #[test]
    fn test_decrypt_with_wrong_password() {
        let json = r#"{"version":1,"servers":[]}"#;
        let password = "correct_password";
        let encrypted = StorageManager::encrypt_data(json, password).unwrap();
        
        // Try to decrypt with wrong password
        let wrong_password = "wrong_password";
        let result = StorageManager::decrypt_data(&encrypted, wrong_password);
        
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Decryption failed"));
    }
    
    #[test]
    fn test_export_excludes_pem_contents() {
        // This test verifies that we only store paths, not PEM contents
        // The Server struct only has pem_path field, not pem_content
        let server = Server {
            id: "test-id".to_string(),
            name: "Test".to_string(),
            host: "example.com".to_string(),
            user: "user".to_string(),
            port: 22,
            pem_path: "/path/to/key.pem".to_string(),
            tags: vec![],
            preferred_terminal: "Terminal.app".to_string(),
            notes: "".to_string(),
            is_favorite: false,
            created_at: "2024-01-01T00:00:00Z".to_string(),
            last_connected_at: None,
            ssh_alias: None,
        };
        
        let json = serde_json::to_string(&server).unwrap();
        
        // Verify JSON contains path but not any PEM content markers
        assert!(json.contains("pem_path"));
        assert!(json.contains("/path/to/key.pem"));
        assert!(!json.contains("BEGIN RSA PRIVATE KEY"));
        assert!(!json.contains("pem_content"));
    }
}
