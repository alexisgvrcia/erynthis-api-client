import { Settings } from "reicon-react";
import type { Environment, EnvironmentScope, Variable } from "@/types/data";
import VariablesTable from "./variables-table";

interface EnvironmentContentProps {
  activeTab: EnvironmentScope;
  selectedEnv: Environment | undefined;
  globalVariables: Variable[];
  onGlobalKeyChange: (id: string, key: string) => void;
  onGlobalValueChange: (id: string, value: string) => void;
  onGlobalToggle: (id: string, enabled: boolean) => void;
  onGlobalDelete: (id: string) => void;
  onVariableKeyChange: (id: string, key: string) => void;
  onVariableValueChange: (id: string, value: string) => void;
  onVariableToggle: (id: string, enabled: boolean) => void;
  onVariableDelete: (id: string) => void;
}

const EnvironmentContent = ({
  activeTab,
  selectedEnv,
  globalVariables,
  onGlobalKeyChange,
  onGlobalValueChange,
  onGlobalToggle,
  onGlobalDelete,
  onVariableKeyChange,
  onVariableValueChange,
  onVariableToggle,
  onVariableDelete,
}: EnvironmentContentProps) => {
  const variableCount = (variables: Variable[]) =>
    variables.filter((variable) => variable.key.trim() || variable.value.trim()).length;

  const getTitle = () => {
    if (activeTab === "globals") {
      return "Global Variables";
    }
    if (selectedEnv) {
      return selectedEnv.name;
    }
    return "Select Environment";
  };

  const renderEmptyState = () => (
    <div className="flex flex-col items-center justify-center h-full py-12">
      <Settings className="h-8 w-8 mx-auto mb-3 text-muted opacity-50" />
      <p className="text-xs font-medium text-foreground">
        Select an Environment
      </p>
    </div>
  );

  const renderContent = () => {
    if (activeTab === "globals") {
      return (
        <VariablesTable
          variables={globalVariables}
          onKeyChange={onGlobalKeyChange}
          onValueChange={onGlobalValueChange}
          onToggleEnabled={onGlobalToggle}
          onDelete={onGlobalDelete}
        />
      );
    }

    if (selectedEnv) {
      return (
        <VariablesTable
          variables={selectedEnv.variables || []}
          onKeyChange={onVariableKeyChange}
          onValueChange={onVariableValueChange}
          onToggleEnabled={onVariableToggle}
          onDelete={onVariableDelete}
        />
      );
    }

    return renderEmptyState();
  };

  return (
    <div className="flex-1 bg-background rounded-xl border border-border flex flex-col min-w-0 shadow-[0_1px_2px_rgb(0_0_0_/_0.08)]">
      <div className="px-4 py-3 border-b border-border shrink-0">
        <div className="flex items-center justify-between">
          <div className="flex-1">
            <h1 className="text-sm font-semibold text-foreground">
              {getTitle()}
            </h1>
            <div className="flex items-center gap-2 mt-1">
              <span className="text-xs text-muted">
                {activeTab === "environments" && selectedEnv
                  ? variableCount(selectedEnv.variables ?? [])
                  : activeTab === "globals"
                    ? variableCount(globalVariables)
                    : 0}{" "}
                variables
              </span>
              <span className="text-xs text-muted opacity-50">•</span>
              <span className="text-xs text-muted">
                {activeTab === "environments" && selectedEnv
                  ? selectedEnv.variables?.filter((v) => v.enabled).length || 0
                  : activeTab === "globals"
                    ? globalVariables.filter((v) => v.enabled).length
                    : 0}{" "}
                enabled
              </span>
            </div>
          </div>
        </div>
      </div>

      <div className="flex-1 overflow-y-auto p-4 min-h-0">
        {renderContent()}
      </div>
    </div>
  );
};

export default EnvironmentContent;
