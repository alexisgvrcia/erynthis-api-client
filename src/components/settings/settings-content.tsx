import { SETTINGS_TABS, type SettingsTabId } from "./config";

interface SettingsContentProps {
    activeTab: SettingsTabId;
}

const SettingsContent = ({ activeTab }: SettingsContentProps) => {
    const activeSection = SETTINGS_TABS.find((tab) => tab.id === activeTab);
    const ActiveComponent = activeSection?.component;

    return (
        <div className="flex-1 bg-background rounded-r-lg flex flex-col min-w-0">
            <div className="px-4 py-3 border-b border-border shrink-0">
                <h1 className="text-sm font-semibold text-foreground capitalize">
                    {activeSection?.label || activeTab}
                </h1>
            </div>

            <div className="flex-1 overflow-y-auto p-4 min-h-0">
                {ActiveComponent ? <ActiveComponent /> : null}
            </div>
        </div>
    );
};

export default SettingsContent;
