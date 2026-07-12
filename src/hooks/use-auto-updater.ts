import { relaunch } from "@tauri-apps/plugin-process";
import type { Update } from "@tauri-apps/plugin-updater";
import { useEffect } from "react";
import { create } from "zustand";
import { checkForUpdates } from "@/services/auto-updater";
import { useUIStore } from "@/store/ui-store";

export type UpdateStatus =
  | "IDLE"
  | "CHECKING"
  | "AVAILABLE"
  | "DOWNLOADING"
  | "DOWNLOADED"
  | "UP_TO_DATE"
  | "ERROR";

interface AutoUpdaterStore {
  updateAvailable: Update | null;
  status: UpdateStatus;
  progress: number;
  error: string | null;
  check: () => Promise<void>;
  install: () => Promise<void>;
  restart: () => Promise<void>;
}

const useAutoUpdaterStore = create<AutoUpdaterStore>((set, get) => {
  const installUpdate = async (update: Update) => {
    try {
      set({ status: "DOWNLOADING", progress: 0 });

      let contentLength = 0;
      let downloaded = 0;

      await update.downloadAndInstall((event) => {
        switch (event.event) {
          case "Started":
            contentLength = event.data.contentLength || 0;
            break;
          case "Progress":
            downloaded += event.data.chunkLength;
            if (contentLength > 0) {
              set({ progress: Math.round((downloaded / contentLength) * 100) });
            }
            break;
          case "Finished":
            set({ status: "DOWNLOADED" });
            break;
        }
      });

      set({ status: "DOWNLOADED" });
    } catch {
      set({ error: "Failed to install update", status: "ERROR" });
    }
  };

  return {
    updateAvailable: null,
    status: "IDLE",
    progress: 0,
    error: null,
    check: async () => {
      if (["CHECKING", "DOWNLOADING"].includes(get().status)) return;

      try {
        set({ status: "CHECKING", error: null });
        const update = await checkForUpdates();
        if (update) {
          set({ updateAvailable: update, status: "AVAILABLE" });
          await installUpdate(update);
        } else {
          set({ status: "UP_TO_DATE" });
          setTimeout(() => set({ status: "IDLE" }), 3000);
        }
      } catch {
        set({ error: "Failed to check for updates", status: "ERROR" });
      }
    },
    install: async () => {
      const update = get().updateAvailable;
      if (update) await installUpdate(update);
    },
    restart: relaunch,
  };
});

export const useAutoUpdater = () => {
  const autoUpdate = useUIStore((state) => state.settings.autoUpdate);
  const updater = useAutoUpdaterStore();

  useEffect(() => {
    if (autoUpdate) {
      void updater.check();
    }
  }, [autoUpdate, updater.check]);

  return updater;
};
