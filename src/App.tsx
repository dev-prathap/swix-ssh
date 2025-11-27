import { useEffect } from 'react';
import { TrayPopover } from './components';
import { invoke } from '@tauri-apps/api/core';

function App() {
  useEffect(() => {
    const handleEscape = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        invoke('close_popover');
      }
    };

    // Close on Escape key
    window.addEventListener('keydown', handleEscape);

    // Don't auto-close on focus loss to prevent closing when file picker opens
    // Users can close with Escape key or close button

    return () => {
      window.removeEventListener('keydown', handleEscape);
    };
  }, []);

  return (
    <div className="min-h-screen bg-white">
      <TrayPopover />
    </div>
  );
}

export default App;
