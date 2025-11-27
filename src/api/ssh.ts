import { invoke } from '@tauri-apps/api/core';
import { PemFile, ConnectionTestResult, TerminalApp } from '../types';

export async function scanSshDirectory(): Promise<PemFile[]> {
  return await invoke<PemFile[]>('scan_ssh_directory');
}

export async function validatePemFile(path: string): Promise<void> {
  await invoke('validate_pem_file', { path });
}

export async function checkPemPermissions(path: string): Promise<boolean> {
  return await invoke<boolean>('check_pem_permissions', { path });
}

export async function detectTerminals(): Promise<TerminalApp[]> {
  const terminals = await invoke<string[]>('detect_terminals');
  return terminals as TerminalApp[];
}

export async function connect(id: string): Promise<void> {
  await invoke('connect', { id });
}

export async function testConnection(id: string): Promise<ConnectionTestResult> {
  return await invoke<ConnectionTestResult>('test_connection', { id });
}

export async function toggleFavorite(id: string): Promise<void> {
  await invoke('toggle_favorite', { id });
}
