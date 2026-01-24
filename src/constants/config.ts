import { Palette, Settings } from "lucide-react";
import AppearanceSection from "@/components/settings/sections/appearance";
import GeneralSection from "@/components/settings/sections/general";
import type { SettingsTab } from "@/types/config";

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
