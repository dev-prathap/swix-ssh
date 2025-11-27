use std::process::Command;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TerminalApp {
    #[serde(rename = "Terminal.app")]
    Terminal,
    #[serde(rename = "iTerm2")]
    ITerm2,
    #[serde(rename = "Warp")]
    Warp,
}

impl TerminalApp {
    pub fn from_string(s: &str) -> Self {
        match s {
            "iTerm2" => TerminalApp::ITerm2,
            "Warp" => TerminalApp::Warp,
            _ => TerminalApp::Terminal,
        }
    }
    
    pub fn to_string(&self) -> String {
        match self {
            TerminalApp::Terminal => "Terminal.app".to_string(),
            TerminalApp::ITerm2 => "iTerm2".to_string(),
            TerminalApp::Warp => "Warp".to_string(),
        }
    }
}

pub struct TerminalLauncher;

impl TerminalLauncher {
    /// Detects which terminal applications are installed on the system
    pub fn detect_available_terminals() -> Vec<TerminalApp> {
        let mut available = Vec::new();
        
        // Terminal.app is always available on macOS
        available.push(TerminalApp::Terminal);
        
        // Check for iTerm2
        if Self::is_app_installed("iTerm") {
            available.push(TerminalApp::ITerm2);
        }
        
        // Check for Warp
        if Self::is_app_installed("Warp") {
            available.push(TerminalApp::Warp);
        }
        
        available
    }
    
    /// Checks if an application is installed
    fn is_app_installed(app_name: &str) -> bool {
        let output = Command::new("mdfind")
            .arg(format!("kMDItemKind == 'Application' && kMDItemFSName == '{}.app'", app_name))
            .output();
        
        if let Ok(output) = output {
            let result = String::from_utf8_lossy(&output.stdout);
            !result.trim().is_empty()
        } else {
            false
        }
    }
    
    /// Launches the specified terminal application with the given SSH command
    pub fn launch_terminal(app: TerminalApp, command: &str) -> Result<(), String> {
        match app {
            TerminalApp::Terminal => Self::launch_terminal_app(command),
            TerminalApp::ITerm2 => Self::launch_iterm(command),
            TerminalApp::Warp => Self::launch_warp(command),
        }
    }
    
    /// Launches Terminal.app using osascript
    fn launch_terminal_app(command: &str) -> Result<(), String> {
        // Escape the command properly for AppleScript
        let escaped_command = command
            .replace("\\", "\\\\")
            .replace("\"", "\\\"");
        
        let script = format!(
            r#"tell application "Terminal"
    do script "{}"
    activate
end tell"#,
            escaped_command
        );
        
        // Execute silently without capturing output
        let status = Command::new("osascript")
            .arg("-e")
            .arg(&script)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .map_err(|e| format!("Failed to execute osascript: {}", e))?;
        
        if !status.success() {
            return Err("Failed to launch Terminal.app".to_string());
        }
        
        Ok(())
    }
    
    /// Launches iTerm2 using osascript
    fn launch_iterm(command: &str) -> Result<(), String> {
        let script = format!(
            r#"tell application "iTerm"
    create window with default profile command "{}"
    activate
end tell"#,
            command.replace("\"", "\\\"")
        );
        
        // Execute silently without capturing output
        let status = Command::new("osascript")
            .arg("-e")
            .arg(&script)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .map_err(|e| format!("Failed to execute osascript: {}", e))?;
        
        if !status.success() {
            return Err("Failed to launch iTerm2".to_string());
        }
        
        Ok(())
    }
    
    /// Launches Warp with fallback to Terminal.app
    fn launch_warp(command: &str) -> Result<(), String> {
        // Check if Warp CLI is available
        let warp_check = Command::new("which")
            .arg("warp-cli")
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        
        let has_warp_cli = if let Ok(status) = warp_check {
            status.success()
        } else {
            false
        };
        
        if has_warp_cli {
            // Try to launch using Warp CLI silently
            let status = Command::new("warp-cli")
                .arg("open")
                .arg(command)
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status()
                .map_err(|e| format!("Failed to execute warp-cli: {}", e))?;
            
            if status.success() {
                return Ok(());
            }
        }
        
        // Fallback to Terminal.app
        Self::launch_terminal_app(command)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_terminal_app_from_string() {
        assert!(matches!(TerminalApp::from_string("Terminal.app"), TerminalApp::Terminal));
        assert!(matches!(TerminalApp::from_string("iTerm2"), TerminalApp::ITerm2));
        assert!(matches!(TerminalApp::from_string("Warp"), TerminalApp::Warp));
        assert!(matches!(TerminalApp::from_string("unknown"), TerminalApp::Terminal));
    }

    #[test]
    fn test_terminal_app_to_string() {
        assert_eq!(TerminalApp::Terminal.to_string(), "Terminal.app");
        assert_eq!(TerminalApp::ITerm2.to_string(), "iTerm2");
        assert_eq!(TerminalApp::Warp.to_string(), "Warp");
    }

    #[test]
    fn test_detect_available_terminals() {
        let terminals = TerminalLauncher::detect_available_terminals();
        // Terminal.app should always be available on macOS
        assert!(!terminals.is_empty());
        assert!(terminals.iter().any(|t| matches!(t, TerminalApp::Terminal)));
    }
}
