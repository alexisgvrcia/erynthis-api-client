import { useEffect, useState, useCallback } from "react";
import { useUIStore } from "@/store/ui-store";
import { checkForUpdates } from "@/services/auto-updater";
import type { Update } from "@tauri-apps/plugin-updater";
import { relaunch } from "@tauri-apps/plugin-process";

export type UpdateStatus = 
  | 'IDLE' 
  | 'CHECKING' 
  | 'AVAILABLE' 
  | 'DOWNLOADING' 
  | 'DOWNLOADED' 
  | 'UP_TO_DATE' 
  | 'ERROR';

export const useAutoUpdater = () => {
  const { settings } = useUIStore();
  const [updateAvailable, setUpdateAvailable] = useState<Update | null>(null);
  const [status, setStatus] = useState<UpdateStatus>('IDLE');
  const [progress, setProgress] = useState<number>(0);
  const [error, setError] = useState<string | null>(null);

  const check = useCallback(async () => {
    try {
      setStatus('CHECKING');
      setError(null);
      const update = await checkForUpdates();
      if (update) {
        setUpdateAvailable(update);
        setStatus('AVAILABLE');
        handleInstall(update); 
      } else {
        setStatus('UP_TO_DATE');
        setTimeout(() => setStatus('IDLE'), 3000);
      }
    } catch (err: any) {
      setError(err.message || 'Failed to check for updates');
      setStatus('ERROR');
    }
  }, []);

  const handleInstall = useCallback(async (update: Update) => {
    try {
      setStatus('DOWNLOADING');
      setProgress(0);
      
      let contentLength = 0;
      let downloaded = 0;

      await update.downloadAndInstall((event) => {
        switch (event.event) {
          case 'Started':
            contentLength = event.data.contentLength || 0;
            break;
          case 'Progress':
            downloaded += event.data.chunkLength;
            if (contentLength > 0) {
              setProgress(Math.round((downloaded / contentLength) * 100));
            }
            break;
          case 'Finished':
            setStatus('DOWNLOADED');
            break;
        }
      });
      
      setStatus('DOWNLOADED');
    } catch (err: any) {
      setError(err.message || 'Failed to install update');
      setStatus('ERROR');
    }
  }, []);

  const install = useCallback(async () => {
    if (updateAvailable) {
      await handleInstall(updateAvailable);
    }
  }, [updateAvailable, handleInstall]);

  const restart = useCallback(async () => {
    await relaunch();
  }, []);

  useEffect(() => {
    if (settings.autoUpdate) {
      check();
    }
  }, [settings.autoUpdate, check]);

  return { 
    updateAvailable, 
    status, 
    progress, 
    error, 
    check, 
    install,
    restart 
  };
};
