import { invoke } from '@tauri-apps/api/core';
import { Server, ServerInput } from '../types';

export async function getServers(): Promise<Server[]> {
  return await invoke<Server[]>('get_servers');
}

export async function addServer(input: ServerInput): Promise<Server> {
  return await invoke<Server>('add_server', {
    name: input.name,
    host: input.host,
    user: input.user,
    port: input.port,
    pemPath: input.pemPath,
    tags: input.tags,
    preferredTerminal: input.preferredTerminal,
    notes: input.notes,
  });
}

export async function updateServer(server: Server): Promise<void> {
  await invoke('update_server', {
    id: server.id,
    name: server.name,
    host: server.host,
    user: server.user,
    port: server.port,
    pemPath: server.pemPath,
    tags: server.tags,
    preferredTerminal: server.preferredTerminal,
    notes: server.notes,
    isFavorite: server.isFavorite,
    createdAt: server.createdAt,
    lastConnectedAt: server.lastConnectedAt,
  });
}

export async function deleteServer(id: string): Promise<void> {
  await invoke('delete_server', { id });
}

export interface ImportResult {
  imported: number;
  updated: number;
  invalidPemPaths: Array<{
    serverName: string;
    pemPath: string;
  }>;
}

export async function exportServers(path: string, password: string): Promise<void> {
  await invoke('export_servers', { path, password });
}

export async function importServers(path: string, password: string): Promise<ImportResult> {
  return await invoke<ImportResult>('import_servers', { path, password });
}

/**
 * Quick-add a server using compact syntax: "user@host:pemPath #tags"
 * Example: "ubuntu@example.com:key.pem #production #web"
 */
export async function quickAddServer(input: string): Promise<Server> {
  return await invoke<Server>('quick_add_server', { input });
}
