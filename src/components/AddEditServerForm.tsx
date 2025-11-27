import { useState, useEffect } from 'react';
import { Server, ServerInput, TerminalApp } from '../types';
import { addServer, updateServer } from '../api/servers';
import { detectTerminals } from '../api/ssh';
import { open } from '@tauri-apps/plugin-dialog';
import { Button } from './ui/button';
import { Input } from './ui/input';
import { Separator } from './ui/separator';
import { X, FolderOpen } from 'lucide-react';

interface AddEditServerFormProps {
  server?: Server; // undefined for add, populated for edit
  onSave: () => Promise<void>;
  onCancel: () => void;
}

export function AddEditServerForm({ server, onSave, onCancel }: AddEditServerFormProps) {
  const isEditMode = !!server;

  // Form state
  const [name, setName] = useState(server?.name || '');
  const [host, setHost] = useState(server?.host || '');
  const [user, setUser] = useState(server?.user || '');
  const [port, setPort] = useState(server?.port?.toString() || '22');
  const [pemPath, setPemPath] = useState(server?.pemPath || '');
  const [tags, setTags] = useState(server?.tags.join(', ') || '');
  const [preferredTerminal, setPreferredTerminal] = useState<TerminalApp>(
    server?.preferredTerminal || TerminalApp.Terminal
  );
  const [notes, setNotes] = useState(server?.notes || '');

  // UI state
  const [availableTerminals, setAvailableTerminals] = useState<TerminalApp[]>([]);
  const [errors, setErrors] = useState<Record<string, string>>({});
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);

  // Load available terminals on mount
  useEffect(() => {
    const loadTerminals = async () => {
      try {
        const terminals = await detectTerminals();
        setAvailableTerminals(terminals);
      } catch (err) {
        console.error('Failed to detect terminals:', err);
        // Default to Terminal.app if detection fails
        setAvailableTerminals([TerminalApp.Terminal]);
      }
    };
    loadTerminals();
  }, []);

  const handlePemFilePicker = async () => {
    try {
      const selected = await open({
        directory: false,
        multiple: false,
        filters: [{
          name: 'PEM Files',
          extensions: ['pem', 'key']
        }, {
          name: 'All Files',
          extensions: ['*']
        }]
      });

      if (selected) {
        const path = Array.isArray(selected) ? selected[0] : selected;
        if (path) {
          setPemPath(path);
          // Clear PEM path error if it exists
          if (errors.pemPath) {
            setErrors(prev => {
              const newErrors = { ...prev };
              delete newErrors.pemPath;
              return newErrors;
            });
          }
        }
      }
    } catch (err) {
      console.error('Failed to open file picker:', err);
      setError(`Failed to open file picker: ${err instanceof Error ? err.message : 'Unknown error'}`);
    }
  };

  const validateForm = (): boolean => {
    const newErrors: Record<string, string> = {};

    // Validate required fields
    if (!name.trim()) {
      newErrors.name = 'Name is required';
    }
    if (!host.trim()) {
      newErrors.host = 'Host is required';
    }
    if (!user.trim()) {
      newErrors.user = 'User is required';
    }
    if (!pemPath.trim()) {
      newErrors.pemPath = 'PEM path is required';
    }

    // Validate port
    const portNum = parseInt(port, 10);
    if (isNaN(portNum) || portNum < 1 || portNum > 65535) {
      newErrors.port = 'Port must be between 1 and 65535';
    }

    setErrors(newErrors);
    return Object.keys(newErrors).length === 0;
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();

    if (!validateForm()) {
      return;
    }

    setSaving(true);
    setError(null);

    try {
      const portNum = parseInt(port, 10);
      const tagArray = tags
        .split(',')
        .map(t => t.trim())
        .filter(t => t.length > 0);

      if (isEditMode && server) {
        // Update existing server
        const updatedServer: Server = {
          ...server,
          name: name.trim(),
          host: host.trim(),
          user: user.trim(),
          port: portNum,
          pemPath: pemPath.trim(),
          tags: tagArray,
          preferredTerminal,
          notes: notes.trim(),
        };
        await updateServer(updatedServer);
      } else {
        // Add new server
        const serverInput: ServerInput = {
          name: name.trim(),
          host: host.trim(),
          user: user.trim(),
          port: portNum,
          pemPath: pemPath.trim(),
          tags: tagArray,
          preferredTerminal,
          notes: notes.trim(),
        };
        await addServer(serverInput);
      }

      await onSave();
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to save server');
    } finally {
      setSaving(false);
    }
  };

  return (
    <div className="fixed inset-0 bg-black/50 flex items-center justify-center z-50 p-4">
      <div className="bg-background rounded-lg shadow-xl w-full max-w-2xl max-h-[90vh] overflow-hidden flex flex-col">
        {/* Header */}
        <div className="flex items-center justify-between p-6 border-b">
          <h2 className="text-xl font-semibold text-foreground">
            {isEditMode ? 'Edit Server' : 'Add New Server'}
          </h2>
          <Button
            variant="ghost"
            size="icon"
            onClick={onCancel}
            disabled={saving}
          >
            <X className="h-4 w-4" />
          </Button>
        </div>

        {/* Content */}
        <div className="flex-1 overflow-y-auto p-6">
          {error && (
            <div className="mb-4 p-3 bg-destructive/10 border border-destructive/20 rounded-lg">
              <p className="text-sm text-destructive">{error}</p>
            </div>
          )}

          <form onSubmit={handleSubmit} className="space-y-5">
            {/* Name */}
            <div className="space-y-2">
              <label htmlFor="name" className="text-sm font-medium text-foreground">
                Name <span className="text-destructive">*</span>
              </label>
              <Input
                id="name"
                type="text"
                value={name}
                onChange={(e) => setName(e.target.value)}
                className={errors.name ? 'border-destructive' : ''}
                placeholder="My Production Server"
              />
              {errors.name && (
                <p className="text-sm text-destructive">{errors.name}</p>
              )}
            </div>

            {/* Host & Port */}
            <div className="grid grid-cols-3 gap-4">
              <div className="col-span-2 space-y-2">
                <label htmlFor="host" className="text-sm font-medium text-foreground">
                  Host <span className="text-destructive">*</span>
                </label>
                <Input
                  id="host"
                  type="text"
                  value={host}
                  onChange={(e) => setHost(e.target.value)}
                  className={errors.host ? 'border-destructive' : ''}
                  placeholder="example.com"
                />
                {errors.host && (
                  <p className="text-sm text-destructive">{errors.host}</p>
                )}
              </div>

              <div className="space-y-2">
                <label htmlFor="port" className="text-sm font-medium text-foreground">
                  Port
                </label>
                <Input
                  id="port"
                  type="number"
                  value={port}
                  onChange={(e) => setPort(e.target.value)}
                  className={errors.port ? 'border-destructive' : ''}
                  placeholder="22"
                  min="1"
                  max="65535"
                />
                {errors.port && (
                  <p className="text-sm text-destructive">{errors.port}</p>
                )}
              </div>
            </div>

            {/* User */}
            <div className="space-y-2">
              <label htmlFor="user" className="text-sm font-medium text-foreground">
                User <span className="text-destructive">*</span>
              </label>
              <Input
                id="user"
                type="text"
                value={user}
                onChange={(e) => setUser(e.target.value)}
                className={errors.user ? 'border-destructive' : ''}
                placeholder="ubuntu"
              />
              {errors.user && (
                <p className="text-sm text-destructive">{errors.user}</p>
              )}
            </div>

            {/* PEM Path */}
            <div className="space-y-2">
              <label htmlFor="pemPath" className="text-sm font-medium text-foreground">
                PEM File <span className="text-destructive">*</span>
              </label>
              <div className="flex gap-2">
                <Input
                  id="pemPath"
                  type="text"
                  value={pemPath}
                  onChange={(e) => setPemPath(e.target.value)}
                  className={`flex-1 font-mono text-xs ${errors.pemPath ? 'border-destructive' : ''}`}
                  placeholder="~/.ssh/my-key.pem"
                />
                <Button
                  type="button"
                  variant="outline"
                  onClick={handlePemFilePicker}
                >
                  <FolderOpen className="h-4 w-4 mr-2" />
                  Browse
                </Button>
              </div>
              {errors.pemPath && (
                <p className="text-sm text-destructive">{errors.pemPath}</p>
              )}
            </div>

            {/* Tags */}
            <div className="space-y-2">
              <label htmlFor="tags" className="text-sm font-medium text-foreground">
                Tags
              </label>
              <Input
                id="tags"
                type="text"
                value={tags}
                onChange={(e) => setTags(e.target.value)}
                placeholder="production, aws, web-server"
              />
              <p className="text-xs text-muted-foreground">
                Separate multiple tags with commas
              </p>
            </div>

            {/* Preferred Terminal */}
            <div className="space-y-2">
              <label htmlFor="terminal" className="text-sm font-medium text-foreground">
                Preferred Terminal
              </label>
              <select
                id="terminal"
                value={preferredTerminal}
                onChange={(e) => setPreferredTerminal(e.target.value as TerminalApp)}
                className="flex h-9 w-full rounded-md border border-input bg-transparent px-3 py-1 text-sm shadow-sm transition-colors focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring"
              >
                {availableTerminals.map((terminal) => (
                  <option key={terminal} value={terminal}>
                    {terminal}
                  </option>
                ))}
              </select>
            </div>

            {/* Notes */}
            <div className="space-y-2">
              <label htmlFor="notes" className="text-sm font-medium text-foreground">
                Notes
              </label>
              <textarea
                id="notes"
                value={notes}
                onChange={(e) => setNotes(e.target.value)}
                rows={3}
                className="flex w-full rounded-md border border-input bg-transparent px-3 py-2 text-sm shadow-sm placeholder:text-muted-foreground focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring resize-none"
                placeholder="Additional notes about this server..."
              />
            </div>
          </form>
        </div>

        {/* Footer */}
        <Separator />
        <div className="p-4 flex justify-end gap-3">
          <Button
            type="button"
            variant="outline"
            onClick={onCancel}
            disabled={saving}
          >
            Cancel
          </Button>
          <Button
            type="submit"
            onClick={handleSubmit}
            disabled={saving}
          >
            {saving ? 'Saving...' : isEditMode ? 'Update Server' : 'Add Server'}
          </Button>
        </div>
      </div>
    </div>
  );
}
