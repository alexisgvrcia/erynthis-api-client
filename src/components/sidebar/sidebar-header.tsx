import { Folder, Globe as GlobeIcon, Plus } from "reicon-react";
import { useCallback } from "react";
import EnvironmentMenu from "@/components/menus/environment-menu";
import type { ContextMenuItem } from "@/components/ui/context-menu";
import ContextMenu from "@/components/ui/context-menu";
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
    },
    ...environments.map((env) => ({
      value: env.id,
      label: env.name,
    })),
  ];

  const contextMenuItems: ContextMenuItem[] = [
    {
      id: "request",
      label: "HTTP Request",
      icon: GlobeIcon,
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
      <div className="px-2 py-2 border-b border-border/60 shrink-0">
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-1 flex-1 min-w-0 mr-2">
            <EnvironmentMenu
              options={environmentOptions}
              value={activeEnvironmentId || "none"}
              onChange={handleSetActiveEnvironment}
              onManage={onOpenEnvironmentModal}
              className="flex-1 min-w-0 max-w-35"
              buttonClassName="h-7 px-2 py-1 text-xs w-full min-w-0 truncate"
              optionsClassName="left-0 w-48"
            />
          </div>

          <div className="flex items-center gap-1 shrink-0">
            <Tooltip content="Add" side="top">
              <button
                type="button"
                onClick={handleContextMenu}
                className="flex h-7 w-7 items-center justify-center rounded-md text-primary hover:bg-background"
                aria-label="Add request or folder"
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
