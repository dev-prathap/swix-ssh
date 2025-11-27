import { useState, useEffect } from 'react';
import { AppSettings, TerminalApp } from '../types';
import { detectTerminals, scanSshDirectory } from '../api/ssh';
import { invoke } from '@tauri-apps/api/core';
import { save, open } from '@tauri-apps/plugin-dialog';

interface PreferencesWindowProps {
  onClose: () => void;
}

export function PreferencesWindow({ onClose }: PreferencesWindowProps) {
  // Settings state
  const [settings, setSettings] = useState<AppSettings>({
    autoLaunch: false,
    showPopoverOnLogin: false,
    defaultTerminal: TerminalApp.Terminal,
    theme: 'system',
  });

  // UI state
  const [availableTerminals, setAvailableTerminals] = useState<TerminalApp[]>([]);
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [successMessage, setSuccessMessage] = useState<string | null>(null);
  const [scanningPems, setScanningPems] = useState(false);

  // Load settings and available terminals on mount
  useEffect(() => {
    const loadData = async () => {
      try {
        setLoading(true);
        setError(null);

        // Load settings
        const loadedSettings = await invoke<AppSettings>('get_settings');
        setSettings(loadedSettings);

        // Load available terminals
        const terminals = await detectTerminals();
        setAvailableTerminals(terminals);
      } catch (err) {
        console.error('Failed to load preferences:', err);
        setError(err instanceof Error ? err.message : 'Failed to load preferences');
      } finally {
        setLoading(false);
      }
    };
    loadData();
  }, []);

  const handleSaveSettings = async () => {
    try {
      setSaving(true);
      setError(null);
      setSuccessMessage(null);

      await invoke('update_settings', { settings });
      setSuccessMessage('Settings saved successfully');

      // Clear success message after 3 seconds
      setTimeout(() => setSuccessMessage(null), 3000);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to save settings');
    } finally {
      setSaving(false);
    }
  };

  const handleToggleAutoLaunch = async (enabled: boolean) => {
    try {
      setError(null);
      await invoke('toggle_auto_launch', { enabled });
      setSettings(prev => ({ ...prev, autoLaunch: enabled }));
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to toggle auto-launch');
      // Revert the change
      setSettings(prev => ({ ...prev, autoLaunch: !enabled }));
    }
  };

  const handleScanSshDirectory = async () => {
    try {
      setScanningPems(true);
      setError(null);
      setSuccessMessage(null);

      const pemFiles = await scanSshDirectory();
      
      if (pemFiles.length === 0) {
        setSuccessMessage('No PEM files found in ~/.ssh/');
      } else {
        setSuccessMessage(`Found ${pemFiles.length} PEM file(s). You can now add servers using these keys.`);
      }

      // Show the discovered PEM files in console for now
      console.log('Discovered PEM files:', pemFiles);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to scan SSH directory');
    } finally {
      setScanningPems(false);
    }
  };

  const handleExportServers = async () => {
    try {
      setError(null);
      setSuccessMessage(null);

      // Prompt for password
      const password = prompt('Enter a password to encrypt the export file:');
      if (!password) {
        return; // User cancelled
      }

      const filePath = await save({
        defaultPath: 'swixx-ssh-servers.enc',
        filters: [{
          name: 'Encrypted Export',
          extensions: ['enc']
        }]
      });

      if (filePath) {
        await invoke('export_servers', { path: filePath, password });
        setSuccessMessage('Servers exported and encrypted successfully');
      }
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to export servers');
    }
  };

  const handleImportServers = async () => {
    try {
      setError(null);
      setSuccessMessage(null);

      const filePath = await open({
        directory: false,
        multiple: false,
        filters: [{
          name: 'Encrypted Export',
          extensions: ['enc']
        }]
      });

      if (filePath && typeof filePath === 'string') {
        // Prompt for password
        const password = prompt('Enter the password to decrypt the import file:');
        if (!password) {
          return; // User cancelled
        }

        const result = await invoke<{ 
          imported: number; 
          updated: number;
          invalidPemPaths: Array<{ serverName: string; pemPath: string }>;
        }>('import_servers', { path: filePath, password });
        
        let message = `Imported ${result.imported} new server(s). Updated ${result.updated} existing server(s).`;
        
        if (result.invalidPemPaths.length > 0) {
          message += `\n\nWarning: ${result.invalidPemPaths.length} server(s) have invalid PEM paths:`;
          result.invalidPemPaths.forEach(entry => {
            message += `\n- ${entry.serverName}: ${entry.pemPath}`;
          });
        }
        
        setSuccessMessage(message);
      }
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to import servers');
    }
  };

  if (loading) {
    return (
      <div className="fixed inset-0 bg-black bg-opacity-50 flex items-center justify-center z-50">
        <div className="bg-white rounded-lg shadow-xl w-full max-w-2xl p-6">
          <p className="text-center text-gray-500">Loading preferences...</p>
        </div>
      </div>
    );
  }

  return (
    <div className="fixed inset-0 bg-black bg-opacity-50 flex items-center justify-center z-50">
      <div className="bg-white rounded-lg shadow-xl w-full max-w-2xl max-h-[90vh] overflow-y-auto">
        <div className="p-6">
          <div className="flex justify-between items-center mb-6">
            <h2 className="text-2xl font-bold text-gray-900">Preferences</h2>
            <button
              onClick={onClose}
              className="text-gray-400 hover:text-gray-600"
              aria-label="Close"
            >
              ✕
            </button>
          </div>

          {error && (
            <div className="mb-4 p-3 bg-red-50 border border-red-200 rounded-lg">
              <p className="text-sm text-red-600">{error}</p>
            </div>
          )}

          {successMessage && (
            <div className="mb-4 p-3 bg-green-50 border border-green-200 rounded-lg">
              <p className="text-sm text-green-600">{successMessage}</p>
            </div>
          )}

          <div className="space-y-6">
            {/* General Settings */}
            <section>
              <h3 className="text-lg font-semibold text-gray-900 mb-4">General</h3>
              
              {/* Auto-launch */}
              <div className="flex items-center justify-between py-3 border-b border-gray-200">
                <div>
                  <label htmlFor="autoLaunch" className="text-sm font-medium text-gray-700">
                    Launch at login
                  </label>
                  <p className="text-xs text-gray-500 mt-1">
                    Start SWIXX SSH Launcher automatically when you log in
                  </p>
                </div>
                <input
                  id="autoLaunch"
                  type="checkbox"
                  checked={settings.autoLaunch}
                  onChange={(e) => handleToggleAutoLaunch(e.target.checked)}
                  className="w-4 h-4 text-blue-600 rounded focus:ring-2 focus:ring-blue-500"
                />
              </div>

              {/* Show popover on login */}
              <div className="flex items-center justify-between py-3 border-b border-gray-200">
                <div>
                  <label htmlFor="showPopoverOnLogin" className="text-sm font-medium text-gray-700">
                    Show popover on login
                  </label>
                  <p className="text-xs text-gray-500 mt-1">
                    Automatically open the server list when the app starts
                  </p>
                </div>
                <input
                  id="showPopoverOnLogin"
                  type="checkbox"
                  checked={settings.showPopoverOnLogin}
                  onChange={(e) => setSettings(prev => ({ ...prev, showPopoverOnLogin: e.target.checked }))}
                  className="w-4 h-4 text-blue-600 rounded focus:ring-2 focus:ring-blue-500"
                />
              </div>

              {/* Default Terminal */}
              <div className="py-3">
                <label htmlFor="defaultTerminal" className="block text-sm font-medium text-gray-700 mb-2">
                  Default Terminal
                </label>
                <select
                  id="defaultTerminal"
                  value={settings.defaultTerminal}
                  onChange={(e) => setSettings(prev => ({ ...prev, defaultTerminal: e.target.value as TerminalApp }))}
                  className="w-full px-3 py-2 border border-gray-300 rounded-lg focus:outline-none focus:ring-2 focus:ring-blue-500"
                >
                  {availableTerminals.map((terminal) => (
                    <option key={terminal} value={terminal}>
                      {terminal}
                    </option>
                  ))}
                </select>
                <p className="text-xs text-gray-500 mt-1">
                  Choose which terminal application to use for SSH connections
                </p>
              </div>
            </section>

            {/* SSH Keys */}
            <section>
              <h3 className="text-lg font-semibold text-gray-900 mb-4">SSH Keys</h3>
              
              <div className="py-3">
                <button
                  onClick={handleScanSshDirectory}
                  disabled={scanningPems}
                  className="w-full px-4 py-2 text-sm text-gray-700 bg-gray-100 rounded-lg hover:bg-gray-200 focus:outline-none focus:ring-2 focus:ring-blue-500 disabled:opacity-50"
                >
                  {scanningPems ? 'Scanning...' : 'Scan ~/.ssh/ for PEM files'}
                </button>
                <p className="text-xs text-gray-500 mt-2">
                  Discover PEM files in your SSH directory to quickly add servers
                </p>
              </div>
            </section>

            {/* Import/Export */}
            <section>
              <h3 className="text-lg font-semibold text-gray-900 mb-4">Backup & Restore</h3>
              
              <div className="space-y-3">
                <button
                  onClick={handleExportServers}
                  className="w-full px-4 py-2 text-sm text-gray-700 bg-gray-100 rounded-lg hover:bg-gray-200 focus:outline-none focus:ring-2 focus:ring-blue-500"
                >
                  Export Servers
                </button>
                
                <button
                  onClick={handleImportServers}
                  className="w-full px-4 py-2 text-sm text-gray-700 bg-gray-100 rounded-lg hover:bg-gray-200 focus:outline-none focus:ring-2 focus:ring-blue-500"
                >
                  Import Servers
                </button>
              </div>
              
              <p className="text-xs text-gray-500 mt-2">
                Export your server configurations to back them up or transfer to another machine
              </p>
            </section>

            {/* Action Buttons */}
            <div className="flex justify-end gap-3 pt-4 border-t border-gray-200">
              <button
                onClick={onClose}
                className="px-4 py-2 text-gray-700 bg-gray-100 rounded-lg hover:bg-gray-200 focus:outline-none focus:ring-2 focus:ring-gray-500"
              >
                Close
              </button>
              <button
                onClick={handleSaveSettings}
                disabled={saving}
                className="px-4 py-2 text-white bg-blue-600 rounded-lg hover:bg-blue-700 focus:outline-none focus:ring-2 focus:ring-blue-500 disabled:opacity-50"
              >
                {saving ? 'Saving...' : 'Save Settings'}
              </button>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
