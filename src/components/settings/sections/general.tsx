import Switch from "@/components/ui/switch";
import { useState } from "react";

const GeneralSection = () => {
    const [autoUpdate, setAutoUpdate] = useState(false);

    return (
        <div className="space-y-6">
            <div className="flex items-center justify-between">
                <div className="space-y-0.5">
                    <label className="text-xs font-medium text-foreground">
                        Auto Update
                    </label>
                    <p className="text-[10px] text-muted">
                        Automatically download and install updates
                    </p>
                </div>
                <Switch
                    checked={autoUpdate}
                    onCheckedChange={setAutoUpdate}
                    aria-label="Toggle auto update"
                />
            </div>
        </div>
    );
};

export default GeneralSection;
