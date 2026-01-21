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
    <div className="p-3 space-y-1.5 h-full overflow-auto">
      {Object.entries(responseData?.headers || {}).map(([key, value]) => (
        <div
          key={key}
          className="flex items-center justify-between px-2.5 py-2 bg-primary/5 rounded-md hover:bg-primary/10 group border border-border transition-colors"
        >
          <div className="flex items-center gap-2 min-w-0 flex-1">
            <span className="text-xs font-medium text-foreground shrink-0">
              {key}
            </span>
            <span className="text-muted text-xs">:</span>
            <span className="text-xs text-muted truncate">
              {value}
            </span>
          </div>
          <div className="opacity-0 group-hover:opacity-100 transition-opacity">
            <CopyButton
              content={`${key}: ${value}`}
              title="Copy header"
              size="sm"
              variant="ghost"
            />
          </div>
        </div>
      ))}
    </div>
  );
};

ResponseHeadersTab.displayName = "ResponseHeadersTab";
export default ResponseHeadersTab;
