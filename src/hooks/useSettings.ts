import { useState, useEffect } from 'react';
import { AppSettings, TerminalApp } from '../types';
import { getSettings, updateSettings, toggleAutoLaunch } from '../api';

const defaultSettings: AppSettings = {
  autoLaunch: false,
  showPopoverOnLogin: false,
  defaultTerminal: TerminalApp.Terminal,
  theme: 'system',
};

export function useSettings() {
  const [settings, setSettings] = useState<AppSettings>(defaultSettings);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  // Load settings on mount
  useEffect(() => {
    loadSettings();
  }, []);

  const loadSettings = async () => {
    try {
      setLoading(true);
      setError(null);
      const loadedSettings = await getSettings();
      setSettings(loadedSettings);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to load settings');
      console.error('Failed to load settings:', err);
    } finally {
      setLoading(false);
    }
  };

  const saveSettings = async (newSettings: AppSettings) => {
    try {
      setError(null);
      await updateSettings(newSettings);
      setSettings(newSettings);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to save settings');
      console.error('Failed to save settings:', err);
      throw err;
    }
  };

  const toggleAutoLaunchSetting = async (enabled: boolean) => {
    try {
      setError(null);
      await toggleAutoLaunch(enabled);
      setSettings(prev => ({ ...prev, autoLaunch: enabled }));
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to toggle auto-launch');
      console.error('Failed to toggle auto-launch:', err);
      throw err;
    }
  };

  return {
    settings,
    loading,
    error,
    saveSettings,
    toggleAutoLaunch: toggleAutoLaunchSetting,
    reload: loadSettings,
  };
}
