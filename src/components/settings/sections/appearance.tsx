import { Moon, Sun } from "lucide-react";
import Dropdown from "@/components/ui/drop-down";
import { useTheme } from "@/providers/theme-provider";
import type { DropdownOption } from "@/types/data";

const AppearanceSection = () => {
    const { isDarkMode, setTheme } = useTheme();

    const themeOptions: DropdownOption[] = [
        { value: "light", label: "Light", icon: Sun },
        { value: "dark", label: "Dark", icon: Moon },
    ];

    return (
        <div className="space-y-6">
            <div className="flex items-center justify-between">
                <div className="space-y-0.5">
                    <label className="text-xs font-medium text-foreground">Mode</label>
                    <p className="text-[10px] text-muted">select the application theme</p>
                </div>
                <div className="w-32">
                    <Dropdown
                        options={themeOptions}
                        value={isDarkMode ? "dark" : "light"}
                        onChange={(value) => setTheme(value as "light" | "dark")}
                        showIcon={true}
                    />
                </div>
            </div>
        </div>
    );
};

export default AppearanceSection;
