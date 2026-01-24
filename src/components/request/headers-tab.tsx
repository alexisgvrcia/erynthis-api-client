import { X } from "lucide-react";
import { useCallback, useEffect } from "react";
import Input from "@/components/ui/input";
import Tooltip from "@/components/ui/tooltip";
import { useHttpHeaders } from "@/hooks/use-http-headers";
import type { HttpHeader } from "@/types/http";
import { cn } from "@/utils";

interface HeadersTabProps {
  className?: string;
}

const HeadersTab = ({ className }: HeadersTabProps) => {
  const {
    getSelectedRequest,
    addHeader,
    updateHeaderKey,
    updateHeaderValue,
    toggleHeader,
    removeHeader,
  } = useHttpHeaders();
  const request = getSelectedRequest();

  useEffect(() => {
    const headers = request?.request.headers || [];

    if (
      headers.length === 0 ||
      headers[headers.length - 1].key.trim() ||
      headers[headers.length - 1].value.trim()
    ) {
      addHeader();
    }
  }, [request, addHeader]);

  const handleHeaderKeyChange = useCallback(
    (id: string, key: string) => {
      const headers = request?.request.headers || [];
      updateHeaderKey(id, key);
      const header = headers.find((h) => h.id === id);
      if (header && !header.enabled && key.trim()) {
        toggleHeader(id);
      }
    },
    [request, updateHeaderKey, toggleHeader],
  );

  const handleHeaderValueChange = useCallback(
    (id: string, value: string) => {
      const headers = request?.request.headers || [];
      updateHeaderValue(id, value);
      const header = headers.find((h) => h.id === id);
      if (header && !header.enabled && value.trim()) {
        toggleHeader(id);
      }
    },
    [request, updateHeaderValue, toggleHeader],
  );

  const headers = request?.request.headers || [];

  const renderHeaderRow = useCallback(
    (header: HttpHeader, index: number) => (
      <tr
        key={header.id}
        className="border-b border-border hover:bg-primary/5 group"
      >
        <td className="py-2 pr-3 w-8 align-middle">
          <Tooltip
            content={`${header.enabled ? "Disable" : "Enable"} header`}
            side="right"
          >
            <button
              type="button"
              onClick={() => toggleHeader(header.id)}
              className={cn(
                "w-3.5 h-3.5 rounded-sm border flex items-center justify-center",
                header.enabled
                  ? "bg-primary border-primary text-primary-foreground"
                  : "border-border hover:border-primary",
              )}
              title={`${header.enabled ? "Disable" : "Enable"} header`}
              aria-label={`${header.enabled ? "Disable" : "Enable"} header ${header.key || "unnamed"}`}
            >
              {header.enabled && (
                <span className="text-xs font-bold" aria-hidden="true">
                  ✓
                </span>
              )}
            </button>
          </Tooltip>
        </td>

        <td className="py-2 pr-3 align-middle">
          <Input
            type="text"
            size="xs"
            value={header.key}
            onChange={(e) => handleHeaderKeyChange(header.id, e.target.value)}
            placeholder="Header name"
            variant="transparent"
            aria-label="Header name"
            autoComplete="off"
            spellCheck={false}
            className="font-mono text-sm"
          />
        </td>

        <td className="py-2 pr-3 w-6 text-center align-middle">
          <span className="text-muted text-xs">:</span>
        </td>

        <td className="py-2 pr-3 align-middle">
          <Input
            type="text"
            size="xs"
            value={header.value}
            onChange={(e) => handleHeaderValueChange(header.id, e.target.value)}
            placeholder="Header value"
            variant="transparent"
            aria-label="Header value"
            autoComplete="off"
            className="font-mono text-sm"
          />
        </td>

        <td className="py-2 w-8 align-middle opacity-0 group-hover:opacity-100">
          {index < headers.length - 1 && (
            <Tooltip content="Delete">
              <button
                type="button"
                onClick={() => removeHeader(header.id)}
                className="p-0.5 rounded text-muted hover:text-primary hover:bg-primary/10"
                title="Delete header"
                aria-label={`Delete header ${header.key || "unnamed"}`}
              >
                <X className="h-3 w-3" />
              </button>
            </Tooltip>
          )}
        </td>
      </tr>
    ),
    [
      handleHeaderKeyChange,
      handleHeaderValueChange,
      toggleHeader,
      removeHeader,
      headers.length,
    ],
  );

  if (!request) return null;

  return (
    <div className={cn("flex flex-col h-full", className)}>
      <div className="flex-1 min-h-0 overflow-y-auto">
        <div className="p-3">
          <table className="w-full border-collapse" aria-label="Headers table">
            <thead>
              <tr className="text-xs font-semibold text-muted-foreground uppercase tracking-wider border-b border-border/40 sticky top-0 bg-background z-10">
                <th
                  scope="col"
                  className="py-2 w-8 text-center"
                  aria-label="Enabled"
                />
                <th scope="col" className="py-2 text-left font-medium">
                  Name
                </th>
                <th
                  scope="col"
                  className="py-2 w-6 text-center"
                  aria-label="Separator"
                />
                <th scope="col" className="py-2 text-left font-medium">
                  Value
                </th>
                <th
                  scope="col"
                  className="py-2 w-8 text-center"
                  aria-label="Actions"
                />
              </tr>
            </thead>
            <tbody>{request.request.headers.map(renderHeaderRow)}</tbody>
          </table>
        </div>
      </div>
    </div>
  );
};

export default HeadersTab;
