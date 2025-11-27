import { useEffect, useState } from 'react';
import { getServers, addServer, deleteServer } from './api';
import { Server } from './types';

export function TestStorage() {
  const [servers, setServers] = useState<Server[]>([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const loadServers = async () => {
    try {
      setLoading(true);
      setError(null);
      const data = await getServers();
      setServers(data);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setLoading(false);
    }
  };

  const handleAddTestServer = async () => {
    try {
      setLoading(true);
      setError(null);
      await addServer({
        name: 'Test Server',
        host: 'example.com',
        user: 'testuser',
        port: 22,
        pemPath: '/Users/test/.ssh/test.pem',
        tags: ['test'],
        notes: 'This is a test server',
      });
      await loadServers();
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setLoading(false);
    }
  };

  const handleDeleteServer = async (id: string) => {
    try {
      setLoading(true);
      setError(null);
      await deleteServer(id);
      await loadServers();
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    loadServers();
  }, []);

  return (
    <div className="p-4">
      <h2 className="text-xl font-bold mb-4">Storage Test</h2>
      
      {error && (
        <div className="bg-red-100 border border-red-400 text-red-700 px-4 py-3 rounded mb-4">
          {error}
        </div>
      )}
      
      <button
        onClick={handleAddTestServer}
        disabled={loading}
        className="bg-blue-500 hover:bg-blue-700 text-white font-bold py-2 px-4 rounded mb-4 disabled:opacity-50"
      >
        Add Test Server
      </button>
      
      <div className="space-y-2">
        <h3 className="font-semibold">Servers ({servers.length}):</h3>
        {servers.map((server) => (
          <div key={server.id} className="border p-3 rounded flex justify-between items-center">
            <div>
              <div className="font-medium">{server.name}</div>
              <div className="text-sm text-gray-600">
                {server.user}@{server.host}:{server.port}
              </div>
              <div className="text-xs text-gray-500">{server.pemPath}</div>
            </div>
            <button
              onClick={() => handleDeleteServer(server.id)}
              disabled={loading}
              className="bg-red-500 hover:bg-red-700 text-white font-bold py-1 px-3 rounded text-sm disabled:opacity-50"
            >
              Delete
            </button>
          </div>
        ))}
      </div>
    </div>
  );
}
