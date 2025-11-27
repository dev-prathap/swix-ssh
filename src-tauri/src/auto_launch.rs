// Auto-launch manager module for macOS Login Items
use auto_launch::AutoLaunch;

pub struct AutoLaunchManager {
    auto_launch: AutoLaunch,
}

impl AutoLaunchManager {
    pub fn new(app_name: &str) -> Self {
        // Get the current executable path
        let app_path = std::env::current_exe()
            .unwrap_or_else(|_| std::path::PathBuf::from(""));
        
        let auto_launch = AutoLaunch::new(
            app_name,
            app_path.to_str().unwrap_or(""),
            false, // Not hidden on launch
            &[] as &[&str], // No additional arguments
        );
        
        AutoLaunchManager { auto_launch }
    }
    
    pub fn enable(&self) -> Result<(), String> {
        self.auto_launch
            .enable()
            .map_err(|e| format!("Failed to enable auto-launch: {}", e))
    }
    
    pub fn disable(&self) -> Result<(), String> {
        self.auto_launch
            .disable()
            .map_err(|e| format!("Failed to disable auto-launch: {}", e))
    }
    
    pub fn is_enabled(&self) -> Result<bool, String> {
        self.auto_launch
            .is_enabled()
            .map_err(|e| format!("Failed to check auto-launch status: {}", e))
    }
}
