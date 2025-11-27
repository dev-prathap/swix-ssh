import { invoke } from '@tauri-apps/api/core';
import { AppSettings } from '../types';

/**
 * Get application settings
 */
export async function getSettings(): Promise<AppSettings> {
  return await invoke<AppSettings>('get_settings');
}

/**
 * Update application settings
 */
export async function updateSettings(settings: AppSettings): Promise<void> {
  await invoke('update_settings', { settings });
}

/**
 * Toggle auto-launch at login
 */
export async function toggleAutoLaunch(enabled: boolean): Promise<void> {
  await invoke('toggle_auto_launch', { enabled });
}

/**
 * Check if auto-launch is currently enabled
 */
export async function isAutoLaunchEnabled(): Promise<boolean> {
  return await invoke<boolean>('is_auto_launch_enabled');
}

/**
 * Restart the application
 */
export async function restartApp(): Promise<void> {
  await invoke('restart_app');
}
