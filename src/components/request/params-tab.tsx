import { Link, X } from "lucide-react";
import { useCallback, useEffect } from "react";
import Input from "@/components/ui/input";
import Tooltip from "@/components/ui/tooltip";
import { useHttpStore } from "@/store/http-store";
import type { HttpParam } from "@/types/http";
import { cn } from "@/utils";

interface ParamsTabProps {
  className?: string;
}

const ParamsTab = ({ className }: ParamsTabProps) => {
  const {
    getSelectedRequest,
    addParam,
    removeParam,
    toggleParam,
    updateParam,
  } = useHttpStore();

  const request = getSelectedRequest();

  useEffect(() => {
    const params = request?.request.params || [];
    if (
      params.length === 0 ||
      params[params.length - 1].key.trim() ||
      params[params.length - 1].value.trim()
    ) {
      addParam();
    }
  }, [request, addParam]);

  const updateParamKey = useCallback(
    (id: string, key: string) => {
      if (!request) return;

      const param = request.request.params.find((h) => h.id === id);
      if (param) {
        updateParam(id, key, param.value);
      }
    },
    [updateParam, request],
  );

  const updateParamValue = useCallback(
    (id: string, value: string) => {
      if (!request) return;

      const param = request.request.params.find((h) => h.id === id);
      if (param) {
        updateParam(id, param.key, value);
      }
    },
    [updateParam, request],
  );

  const handleParamKeyChange = useCallback(
    (id: string, key: string) => {
      const params = request?.request.params || [];
      updateParamKey(id, key);
      const param = params.find((p) => p.id === id);
      if (param && !param.enabled && key.trim()) {
        toggleParam(id);
      }
    },
    [request, updateParamKey, toggleParam],
  );

  const handleParamValueChange = useCallback(
    (id: string, value: string) => {
      const params = request?.request.params || [];
      updateParamValue(id, value);
      const param = params.find((p) => p.id === id);
      if (param && !param.enabled && value.trim()) {
        toggleParam(id);
      }
    },
    [request, updateParamValue, toggleParam],
  );

  const isValidParamName = useCallback((name: string): boolean => {
    const paramNameRegex = /^[a-zA-Z0-9_-]+$/;
    return paramNameRegex.test(name);
  }, []);

  const params = request?.request.params || [];

  const renderParamRow = useCallback(
    (param: HttpParam, index: number) => (
      <>
        <tr
          key={param.id}
          className="border-b border-border hover:bg-primary/5 group"
        >
          <td className="py-2 pr-3 w-8 align-middle">
            <Tooltip
              content={`${param.enabled ? "Disable" : "Enable"} parameter`}
              side="right"
            >
              <button
                type="button"
                onClick={() => toggleParam(param.id)}
                className={cn(
                  "w-3.5 h-3.5 rounded-sm border flex items-center justify-center",
                  param.enabled
                    ? "bg-primary border-primary text-primary-foreground"
                    : "border-border hover:border-primary",
                )}
                title={`${param.enabled ? "Disable" : "Enable"} parameter`}
                aria-label={`${param.enabled ? "Disable" : "Enable"} parameter ${param.key || "unnamed"}`}
              >
                {param.enabled && (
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
              value={param.key}
              onChange={(e) => handleParamKeyChange(param.id, e.target.value)}
              placeholder="Parameter name"
              variant="transparent"
              error={param.key ? !isValidParamName(param.key) : false}
              aria-label="Parameter name"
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
              value={param.value}
              onChange={(e) => handleParamValueChange(param.id, e.target.value)}
              placeholder="Parameter value"
              variant="transparent"
              aria-label="Parameter value"
              autoComplete="off"
              className="font-mono text-sm"
            />
          </td>

          <td className="py-2 w-8 align-middle opacity-0 group-hover:opacity-100">
            {index < params.length - 1 && (
              <Tooltip content="Delete">
                <button
                  type="button"
                  onClick={() => removeParam(param.id)}
                  className="p-0.5 rounded text-muted hover:text-primary hover:bg-primary/10"
                  title="Delete parameter"
                  aria-label={`Delete parameter ${param.key || "unnamed"}`}
                >
                  <X className="h-3 w-3" />
                </button>
              </Tooltip>
            )}
          </td>
        </tr>

        {param.key && !isValidParamName(param.key) && (
          <tr>
            <td colSpan={5} className="py-1 pl-10">
              <div className="text-[10px] text-primary flex items-center gap-1.5">
                <div className="w-1 h-1 bg-primary rounded-full" />
                <span>
                  Invalid name. Use alphanumeric, hyphens, underscores.
                </span>
              </div>
            </td>
          </tr>
        )}
      </>
    ),
    [
      handleParamKeyChange,
      handleParamValueChange,
      isValidParamName,
      toggleParam,
      removeParam,
      params.length,
    ],
  );

  if (!request) return null;

  return (
    <div className={cn("flex flex-col h-full", className)}>
      <div className="flex-1 min-h-0 flex flex-col overflow-hidden">
        <div className="flex-1 overflow-y-auto">
          <div className="p-3">
            <table
              className="w-full border-collapse"
              aria-label="Parameters table"
            >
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
              <tbody>{params.map(renderParamRow)}</tbody>
            </table>
          </div>
        </div>

        <div className="px-4 py-3 border-t border-border/40 shrink-0 bg-muted/5">
          <div className="flex items-center gap-2 mb-2">
            <Link className="h-3 w-3 text-muted-foreground" />
            <h4 className="text-[11px] font-semibold text-muted-foreground uppercase tracking-wider">
              Generated URL
            </h4>
          </div>
          <div className="p-2.5 bg-background rounded-md border border-border/40 hover:border-border/60 transition-colors">
            <code className="text-xs text-foreground break-all font-mono leading-relaxed block">
              {request.request.url || (
                <span className="text-muted-foreground italic">
                  Enter a URL to see the query string
                </span>
              )}
            </code>
          </div>
        </div>
      </div>
    </div>
  );
};

export default ParamsTab;
