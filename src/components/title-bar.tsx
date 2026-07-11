import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow, type Window } from "@tauri-apps/api/window";
import {
  Maximize as Maximize2,
  Minimize as Minimize2,
  Minus,
  Settings,
  X,
} from "reicon-react";
import { useEffect, useState } from "react";
import SettingsModal from "@/components/settings/settings-modal";
import { usePlatform } from "@/hooks/use-platform";

const TitleBar = () => {
  const currentPlatform = usePlatform();
  const [isMaximized, setIsMaximized] = useState(false);
  const [currentWindow, setCurrentWindow] = useState<Window | null>(null);
  const [isSettingsOpen, setIsSettingsOpen] = useState(false);

  useEffect(() => {
    const initWindow = async () => {
      const window = getCurrentWindow();
      setCurrentWindow(window);

      try {
        const maximized = await window.isMaximized();
        setIsMaximized(maximized);
      } catch (error) {
        console.error("Error checking maximized state:", error);
      }
    };

    initWindow();

    const unlistenPromise = listen("open-settings", () => {
      setIsSettingsOpen(true);
    });

    return () => {
      unlistenPromise.then((unlisten) => unlisten());
    };
  }, []);

  const handleMinimize = async () => {
    try {
      await currentWindow?.minimize();
    } catch (error) {
      console.error("Error minimizing window:", error);
    }
  };

  const handleToggleMaximize = async () => {
    try {
      if (!currentWindow) return;
      await currentWindow.toggleMaximize();
      const maximized = await currentWindow.isMaximized();
      setIsMaximized(maximized);
    } catch (error) {
      console.error("Error toggling maximize:", error);
    }
  };

  const handleClose = async () => {
    try {
      await currentWindow?.close();
    } catch (error) {
      console.error("Error closing window:", error);
    }
  };

  const isLinux = currentPlatform === "linux";

  return (
    <>
      <div
        data-tauri-drag-region
        className="relative z-50 flex select-none items-center justify-end bg-background border-b border-border shrink-0 h-9 px-2"
      >
        <div
          data-tauri-drag-region
          className="pointer-events-none absolute inset-0 flex items-center justify-center"
        >
          <h1
            data-tauri-drag-region
            className="text-xs font-semibold tracking-[-0.01em] text-foreground select-none cursor-default"
          >
            Erynthis
          </h1>
        </div>

        <div className="flex items-center">
          <button
            type="button"
            onClick={() => setIsSettingsOpen(true)}
            className="flex h-7 w-7 items-center justify-center rounded-md mr-1 text-muted hover:text-foreground hover:bg-secondary"
            aria-label="Open settings"
          >
            <Settings className="h-3.5 w-3.5" />
          </button>

          {isLinux && (
            <div className="flex items-center ml-2">
              <button
                type="button"
                onClick={handleMinimize}
                className="flex h-7 w-9 items-center justify-center hover:bg-secondary"
                aria-label="Minimize window"
              >
                <Minus className="h-3 w-3 text-muted" />
              </button>
              <button
                type="button"
                onClick={handleToggleMaximize}
                className="flex h-7 w-9 items-center justify-center hover:bg-secondary"
                aria-label={isMaximized ? "Restore window" : "Maximize window"}
              >
                {isMaximized ? (
                  <Minimize2 className="h-3 w-3 text-muted" />
                ) : (
                  <Maximize2 className="h-3 w-3 text-muted" />
                )}
              </button>
              <button
                type="button"
                onClick={handleClose}
                className="group flex h-7 w-9 items-center justify-center hover:bg-red-500 hover:text-white"
                aria-label="Close window"
              >
                <X className="h-3 w-3 text-muted group-hover:text-white" />
              </button>
            </div>
          )}
        </div>
      </div>

      <SettingsModal
        isOpen={isSettingsOpen}
        onClose={() => setIsSettingsOpen(false)}
      />
    </>
  );
};

export default TitleBar;
