import { Folder, Plus, Settings } from "lucide-react";
import { useCallback, useMemo } from "react";
import type { ContextMenuItem } from "@/components/ui/context-menu";
import ContextMenu from "@/components/ui/context-menu";
import Dropdown from "@/components/ui/drop-down";
import ToggleMode from "@/components/ui/toggle-mode";
import Tooltip from "@/components/ui/tooltip";
import { useContextMenu } from "@/hooks/use-context-menu";
import { useEnvironmentStore } from "@/store/environment-store";
import type { DropdownOption } from "@/types/data";

interface SidebarHeaderProps {
  onOpenEnvironmentModal: () => void;
  onCreateRequest: () => void;
  onOpenFolderModal: () => void;
}

const SidebarHeader = ({
  onOpenEnvironmentModal,
  onCreateRequest,
  onOpenFolderModal,
}: SidebarHeaderProps) => {
  const { environments, activeEnvironmentId, setActiveEnvironment } =
    useEnvironmentStore();

  const { contextMenu, handleContextMenu, closeContextMenu } = useContextMenu();

  const activeEnvironment = useMemo(() => {
    return environments.find((env) => env.id === activeEnvironmentId) || null;
  }, [environments, activeEnvironmentId]);

  const handleSetActiveEnvironment = useCallback(
    (envId: string) => {
      if (envId === "none") {
        setActiveEnvironment(null);
      } else {
        setActiveEnvironment(envId);
      }
    },
    [setActiveEnvironment],
  );

  const environmentOptions: DropdownOption[] = [
    {
      value: "none",
      label: "No environment",
      icon: Settings,
    },
    ...environments.map((env) => ({
      value: env.id,
      label: env.name,
      icon: Settings,
    })),
  ];

  const contextMenuItems: ContextMenuItem[] = [
    {
      id: "request",
      label: "HTTP Request",
      icon: Settings,
      onClick: onCreateRequest,
    },
    {
      id: "folder",
      label: "Folder",
      icon: Folder,
      onClick: onOpenFolderModal,
      separator: true,
    },
  ];

  return (
    <>
      <div className="px-2 py-2 border-b border-border shrink-0">
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-1 flex-1 min-w-0">
            <Tooltip content="Settings" side="right">
              <button
                type="button"
                onClick={onOpenEnvironmentModal}
                className="p-1 rounded hover:bg-primary/10 text-muted hover:text-foreground transition-colors shrink-0"
                title="Manage environments"
              >
                <Settings className="h-3.5 w-3.5" />
              </button>
            </Tooltip>

            <Dropdown
              options={environmentOptions}
              value={activeEnvironmentId || "none"}
              onChange={handleSetActiveEnvironment}
              customDisplay={
                activeEnvironment ? activeEnvironment.name : "No environment"
              }
              className="flex-1 min-w-0 max-w-[130px]"
              buttonClassName="h-7 px-2 py-1 text-xs w-full min-w-0 truncate"
              optionsClassName="left-0 w-48"
              showIcon={false}
            />
          </div>

          <div className="flex items-center gap-1 shrink-0">
            <ToggleMode />

            <Tooltip content="Add" side="bottom">
              <button
                type="button"
                onClick={handleContextMenu}
                className="p-1 rounded bg-primary text-primary-foreground hover:bg-primary/90 transition-colors"
                title="Add new item"
              >
                <Plus className="h-3.5 w-3.5" />
              </button>
            </Tooltip>
          </div>
        </div>
      </div>

      <ContextMenu
        isOpen={contextMenu.isOpen}
        position={contextMenu.position}
        items={contextMenuItems}
        onClose={closeContextMenu}
        minWidth={150}
      />
    </>
  );
};

export default SidebarHeader;
