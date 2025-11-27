import { invoke } from '@tauri-apps/api/core';

/**
 * Create an SSH config alias for a server
 */
export async function createSshConfigAlias(serverId: string, alias: string): Promise<void> {
  await invoke('create_ssh_config_alias', { serverId, alias });
}

/**
 * Remove an SSH config alias for a server
 */
export async function removeSshConfigAlias(serverId: string): Promise<void> {
  await invoke('remove_ssh_config_alias', { serverId });
}

/**
 * Check if an SSH config alias already exists
 */
export async function checkSshConfigAliasExists(alias: string): Promise<boolean> {
  return await invoke<boolean>('check_ssh_config_alias_exists', { alias });
}

/**
 * Generate a suggested SSH config alias from a server name
 */
export async function generateSshConfigAlias(name: string): Promise<string> {
  return await invoke<string>('generate_ssh_config_alias', { name });
}
