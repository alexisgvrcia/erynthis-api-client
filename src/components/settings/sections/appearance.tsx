import { Laptop, Moon, Sun } from "lucide-react";
import Dropdown from "@/components/ui/drop-down";
import { useTheme } from "@/providers/theme-provider";
import type { DropdownOption } from "@/types/data";

const AppearanceSection = () => {
  const { theme, setTheme } = useTheme();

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
            select the application theme
          </span>
        </div>
        <div className="w-32">
          <Dropdown
            options={themeOptions}
            value={theme}
            onChange={(value) => setTheme(value as "light" | "dark" | "system")}
            showIcon={true}
          />
        </div>
      </div>
    </div>
  );
};

export default AppearanceSection;
