import { useState, useMemo } from 'react';
import { Server } from '../types';

export function useSearch(servers: Server[]) {
  const [searchQuery, setSearchQuery] = useState('');

  const filteredServers = useMemo(() => {
    if (!searchQuery.trim()) {
      return servers;
    }

    const query = searchQuery.toLowerCase().trim();
    
    return servers.filter((server) => {
      // Search in name
      if (server.name.toLowerCase().includes(query)) {
        return true;
      }
      
      // Search in host
      if (server.host.toLowerCase().includes(query)) {
        return true;
      }
      
      // Search in user
      if (server.user.toLowerCase().includes(query)) {
        return true;
      }
      
      // Search in tags
      if (server.tags.some((tag) => tag.toLowerCase().includes(query))) {
        return true;
      }
      
      return false;
    });
  }, [servers, searchQuery]);

  return {
    searchQuery,
    setSearchQuery,
    filteredServers,
  };
}
