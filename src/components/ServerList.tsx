import { Server } from '../types';
import { Badge } from './ui/badge';
import { Button } from './ui/button';
import { Separator } from './ui/separator';
import { Star, Edit, Trash2, Loader2 } from 'lucide-react';

interface ServerListProps {
  servers: Server[];
  onServerClick: (serverId: string) => void;
  onEdit: (serverId: string) => void;
  onToggleFavorite: (serverId: string) => void;
  onDelete: (serverId: string) => void;
  connectingServerId?: string | null;
}

export function ServerList({
  servers,
  onServerClick,
  onEdit,
  onToggleFavorite,
  onDelete,
  connectingServerId,
}: ServerListProps) {
  // Separate favorites from regular servers
  const allFavorites = servers.filter((s) => s.isFavorite);
  
  // Sort favorites by last_connected_at (most recent first) and limit to 3
  const favoriteServers = allFavorites
    .sort((a, b) => {
      if (!a.lastConnectedAt) return 1;
      if (!b.lastConnectedAt) return -1;
      return new Date(b.lastConnectedAt).getTime() - new Date(a.lastConnectedAt).getTime();
    })
    .slice(0, 3);
  
  const regularServers = servers.filter((s) => !s.isFavorite);

  // Group servers by tags
  const serversByTag = new Map<string, Server[]>();
  const untaggedServers: Server[] = [];

  regularServers.forEach((server) => {
    if (server.tags.length === 0) {
      untaggedServers.push(server);
    } else {
      server.tags.forEach((tag) => {
        if (!serversByTag.has(tag)) {
          serversByTag.set(tag, []);
        }
        serversByTag.get(tag)!.push(server);
      });
    }
  });

  if (servers.length === 0) {
    return null;
  }

  return (
    <div className="divide-y divide-border">
      {/* Favorites Section */}
      {favoriteServers.length > 0 && (
        <div>
          <div className="px-4 py-2 bg-muted/30">
            <div className="flex items-center justify-between">
              <div className="flex items-center gap-2">
                <Star className="h-3.5 w-3.5 fill-current text-yellow-500" />
                <span className="text-xs font-semibold text-muted-foreground uppercase tracking-wide">
                  Favorites
                </span>
              </div>
              {allFavorites.length > 3 && (
                <span className="text-xs text-muted-foreground">
                  {favoriteServers.length} of {allFavorites.length}
                </span>
              )}
            </div>
          </div>
          {favoriteServers.map((server, index) => (
            <div key={server.id}>
              <ServerItem
                server={server}
                onConnect={onServerClick}
                onEdit={onEdit}
                onToggleFavorite={onToggleFavorite}
                onDelete={onDelete}
                isConnecting={connectingServerId === server.id}
              />
              {index < favoriteServers.length - 1 && <Separator />}
            </div>
          ))}
        </div>
      )}

      {/* Tagged Servers */}
      {Array.from(serversByTag.entries()).map(([tag, tagServers]) => (
        <div key={tag}>
          <div className="px-4 py-2 bg-muted/30">
            <span className="text-xs font-semibold text-muted-foreground uppercase tracking-wide">
              {tag}
            </span>
          </div>
          {tagServers.map((server, index) => (
            <div key={server.id}>
              <ServerItem
                server={server}
                onConnect={onServerClick}
                onEdit={onEdit}
                onToggleFavorite={onToggleFavorite}
                onDelete={onDelete}
                isConnecting={connectingServerId === server.id}
              />
              {index < tagServers.length - 1 && <Separator />}
            </div>
          ))}
        </div>
      ))}

      {/* Untagged Servers */}
      {untaggedServers.length > 0 && (
        <div>
          {(favoriteServers.length > 0 || serversByTag.size > 0) && (
            <div className="px-4 py-2 bg-muted/30">
              <span className="text-xs font-semibold text-muted-foreground uppercase tracking-wide">
                Other Servers
              </span>
            </div>
          )}
          {untaggedServers.map((server, index) => (
            <div key={server.id}>
              <ServerItem
                server={server}
                onConnect={onServerClick}
                onEdit={onEdit}
                onToggleFavorite={onToggleFavorite}
                onDelete={onDelete}
                isConnecting={connectingServerId === server.id}
              />
              {index < untaggedServers.length - 1 && <Separator />}
            </div>
          ))}
        </div>
      )}
    </div>
  );
}

interface ServerItemProps {
  server: Server;
  onConnect: (serverId: string) => void;
  onEdit: (serverId: string) => void;
  onToggleFavorite: (serverId: string) => void;
  onDelete: (serverId: string) => void;
  isConnecting?: boolean;
}

function ServerItem({ server, onConnect, onEdit, onToggleFavorite, onDelete, isConnecting }: ServerItemProps) {
  const handleDelete = (e: React.MouseEvent) => {
    e.stopPropagation();
    if (window.confirm(`Are you sure you want to delete "${server.name}"? The PEM file will not be deleted.`)) {
      onDelete(server.id);
    }
  };
  
  return (
    <div 
      className={`px-4 py-3 hover:bg-accent/50 cursor-pointer group transition-colors ${
        isConnecting ? 'opacity-60 pointer-events-none' : ''
      }`}
      onClick={() => !isConnecting && onConnect(server.id)}
    >
      <div className="flex items-start justify-between gap-3">
        <div className="flex-1 min-w-0 space-y-1">
          <div className="flex items-center gap-2">
            {isConnecting && (
              <Loader2 className="h-3.5 w-3.5 animate-spin text-primary" />
            )}
            <h3 className="text-sm font-semibold text-foreground truncate">
              {server.name}
            </h3>
            {server.isFavorite && (
              <Star className="h-3.5 w-3.5 fill-current text-yellow-500" />
            )}
          </div>
          <p className="text-xs text-muted-foreground truncate font-mono">
            {server.user}@{server.host}
            {server.port !== 22 && `:${server.port}`}
          </p>
          {server.tags.length > 0 && (
            <div className="flex gap-1 flex-wrap">
              {server.tags.map((tag) => (
                <Badge key={tag} variant="secondary" className="text-xs">
                  {tag}
                </Badge>
              ))}
            </div>
          )}
        </div>
        
        {/* Action Buttons */}
        <div className="flex gap-0.5 opacity-0 group-hover:opacity-100 transition-opacity">
          <Button
            variant="ghost"
            size="icon"
            className="h-7 w-7"
            onClick={(e) => {
              e.stopPropagation();
              onToggleFavorite(server.id);
            }}
            title={server.isFavorite ? "Remove from favorites" : "Add to favorites"}
          >
            <Star className={`h-3.5 w-3.5 ${server.isFavorite ? 'fill-current text-yellow-500' : ''}`} />
          </Button>
          <Button
            variant="ghost"
            size="icon"
            className="h-7 w-7"
            onClick={(e) => {
              e.stopPropagation();
              onEdit(server.id);
            }}
            title="Edit server"
          >
            <Edit className="h-3.5 w-3.5" />
          </Button>
          <Button
            variant="ghost"
            size="icon"
            className="h-7 w-7 text-destructive hover:text-destructive"
            onClick={handleDelete}
            title="Delete server"
          >
            <Trash2 className="h-3.5 w-3.5" />
          </Button>
        </div>
      </div>
    </div>
  );
}
