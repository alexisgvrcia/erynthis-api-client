import {
  createContext,
  type ReactNode,
  useContext,
  useEffect,
  useState,
} from "react";
import { THEMES } from "@/constants/config";
import { useUIStore } from "@/store/ui-store";
import { hexToRgba } from "@/utils";

type Theme = "light" | "dark" | "system";

interface ThemeContextType {
  theme: Theme;
  toggleTheme: () => void;
  setTheme: (theme: Theme) => void;
  isDarkMode: boolean;
}

const ThemeContext = createContext<ThemeContextType | undefined>(undefined);

interface ThemeProviderProps {
  children: ReactNode;
}

export const ThemeProvider = ({ children }: ThemeProviderProps) => {
  const { settings, updateSettings } = useUIStore();
  const [systemTheme, setSystemTheme] = useState<"light" | "dark">("light");

  useEffect(() => {
    const mediaQuery = window.matchMedia("(prefers-color-scheme: dark)");
    setSystemTheme(mediaQuery.matches ? "dark" : "light");

    const handleChange = (e: MediaQueryListEvent) => {
      setSystemTheme(e.matches ? "dark" : "light");
    };

    mediaQuery.addEventListener("change", handleChange);
    return () => mediaQuery.removeEventListener("change", handleChange);
  }, []);

  const toggleTheme = () => {
    let currentEffectiveTheme = settings.theme;
    if (settings.theme === "system") {
      currentEffectiveTheme = systemTheme;
    }

    const newTheme = currentEffectiveTheme === "light" ? "dark" : "light";
    updateSettings({ theme: newTheme });
  };

  const setTheme = (theme: Theme) => {
    updateSettings({ theme });
  };

  const isDarkMode =
    settings.theme === "dark" ||
    (settings.theme === "system" && systemTheme === "dark");

  useEffect(() => {
    const root = document.documentElement;
    root.classList.remove("light", "dark");
    root.classList.add(isDarkMode ? "dark" : "light");

    const themeId = isDarkMode ? settings.darkTheme : settings.lightTheme;

    if (themeId && themeId.startsWith("erynthis")) {
      root.style.removeProperty("--color-background");
      root.style.removeProperty("--color-foreground");
      root.style.removeProperty("--color-primary");
      root.style.removeProperty("--color-primary-foreground");
      root.style.removeProperty("--color-muted");
      root.style.removeProperty("--color-border");
      return;
    }

    const themeConfig = THEMES.find((t) => t.id === themeId);
    if (!themeConfig) return;

    const colors = (themeConfig.theme as any).colors || {};

    const getColor = (key: string, fallback?: string) =>
      colors[key] || fallback;

    const bg = getColor("editor.background");
    if (bg) root.style.setProperty("--color-background", bg);

    const fg = getColor("editor.foreground");
    if (fg) root.style.setProperty("--color-foreground", fg);

    const primary =
      getColor("activityBar.foreground") || getColor("textLink.foreground");
    if (primary) root.style.setProperty("--color-primary", primary);

    const primaryFg =
      getColor("activityBarBadge.foreground") ||
      (isDarkMode ? "#000000" : "#FFFFFF");
    if (primaryFg)
      root.style.setProperty("--color-primary-foreground", primaryFg);

    const muted =
      getColor("tab.inactiveForeground") || getColor("descriptionForeground");
    if (muted) root.style.setProperty("--color-muted", muted);

    const border =
      getColor("panel.border") ||
      getColor("sideBar.border") ||
      getColor("focusBorder");
    if (border) {
      let borderColor = border;
      if (themeId.startsWith("vesper")) {
        borderColor = hexToRgba(border, 0.1);
      }
      if (themeId.startsWith("one-light")) {
        borderColor = hexToRgba(border, 0.2);
      }
      root.style.setProperty("--color-border", borderColor);
    }
  }, [isDarkMode, settings.darkTheme, settings.lightTheme]);

  const value: ThemeContextType = {
    theme: settings.theme,
    toggleTheme,
    setTheme,
    isDarkMode,
  };

  return (
    <ThemeContext.Provider value={value}>{children}</ThemeContext.Provider>
  );
};

export const useTheme = () => {
  const context = useContext(ThemeContext);
  if (context === undefined) {
    throw new Error("useTheme must be used within a ThemeProvider");
  }
  return context;
};
