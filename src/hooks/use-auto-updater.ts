import { useEffect, useState } from "react";
import { useUIStore } from "@/store/ui-store";
import { checkForUpdates, installUpdate } from "@/services/auto-updater";
import type { Update } from "@tauri-apps/plugin-updater";

export const useAutoUpdater = () => {
  const { settings } = useUIStore();
  const [updateAvailable, setUpdateAvailable] = useState<Update | null>(null);

  useEffect(() => {
    if (!settings.autoUpdate) return;

    const initCheck = async () => {
      const update = await checkForUpdates();
      if (update) {
        setUpdateAvailable(update);
        await installUpdate(update);
      }
    };

    initCheck();
  }, [settings.autoUpdate]);

  return { updateAvailable };
};
