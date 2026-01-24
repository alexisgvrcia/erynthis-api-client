import { FileWarning } from "lucide-react";
import CopyButton from "@/components/ui/copy-button";
import EmptyState from "@/components/ui/empty-state";
import type { HttpResponse } from "@/types/http";

interface ResponseHeadersTabProps {
  responseData: HttpResponse | null;
}

const ResponseHeadersTab = ({ responseData }: ResponseHeadersTabProps) => {
  if (!responseData?.headers) {
    return <EmptyState icon={FileWarning} title="No response headers" />;
  }

  return (
    <div className="h-full overflow-auto">
      {Object.entries(responseData?.headers || {}).map(([key, value]) => (
        <div
          key={key}
          className="flex items-center justify-between px-4 py-2 border-b border-border/40 hover:bg-muted/5 group transition-colors"
        >
          <div className="flex items-center gap-2 min-w-0 flex-1">
            <span className="text-xs font-semibold text-foreground/80 shrink-0">
              {key}
            </span>
            <span className="text-muted-foreground/40 text-xs">:</span>
            <span className="text-xs text-foreground/70 truncate font-mono">
              {value}
            </span>
          </div>
          <div className="opacity-0 group-hover:opacity-100 transition-opacity">
            <CopyButton
              content={`${key}: ${value}`}
              title="Copy header"
              size="sm"
              variant="ghost"
              className="h-6 w-6 p-0"
              tooltipSide="left"
            />
          </div>
        </div>
      ))}
    </div>
  );
};

ResponseHeadersTab.displayName = "ResponseHeadersTab";
export default ResponseHeadersTab;
