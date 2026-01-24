import { useCallback } from "react";
import { cn } from "@/utils";
import { SETTINGS_TABS, type SettingsTabId } from "./config";

interface SettingsSidebarProps {
    activeTab: SettingsTabId;
    onTabChange: (tab: SettingsTabId) => void;
    className?: string;
}

const SettingsSidebar = ({
    activeTab,
    onTabChange,
    className,
}: SettingsSidebarProps) => {
    const handleTabClick = useCallback(
        (tab: SettingsTabId) => {
            onTabChange(tab);
        },
        [onTabChange],
    );

    return (
        <div
            className={cn(
                "w-52 bg-secondary rounded-l-lg flex flex-col border-r border-border shrink-0 h-full",
                className,
            )}
        >
            <div className="px-3 py-2.5 border-b border-border shrink-0">
                <h2 className="text-xs font-semibold text-foreground">Settings</h2>
            </div>

            <div className="flex-1 overflow-y-auto min-h-0 py-2">
                {SETTINGS_TABS.map((tab) => (
                    <button
                        key={tab.id}
                        type="button"
                        className={cn(
                            "w-full px-3 py-2 cursor-pointer transition-colors text-left flex items-center gap-2",
                            activeTab === tab.id
                                ? "bg-primary/10 text-foreground"
                                : "text-muted hover:bg-primary/5 hover:text-foreground",
                        )}
                        onClick={() => handleTabClick(tab.id)}
                    >
                        <tab.icon className="h-3.5 w-3.5 shrink-0" />
                        <span className="text-xs font-medium">{tab.label}</span>
                    </button>
                ))}
            </div>
        </div>
    );
};

export default SettingsSidebar;
