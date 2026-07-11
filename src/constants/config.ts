import { Palette, Settings } from "reicon-react";
import type { ThemeRegistrationAny } from "shiki";
import AppearanceSection from "@/components/settings/sections/appearance";
import GeneralSection from "@/components/settings/sections/general";
import type { SettingsTab } from "@/types/config";
import catppuccinMocha from "@/utils/themes/dark/catppuccin-mocha-dark.json";
import githubDark from "@/utils/themes/dark/github-dark.json";
import oneDarkPro from "@/utils/themes/dark/one-dark-pro-dark.json";
import tokyoNight from "@/utils/themes/dark/tokyo-night-dark.json";
import vesper from "@/utils/themes/dark/vesper-dark.json";
import vitesseDark from "@/utils/themes/dark/vitesse-dark.json";
import erynthisDark from "@/utils/themes/erynthis-dark.json";
import erynthisLight from "@/utils/themes/erynthis-light.json";

import githubLight from "@/utils/themes/light/github-light.json";
import oneLight from "@/utils/themes/light/one-light.json";
import vitesseLight from "@/utils/themes/light/vitesse-light.json";

export interface ThemeConfig {
  id: string;
  name: string;
  type: "light" | "dark";
  theme: ThemeRegistrationAny;
}

export const THEMES: ThemeConfig[] = [
  {
    id: "erynthis-dark",
    name: "Erynthis Dark",
    type: "dark",
    theme: erynthisDark as any,
  },
  {
    id: "erynthis-light",
    name: "Erynthis Light",
    type: "light",
    theme: erynthisLight as any,
  },

  {
    id: "catppuccin-mocha",
    name: "Catppuccin Mocha",
    type: "dark",
    theme: catppuccinMocha as any,
  },
  {
    id: "github-dark",
    name: "GitHub Dark",
    type: "dark",
    theme: githubDark as any,
  },
  {
    id: "one-dark-pro",
    name: "One Dark Pro",
    type: "dark",
    theme: oneDarkPro as any,
  },
  {
    id: "tokyo-night",
    name: "Tokyo Night",
    type: "dark",
    theme: tokyoNight as any,
  },
  { id: "vesper", name: "Vesper", type: "dark", theme: vesper as any },
  {
    id: "vitesse-dark",
    name: "Vitesse Dark",
    type: "dark",
    theme: vitesseDark as any,
  },

  {
    id: "github-light",
    name: "GitHub Light",
    type: "light",
    theme: githubLight as any,
  },
  { id: "one-light", name: "One Light", type: "light", theme: oneLight as any },
  {
    id: "vitesse-light",
    name: "Vitesse Light",
    type: "light",
    theme: vitesseLight as any,
  },
];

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
