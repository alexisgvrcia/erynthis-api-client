import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import TitleBar from "@/components/title-bar";
import { ThemeProvider } from "@/providers/theme-provider";
import type { SettingsTabId } from "@/types/config";
import SettingsContent from "./settings-content";
import SettingsSidebar from "./settings-sidebar";

const SettingsWindow = () => {
  const [activeTab, setActiveTab] = useState<SettingsTabId>("general");

  useEffect(() => {
    void invoke("reveal_settings");
  }, []);

  return (
    <ThemeProvider>
      <div className="h-screen min-h-0 bg-secondary flex flex-col overflow-hidden">
        <TitleBar title="Settings" showSettings={false} />
        <div className="flex flex-1 min-h-0 gap-2 p-2">
          <SettingsSidebar
            activeTab={activeTab}
            onTabChange={setActiveTab}
            className="rounded-none border-0"
          />
          <SettingsContent activeTab={activeTab} />
        </div>
      </div>
    </ThemeProvider>
  );
};

export default SettingsWindow;
