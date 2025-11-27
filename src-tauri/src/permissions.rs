use std::fs;
use std::path::Path;
use std::os::unix::fs::PermissionsExt;

#[allow(dead_code)]
pub struct PermissionManager;

impl PermissionManager {
    /// Checks the permissions of a PEM file and returns the mode as a u32
    #[allow(dead_code)]
    pub fn check_pem_permissions(path: &Path) -> Result<u32, String> {
        let metadata = fs::metadata(path)
            .map_err(|e| format!("Failed to read file metadata: {}", e))?;
        
        let perms = metadata.permissions();
        let mode = perms.mode();
        
        // Return only the permission bits (last 9 bits)
        Ok(mode & 0o777)
    }
    
    /// Sets the permissions of a PEM file to the specified mode
    #[allow(dead_code)]
    pub fn set_pem_permissions(path: &Path, mode: u32) -> Result<(), String> {
        let metadata = fs::metadata(path)
            .map_err(|e| format!("Failed to read file metadata: {}", e))?;
        
        let mut perms = metadata.permissions();
        perms.set_mode(mode);
        
        fs::set_permissions(path, perms)
            .map_err(|e| format!("Failed to set permissions: {}", e))?;
        
        Ok(())
    }
    
    /// Ensures a PEM file has 400 permissions (read-only for owner)
    #[allow(dead_code)]
    pub fn ensure_secure_permissions(path: &Path) -> Result<(), String> {
        let current_mode = Self::check_pem_permissions(path)?;
        
        if current_mode != 0o400 {
            Self::set_pem_permissions(path, 0o400)?;
        }
        
        Ok(())
    }
}
