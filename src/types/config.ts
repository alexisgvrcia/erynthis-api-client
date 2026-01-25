export type SettingsTabId = "general" | "appearance";

export interface SettingsTab {
  id: SettingsTabId;
  label: string;
  icon: React.ElementType;
  component: React.ComponentType;
}
