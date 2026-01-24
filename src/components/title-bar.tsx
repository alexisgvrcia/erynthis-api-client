import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { platform } from "@tauri-apps/plugin-os";
import { Maximize2, Minimize2, Minus, Settings, X } from "lucide-react";
import { useEffect, useState } from "react";
import SettingsModal from "@/components/settings/settings-modal";

const TitleBar = () => {
  const [currentPlatform, setCurrentPlatform] = useState<string>(() => {
    if (typeof navigator !== "undefined") {
      if (navigator.userAgent.includes("Mac")) {
        return "macos";
      } else if (navigator.userAgent.includes("Linux")) {
        return "linux";
      } else {
        return "windows";
      }
    }
    return "other";
  });

  const [isMaximized, setIsMaximized] = useState(false);
  const [currentWindow, setCurrentWindow] = useState<any>(null);
  const [isSettingsOpen, setIsSettingsOpen] = useState(false);

  useEffect(() => {
    const initWindow = async () => {
      const window = getCurrentWindow();
      setCurrentWindow(window);

      try {
        const platformName = platform();
        setCurrentPlatform(platformName);
      } catch (error) {
        console.error("Error getting platform:", error);
      }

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
      await currentWindow?.toggleMaximize();
      const maximized = await currentWindow?.isMaximized();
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
        className="relative z-50 flex select-none items-center justify-between bg-background border-b border-border shrink-0 h-9 px-2"
      >
        <div
          data-tauri-drag-region
          className="flex items-center justify-center flex-1"
        >
          <h1
            data-tauri-drag-region
            className="text-[11px] font-medium text-primary select-none cursor-default"
          >
            Erynthis
          </h1>
        </div>

        <div className="flex items-center">
          <button
            type="button"
            onClick={() => setIsSettingsOpen(true)}
            className="flex h-7 w-7 items-center justify-center transition-colors hover:bg-primary/10 rounded mr-1"
            title="Settings"
          >
            <Settings className="h-3.5 w-3.5 text-muted hover:text-foreground" />
          </button>

          {isLinux && (
            <div className="flex items-center ml-2">
              <button
                type="button"
                onClick={handleMinimize}
                className="flex h-7 w-9 items-center justify-center transition-colors hover:bg-primary/10"
                title="Minimize"
              >
                <Minus className="h-3 w-3 text-muted" />
              </button>
              <button
                type="button"
                onClick={handleToggleMaximize}
                className="flex h-7 w-9 items-center justify-center transition-colors hover:bg-primary/10"
                title={isMaximized ? "Restore" : "Maximize"}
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
                className="group flex h-7 w-9 items-center justify-center transition-colors hover:bg-primary"
                title="Close"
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
