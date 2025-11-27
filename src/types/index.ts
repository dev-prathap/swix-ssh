// Core data types for SWIXX SSH Launcher

export enum TerminalApp {
  Terminal = 'Terminal.app',
  ITerm2 = 'iTerm2',
  Warp = 'Warp'
}

export interface Server {
  id: string;              // UUID v4
  name: string;            // Display name
  host: string;            // Hostname or IP
  user: string;            // SSH username
  port: number;            // SSH port (default 22)
  pemPath: string;         // Absolute path to PEM file
  tags: string[];          // Organizational tags
  preferredTerminal: TerminalApp;
  notes: string;           // Optional notes
  isFavorite: boolean;     // Favorite flag
  createdAt: string;       // ISO 8601 timestamp
  lastConnectedAt?: string; // ISO 8601 timestamp
  sshAlias?: string;       // Optional SSH config alias
}

export interface ServerConfig {
  version: number;         // Schema version (currently 1)
  updatedAt: string;       // ISO 8601 timestamp
  servers: Server[];       // Array of server entries
}

export interface ServerInput {
  name: string;
  host: string;
  user: string;
  port?: number;           // Optional, defaults to 22
  pemPath: string;
  tags?: string[];         // Optional, defaults to []
  preferredTerminal?: TerminalApp; // Optional, uses app default
  notes?: string;          // Optional, defaults to ""
}

export interface AppSettings {
  autoLaunch: boolean;
  showPopoverOnLogin: boolean;
  defaultTerminal: TerminalApp;
  theme: 'light' | 'dark' | 'system';
}

export interface ConnectionTestResult {
  success: boolean;
  responseTime?: number;   // milliseconds
  error?: string;
}

export interface PemFile {
  filename: string;
  path: string;
  permissions: string;     // e.g., "400", "600"
  isValid: boolean;        // true if permissions are 400
}
