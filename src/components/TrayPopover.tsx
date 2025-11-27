import { useState, useEffect, useRef } from 'react';
import { connect, toggleFavorite, deleteServer, restartApp } from '../api';
import { ServerList } from './ServerList';
import { AddEditServerForm } from './AddEditServerForm';
import { PreferencesWindow } from './PreferencesWindow';
import { ToastContainer } from './Toast';
import { Button } from './ui/button';
import { Input } from './ui/input';
import { Separator } from './ui/separator';
import { useServers, useSearch, useToast } from '../hooks';
import { Server } from '../types';
import { Search, Plus, Settings, RefreshCw, X, RotateCw } from 'lucide-react';
import { invoke } from '@tauri-apps/api/core';

export function TrayPopover() {
  const { servers, loading, error, reload } = useServers();
  const { searchQuery, setSearchQuery, filteredServers } = useSearch(servers);
  const { toasts, removeToast, showSuccess, showError } = useToast();
  const [showAddEditForm, setShowAddEditForm] = useState(false);
  const [showPreferences, setShowPreferences] = useState(false);
  const [editingServer, setEditingServer] = useState<Server | undefined>(undefined);
  const [connectingServerId, setConnectingServerId] = useState<string | null>(null);
  const searchInputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    // Auto-focus search input on mount
    searchInputRef.current?.focus();

    // Handle keyboard shortcuts
    const handleKeyDown = (e: KeyboardEvent) => {
      // Cmd+K to focus search
      if ((e.metaKey || e.ctrlKey) && e.key === 'k') {
        e.preventDefault();
        searchInputRef.current?.focus();
      }
    };

    window.addEventListener('keydown', handleKeyDown);

    // Listen for show-add-server event from menu
    import('@tauri-apps/api/event').then(({ listen }) => {
      const unlisten = listen('show-add-server', () => {
        handleAddNew();
      });
      return () => {
        unlisten.then(fn => fn());
      };
    });

    return () => window.removeEventListener('keydown', handleKeyDown);
  }, []);

  const handleConnect = async (serverId: string) => {
    try {
      setConnectingServerId(serverId);
      await connect(serverId);
      // Reload servers to update last_connected_at
      await reload();
      showSuccess('Connection launched successfully');
    } catch (err) {
      showError(err instanceof Error ? err.message : 'Failed to connect');
    } finally {
      setConnectingServerId(null);
    }
  };

  const handleEdit = (serverId: string) => {
    const server = servers.find(s => s.id === serverId);
    if (server) {
      setEditingServer(server);
      setShowAddEditForm(true);
    }
  };

  const handleAddNew = () => {
    setEditingServer(undefined);
    setShowAddEditForm(true);
  };

  const handleFormSave = async () => {
    await reload();
    setShowAddEditForm(false);
    setEditingServer(undefined);
    showSuccess(editingServer ? 'Server updated successfully' : 'Server added successfully');
  };

  const handleFormCancel = () => {
    setShowAddEditForm(false);
    setEditingServer(undefined);
  };

  const handleDelete = async (serverId: string) => {
    try {
      await deleteServer(serverId);
      await reload();
      showSuccess('Server deleted successfully');
    } catch (err) {
      showError(err instanceof Error ? err.message : 'Failed to delete server');
    }
  };

  const handleToggleFavorite = async (serverId: string) => {
    try {
      await toggleFavorite(serverId);
      await reload();
    } catch (err) {
      showError(err instanceof Error ? err.message : 'Failed to toggle favorite');
    }
  };

  const handleRestart = async () => {
    try {
      await restartApp();
    } catch (err) {
      showError(err instanceof Error ? err.message : 'Failed to restart app');
    }
  };

  return (
    <>
      <ToastContainer toasts={toasts} onRemove={removeToast} />
      
      <div className="w-full h-full bg-background overflow-hidden rounded flex flex-col">
        {/* Header */}
        <div className="p-4 space-y-3">
          <div className="flex items-center justify-between">
            <h2 className="text-lg font-semibold text-foreground">SWIX SSH</h2>
            <div className="flex gap-1">
              <Button
                variant="ghost"
                size="icon"
                onClick={reload}
                disabled={loading}
                title="Refresh"
              >
                <RefreshCw className={`h-4 w-4 ${loading ? 'animate-spin' : ''}`} />
              </Button>
              <Button
                variant="ghost"
                size="icon"
                onClick={handleRestart}
                title="Restart App"
              >
                <RotateCw className="h-4 w-4" />
              </Button>
              <Button
                variant="ghost"
                size="icon"
                onClick={() => setShowPreferences(true)}
                title="Settings"
              >
                <Settings className="h-4 w-4" />
              </Button>
              <Button
                variant="ghost"
                size="icon"
                onClick={() => invoke('close_popover')}
                title="Close"
              >
                <X className="h-4 w-4" />
              </Button>
            </div>
          </div>
          
          {/* Search Input */}
          <div className="relative">
            <Search className="absolute left-3 top-1/2 transform -translate-y-1/2 h-4 w-4 text-muted-foreground" />
            <Input
              ref={searchInputRef}
              type="text"
              placeholder="Search servers..."
              value={searchQuery}
              onChange={(e) => setSearchQuery(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === 'Enter' && filteredServers.length === 1 && !connectingServerId) {
                  e.preventDefault();
                  handleConnect(filteredServers[0].id);
                }
              }}
              className="pl-9"
              disabled={loading}
            />
          </div>
        </div>

        <Separator />

        {/* Server List */}
        <div className="flex-1 overflow-y-auto">
          {loading ? (
            <div className="flex flex-col items-center justify-center h-full p-8 text-muted-foreground">
              <div className="inline-block animate-spin rounded-full h-8 w-8 border-b-2 border-primary"></div>
              <p className="mt-3 text-sm">Loading servers...</p>
            </div>
          ) : error ? (
            <div className="flex flex-col items-center justify-center h-full p-8 text-center">
              <p className="font-semibold text-destructive">Error loading servers</p>
              <p className="text-sm text-muted-foreground mt-2">{error}</p>
            </div>
          ) : filteredServers.length === 0 ? (
            <div className="flex flex-col items-center justify-center h-full p-8 text-center">
              <p className="text-muted-foreground">
                {searchQuery ? 'No servers found' : 'No servers yet'}
              </p>
              {!searchQuery && (
                <Button
                  variant="outline"
                  size="sm"
                  onClick={handleAddNew}
                  className="mt-4"
                >
                  <Plus className="h-4 w-4 mr-2" />
                  Add Your First Server
                </Button>
              )}
            </div>
          ) : (
            <ServerList
              servers={filteredServers}
              onServerClick={handleConnect}
              onEdit={handleEdit}
              onToggleFavorite={handleToggleFavorite}
              onDelete={handleDelete}
              connectingServerId={connectingServerId}
            />
          )}
        </div>

        <Separator />

        {/* Footer */}
        <div className="p-3">
          <Button
            className="w-full"
            onClick={handleAddNew}
            disabled={loading}
          >
            <Plus className="h-4 w-4 mr-2" />
            Add New Server
          </Button>
        </div>

      {/* Add/Edit Form Modal */}
      {showAddEditForm && (
        <AddEditServerForm
          server={editingServer}
          onSave={handleFormSave}
          onCancel={handleFormCancel}
        />
      )}

      {/* Preferences Window */}
      {showPreferences && (
        <PreferencesWindow
          onClose={() => setShowPreferences(false)}
        />
      )}
      </div>
    </>
  );
}
