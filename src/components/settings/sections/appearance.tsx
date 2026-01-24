import { Laptop, Moon, Sun } from "lucide-react";
import Dropdown from "@/components/ui/drop-down";
import { THEMES } from "@/constants/config";
import { useTheme } from "@/providers/theme-provider";
import { useUIStore } from "@/store/ui-store";
import type { DropdownOption } from "@/types/data";

const AppearanceSection = () => {
  const { theme, setTheme } = useTheme();
  const { settings, updateSettings } = useUIStore();

  const themeOptions: DropdownOption[] = [
    { value: "light", label: "Light", icon: Sun },
    { value: "dark", label: "Dark", icon: Moon },
    { value: "system", label: "System", icon: Laptop },
  ];

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div className="space-y-0.5">
          <p className="text-xs font-medium text-foreground">Mode</p>
          <span className="text-[10px] text-muted">
            Select the application theme
          </span>
        </div>
        <div className="w-36">
          <Dropdown
            options={themeOptions}
            value={theme}
            onChange={(value) => setTheme(value as "light" | "dark" | "system")}
            showIcon={true}
          />
        </div>
      </div>

      <div className="flex items-center justify-between">
        <div className="space-y-0.5">
          <p className="text-xs font-medium text-foreground">Light Theme</p>
          <span className="text-[10px] text-muted">
            Syntax highlighting for light mode
          </span>
        </div>
        <div className="w-36">
          <Dropdown
            options={THEMES.filter((t) => t.type === "light").map((t) => ({
              value: t.id,
              label: t.name,
            }))}
            value={settings.lightTheme}
            onChange={(value) => updateSettings({ lightTheme: value })}
          />
        </div>
      </div>

      <div className="flex items-center justify-between">
        <div className="space-y-0.5">
          <p className="text-xs font-medium text-foreground">Dark Theme</p>
          <span className="text-[10px] text-muted">
            Syntax highlighting for dark mode
          </span>
        </div>
        <div className="w-36">
          <Dropdown
            options={THEMES.filter((t) => t.type === "dark").map((t) => ({
              value: t.id,
              label: t.name,
            }))}
            value={settings.darkTheme}
            onChange={(value) => updateSettings({ darkTheme: value })}
          />
        </div>
      </div>
    </div>
  );
};

export default AppearanceSection;
