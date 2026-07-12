import { Globe, Plus, Trash2 } from "reicon-react";
import { useCallback } from "react";
import type { Environment, EnvironmentScope } from "@/types/data";
import { cn } from "@/utils";

interface EnvironmentSidebarProps {
  environments: Environment[];
  activeTab: EnvironmentScope;
  selectedEnvId: string | null;
  onTabChange: (tab: EnvironmentScope) => void;
  onEnvironmentSelect: (envId: string) => void;
  onEnvironmentDelete: (envId: string) => void;
  onNewEnvironment: () => void;
  className?: string;
}

const EnvironmentSidebar = ({
  environments,
  activeTab,
  selectedEnvId,
  onTabChange,
  onEnvironmentSelect,
  onEnvironmentDelete,
  onNewEnvironment,
  className,
}: EnvironmentSidebarProps) => {
  const handleGlobalsClick = useCallback(() => {
    onTabChange("globals");
  }, [onTabChange]);

  const handleEnvironmentClick = useCallback(
    (envId: string) => {
      onTabChange("environments");
      onEnvironmentSelect(envId);
    },
    [onTabChange, onEnvironmentSelect],
  );

  const handleDeleteClick = useCallback(
    (e: React.MouseEvent, envId: string) => {
      e.stopPropagation();
      onEnvironmentDelete(envId);
    },
    [onEnvironmentDelete],
  );

  return (
    <div
      className={cn(
        "w-52 bg-secondary rounded-l-lg flex flex-col border-r border-border shrink-0 h-full",
        className,
      )}
    >
      <div className="px-3 py-2.5 border-b border-border shrink-0">
        <div className="flex items-center justify-between">
          <h2 className="text-xs font-semibold text-foreground">
            Environments
          </h2>
          <button
            type="button"
            onClick={onNewEnvironment}
            className="p-1 rounded hover:bg-secondary text-muted hover:text-foreground"
            aria-label="Create new environment"
          >
            <Plus className="h-3.5 w-3.5" />
          </button>
        </div>
      </div>

      <div className="flex-1 overflow-y-auto min-h-0">
        <button
          type="button"
          className={cn(
            "w-full px-3 py-2 border-b border-border cursor-pointer text-left",
            activeTab === "globals"
              ? "bg-secondary text-foreground shadow-[inset_2px_0_var(--color-primary)]"
              : "text-muted hover:bg-secondary/70 hover:text-foreground",
          )}
          onClick={handleGlobalsClick}
          aria-label="Global variables"
        >
          <div className="flex items-center gap-2">
            <Globe className="h-3.5 w-3.5 shrink-0" />
            <span className="text-xs font-medium">Global Variables</span>
          </div>
        </button>

        {environments.map((env) => (
          <div
            key={env.id}
            className={cn(
              "group relative border-b border-border",
              activeTab === "environments" && selectedEnvId === env.id
                ? "bg-secondary text-foreground shadow-[inset_2px_0_var(--color-primary)]"
                : "text-muted hover:bg-secondary/70 hover:text-foreground",
            )}
          >
            <button
              type="button"
              className="w-full px-3 py-2 cursor-pointer text-left"
              onClick={() => handleEnvironmentClick(env.id)}
              aria-label={`Environment: ${env.name}`}
            >
              <div className="flex-1 min-w-0 pr-6">
                <span
                  className="text-xs font-medium truncate block"
                  title={env.name}
                >
                  {env.name}
                </span>
                <span className="text-xs text-muted mt-0.5 block">
                  {env.variables.filter((variable) => variable.key.trim() || variable.value.trim()).length} variables
                </span>
              </div>
            </button>

            <button
              type="button"
              onClick={(e) => handleDeleteClick(e, env.id)}
              className="absolute right-2 top-1/2 -translate-y-1/2 opacity-0 group-hover:opacity-100 group-focus-within:opacity-100 p-0.5 rounded hover:bg-secondary text-muted hover:text-destructive"
              aria-label={`Delete environment: ${env.name}`}
            >
              <Trash2 className="h-3 w-3" />
            </button>
          </div>
        ))}
      </div>
    </div>
  );
};

export default EnvironmentSidebar;
