# SWIXX SSH Launcher

A fast, local-first macOS menu-bar application for managing SSH server connections. Provides one-click SSH access to configured servers while maintaining security by keeping SSH keys in your ~/.ssh/ directory.

## Features

- 🚀 One-click SSH connections from menu bar
- 🔐 Secure: Never copies private keys, only stores paths
- 🔍 Fast search and filtering
- ⭐ Favorite servers for quick access
- 🏷️ Tag-based organization
- 🖥️ Multi-terminal support (Terminal.app, iTerm2, Warp)
- 🔄 Auto-launch at login
- 📤 Export/import configurations (encrypted)
- 🔧 SSH config integration (optional)
- 📝 Secure logging with sensitive data redaction

## Requirements

- macOS 10.15 or later
- Rust (for building from source)
- Node.js and Bun (for frontend development)

## Installation

### From Release (Recommended)

1. Download the latest `.dmg` file from the Releases page
2. Open the `.dmg` file
3. Drag SWIXX SSH Launcher to your Applications folder
4. Launch the app from Applications
5. Grant necessary permissions when prompted

### Building from Source

```bash
# Clone the repository
git clone https://github.com/yourusername/swixx-ssh.git
cd "swixx ssh"

# Install dependencies
bun install

# Build the application
bun run tauri build

# The built application will be in src-tauri/target/release/bundle/
```

## Development

### Prerequisites

- Node.js (v18+)
- Bun (latest)
- Rust (latest stable)
- macOS (for development and testing)

### Install Dependencies

```bash
bun install
```

### Run Development Server

```bash
bun run tauri dev
```

This will start the Vite dev server and launch the Tauri application with hot-reload enabled.

### Build for Production

```bash
bun run tauri build
```

This will create a production build and generate a .dmg installer in `src-tauri/target/release/bundle/`.

## First Run

On first launch, SWIXX SSH Launcher will:
1. Request permission to read your ~/.ssh/ directory
2. Create a configuration directory at ~/.config/swixx-ssh/
3. Scan for existing .pem files and offer to create server entries
4. Initialize with default settings

## Usage

### Adding a Server

1. Click the menu bar icon
2. Click "Add Server"
3. Fill in the server details:
   - Name: Display name for the server
   - Host: Hostname or IP address
   - User: SSH username
   - Port: SSH port (default: 22)
   - PEM Path: Path to your private key file
   - Tags: Optional tags for organization
   - Terminal: Preferred terminal application

### Connecting to a Server

1. Click the menu bar icon
2. Search for your server (optional)
3. Click on the server to connect
4. The terminal will launch with an SSH session

### Quick Add

You can quickly add servers using the compact syntax:
```
user@host:pemPath #tag1 #tag2
```

Example:
```
ubuntu@example.com:mykey.pem #production #web
```

### Keyboard Shortcuts

- `Cmd+K`: Open popover and focus search
- `Enter`: Connect to single filtered result

## Configuration

Configuration files are stored in `~/.config/swixx-ssh/`:
- `servers.json`: Server configurations
- `settings.json`: Application settings
- `logs/`: Application logs (sensitive data redacted)

## Security

SWIXX SSH Launcher prioritizes security:
- Private keys are never copied or read, only paths are stored
- All logs exclude PEM paths and sensitive data
- PEM file permissions are automatically set to 400
- Export files are encrypted with AES-256
- Minimal filesystem permissions requested

## Project Structure

```
swixx ssh/
├── src/                          # React frontend
│   ├── components/               # React components
│   │   ├── TrayPopover.tsx      # Main popover UI
│   │   ├── ServerList.tsx       # Server list with grouping
│   │   ├── AddEditServerForm.tsx # Server form
│   │   ├── PreferencesWindow.tsx # Settings window
│   │   └── Toast.tsx            # Toast notifications
│   ├── hooks/                    # Custom React hooks
│   │   ├── useServers.ts        # Server management
│   │   ├── useSearch.ts         # Search filtering
│   │   ├── useSettings.ts       # Settings management
│   │   └── useToast.ts          # Toast notifications
│   ├── api/                      # Tauri API wrappers
│   ├── types/                    # TypeScript type definitions
│   ├── App.tsx                  # Main App component
│   ├── main.tsx                 # React entry point
│   └── index.css                # Tailwind CSS styles
├── src-tauri/                   # Rust backend
│   ├── src/
│   │   ├── lib.rs              # Main library with Tauri commands
│   │   ├── main.rs             # Application entry point
│   │   ├── storage.rs          # Storage manager
│   │   ├── ssh.rs              # SSH manager
│   │   ├── terminal.rs         # Terminal launcher
│   │   ├── permissions.rs      # Permission manager
│   │   ├── auto_launch.rs      # Auto-launch manager
│   │   ├── quick_add.rs        # Quick-add parser
│   │   ├── ssh_config.rs       # SSH config integration
│   │   ├── errors.rs           # Error handling
│   │   └── logging.rs          # Secure logging
│   ├── Cargo.toml              # Rust dependencies
│   └── tauri.conf.json         # Tauri configuration
├── package.json                 # Node dependencies
├── tsconfig.json               # TypeScript configuration
├── tailwind.config.js          # Tailwind CSS configuration
└── vite.config.ts              # Vite configuration
```

## Technology Stack

- **Frontend**: React 19, TypeScript, Tailwind CSS, Vite
- **Backend**: Rust, Tauri 2.x
- **Build Tool**: Vite
- **Package Manager**: Bun

## Troubleshooting

### PEM File Not Found

If you see "PEM file not found" errors:
1. Ensure your PEM file is in ~/.ssh/
2. Update the server entry with the correct path
3. Check file permissions (should be 400)

### Permission Errors

If you see permission errors:
1. Run `chmod 400 /path/to/your/key.pem`
2. Or let the app fix permissions automatically

### Terminal Not Launching

If the terminal doesn't launch:
1. Check that your preferred terminal is installed
2. Try switching to Terminal.app in preferences
3. Check the logs at ~/.config/swixx-ssh/logs/

## License

Private project
