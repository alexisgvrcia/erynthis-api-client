import { useState } from "react";
import Switch from "@/components/ui/switch";

const GeneralSection = () => {
  const [autoUpdate, setAutoUpdate] = useState(false);

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div className="space-y-0.5">
          <p className="text-xs font-medium text-foreground">Auto Update</p>
          <span className="text-[10px] text-muted">
            Automatically download and install updates
          </span>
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
