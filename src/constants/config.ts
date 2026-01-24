import { Palette, Settings } from "lucide-react";
import AppearanceSection from "@/components/settings/sections/appearance";
import GeneralSection from "@/components/settings/sections/general";

export type SettingsTabId = "general" | "appearance";

export interface SettingsTab {
  id: SettingsTabId;
  label: string;
  icon: React.ElementType;
  component: React.ComponentType;
}

export const SETTINGS_TABS: SettingsTab[] = [
  {
    id: "general",
    label: "General",
    icon: Settings,
    component: GeneralSection,
  },
  {
    id: "appearance",
    label: "Appearance",
    icon: Palette,
    component: AppearanceSection,
  },
];
