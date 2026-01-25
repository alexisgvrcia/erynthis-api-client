import { useCallback, useEffect, useRef, useState } from "react";
import EnvironmentModal from "@/components/environments/environment-modal";
import type { ContextMenuItem } from "@/components/ui/context-menu";
import ContextMenu from "@/components/ui/context-menu";
import Input from "@/components/ui/input";
import Modal from "@/components/ui/modal";
import { useContextMenu } from "@/hooks/use-context-menu";
import { useHttpStore } from "@/store/http-store";
import type { ItemsType } from "@/types/data";
import { cn } from "@/utils";
import FolderItem from "./folder-item";
import RequestItem from "./request-item";
import SidebarHeader from "./sidebar-header";
import UpdateStatusFooter from "./update-status-footer";

interface SidebarProps {
  visible?: boolean;
  className?: string;
}

const Sidebar = ({ className }: SidebarProps) => {
  const {
    requests,
    folders,
    activeRequestId,
    createRequest,
    deleteRequest,
    setActiveRequest,
    createFolder,
    deleteFolder,
    toggleFolder,
    updateNameToFolder,
    moveRequestBetween,
    moveRequestInFolder,
    reorderUnorganizedRequests,
  } = useHttpStore();

  const [draggedItem, setDraggedItem] = useState<{
    type: ItemsType;
    id: string;
    sourceFolder?: string | null;
  } | null>(null);
  const [dragOverItem, setDragOverItem] = useState<string | null>(null);

  const [isDragging, setIsDragging] = useState(false);

  const [showFolderModal, setShowFolderModal] = useState(false);
  const [folderName, setFolderName] = useState("");
  const [folderNameError, setFolderNameError] = useState("");
  const [showEnvironmentModal, setShowEnvironmentModal] = useState(false);

  const modalInputRef = useRef<HTMLInputElement>(null);
  const { contextMenu, handleContextMenu, closeContextMenu } = useContextMenu();

  const unorganizedRequests = requests.filter(
    (req) => !folders.some((folder) => folder.requests.includes(req.id)),
  );

  useEffect(() => {
    if (showFolderModal && modalInputRef.current) {
      modalInputRef.current.focus();
    }
  }, [showFolderModal]);

  const handleCreateRequest = useCallback(() => {
    createRequest();
  }, [createRequest]);

  const handleOpenFolderModal = useCallback(() => {
    setShowFolderModal(true);
    setFolderName("");
    setFolderNameError("");
  }, []);

  const handleCreateFolder = useCallback(() => {
    const trimmedName = folderName.trim();

    if (!trimmedName) {
      setFolderNameError("Folder name is required");
      return;
    }

    if (
      folders.some(
        (folder) => folder.name.toLowerCase() === trimmedName.toLowerCase(),
      )
    ) {
      setFolderNameError("A folder with this name already exists");
      return;
    }

    createFolder(trimmedName);
    setShowFolderModal(false);
    setFolderName("");
    setFolderNameError("");
  }, [folderName, folders, createFolder]);

  const handleCloseFolderModal = useCallback(() => {
    setShowFolderModal(false);
    setFolderName("");
    setFolderNameError("");
  }, []);

  const handleDeleteRequest = useCallback(
    (requestId: string) => {
      deleteRequest(requestId);
    },
    [deleteRequest],
  );

  const handleDeleteFolder = useCallback(
    (folderId: string) => {
      deleteFolder(folderId);
    },
    [deleteFolder],
  );

  const handleEditFolder = useCallback(
    (folderId: string, newName: string) => {
      updateNameToFolder(folderId, newName);
    },
    [updateNameToFolder],
  );

  const handleKeyPress = useCallback(
    (e: React.KeyboardEvent) => {
      if (e.key === "Enter") {
        handleCreateFolder();
      } else if (e.key === "Escape") {
        handleCloseFolderModal();
      }
    },
    [handleCreateFolder, handleCloseFolderModal],
  );

  const handleDragStart = useCallback(
    (e: React.MouseEvent, type: ItemsType, id: string) => {
      e.stopPropagation();

      const startX = e.clientX;
      const startY = e.clientY;
      let hasStartedDrag = false;
      let lastValidTarget: HTMLElement | null = null;

      const sourceFolder =
        folders.find((folder) => folder.requests.includes(id))?.id || null;

      const handleMouseMove = (e: MouseEvent) => {
        if (!hasStartedDrag) {
          const dx = Math.abs(e.clientX - startX);
          const dy = Math.abs(e.clientY - startY);

          if (dx > 5 || dy > 5) {
            hasStartedDrag = true;
            setDraggedItem({ type, id, sourceFolder });
            setIsDragging(true);
          }
        } else {
          const elementBelow = document.elementFromPoint(e.clientX, e.clientY);
          const target = elementBelow?.closest(
            "[data-drop-position]",
          ) as HTMLElement;
          if (target) {
            lastValidTarget = target;
          }
        }
      };

      const handleMouseUp = (e: MouseEvent) => {
        document.removeEventListener("mousemove", handleMouseMove);
        document.removeEventListener("mouseup", handleMouseUp);

        if (hasStartedDrag) {
          setIsDragging(false);
          setDraggedItem(null);
          setDragOverItem(null);

          const elementBelow = document.elementFromPoint(e.clientX, e.clientY);
          if (elementBelow) {
            const dropZone = elementBelow.closest("[data-drop-zone]");
            let requestTarget = elementBelow.closest(
              "[data-drop-position]",
            ) as HTMLElement;

            if (!requestTarget && lastValidTarget) {
              requestTarget = lastValidTarget;
            }

            if (dropZone) {
              const folderId = dropZone.getAttribute("data-folder-id");
              if (folderId && folderId !== sourceFolder) {
                moveRequestBetween(id, sourceFolder, folderId, 0);
              }
            } else if (requestTarget) {
              const targetId = requestTarget.getAttribute("data-request-id");
              const position = requestTarget.getAttribute("data-drop-position");

              if (targetId && position && targetId !== id) {
                const targetFolder =
                  folders.find((f) => f.requests.includes(targetId))?.id ||
                  null;

                const targetList = targetFolder
                  ? folders.find((f) => f.id === targetFolder)?.requests || []
                  : unorganizedRequests.map((r) => r.id);

                let targetIndex = targetList.indexOf(targetId);

                if (position === "bottom") {
                  targetIndex += 1;
                }

                if (sourceFolder === targetFolder) {
                  const sourceList = targetFolder
                    ? folders.find((f) => f.id === targetFolder)?.requests
                    : unorganizedRequests.map((r) => r.id);
                  const sourceIndex = sourceList?.indexOf(id);

                  if (
                    sourceIndex !== undefined &&
                    sourceIndex !== -1 &&
                    sourceIndex < targetIndex
                  ) {
                    targetIndex -= 1;
                  }
                }

                if (!sourceFolder && !targetFolder) {
                  reorderUnorganizedRequests(id, targetIndex);
                } else if (
                  sourceFolder &&
                  targetFolder &&
                  sourceFolder === targetFolder
                ) {
                  moveRequestInFolder(id, sourceFolder, targetIndex);
                } else {
                  moveRequestBetween(
                    id,
                    sourceFolder,
                    targetFolder,
                    targetIndex,
                  );
                }
              }
            } else {
              if (sourceFolder) {
                moveRequestBetween(
                  id,
                  sourceFolder,
                  null,
                  unorganizedRequests.length,
                );
              }
            }
          }
        }
      };

      document.addEventListener("mousemove", handleMouseMove);
      document.addEventListener("mouseup", handleMouseUp);
    },
    [
      folders,
      moveRequestBetween,
      moveRequestInFolder,
      reorderUnorganizedRequests,
      unorganizedRequests,
    ],
  );

  const handleDragOver = useCallback(
    (targetId: string) => {
      if (
        draggedItem &&
        draggedItem.type === "request" &&
        draggedItem.id !== targetId &&
        isDragging
      ) {
        setDragOverItem(targetId);
      }
    },
    [draggedItem, isDragging],
  );

  const handleDragLeave = useCallback(() => {
    setDragOverItem(null);
  }, []);

  const contextMenuItems: ContextMenuItem[] = [
    {
      id: "request",
      label: "HTTP Request",
      onClick: handleCreateRequest,
    },
    {
      id: "folder",
      label: "Folder",
      onClick: handleOpenFolderModal,
      separator: true,
    },
  ];

  return (
    <>
      <nav
        className={cn(
          "h-full bg-background border-r border-border shadow-sm flex flex-col",
          className,
        )}
        onContextMenu={handleContextMenu}
        aria-label="Sidebar navigation"
      >
        <SidebarHeader
          onOpenEnvironmentModal={() => setShowEnvironmentModal(true)}
          onCreateRequest={handleCreateRequest}
          onOpenFolderModal={handleOpenFolderModal}
        />

        <section
          className="flex-1 overflow-y-auto p-2 min-h-0 relative"
          aria-label="Requests and folders list"
        >
          {requests.length > 0 || folders.length > 0 ? (
            <div className="space-y-2">
              {folders.map((folder) => (
                <FolderItem
                  key={folder.id}
                  folder={folder}
                  requests={requests}
                  activeRequestId={activeRequestId}
                  draggedItem={draggedItem}
                  dragOverItem={dragOverItem}
                  isDragging={isDragging}
                  onToggle={toggleFolder}
                  onEdit={handleEditFolder}
                  onDelete={handleDeleteFolder}
                  onSelectRequest={setActiveRequest}
                  onDeleteRequest={handleDeleteRequest}
                  onDragStart={handleDragStart}
                  onDragOver={handleDragOver}
                  onDragLeave={handleDragLeave}
                />
              ))}

              {unorganizedRequests.length > 0 && (
                <div className="space-y-1">
                  {unorganizedRequests.map((request) => (
                    <RequestItem
                      key={request.id}
                      request={request}
                      isActive={activeRequestId === request.id}
                      isDragged={draggedItem?.id === request.id}
                      isDragging={isDragging}
                      onSelect={setActiveRequest}
                      onDelete={handleDeleteRequest}
                      onDragStart={handleDragStart}
                    />
                  ))}
                </div>
              )}
            </div>
          ) : (
            <div className="flex flex-col items-center justify-center h-full text-muted-foreground p-8">
              <div className="text-center">
                <p className="text-lg mb-2">No requests yet</p>
                <p className="text-sm mb-4">
                  Create your first HTTP request or folder
                </p>
                <button
                  type="button"
                  onClick={handleCreateRequest}
                  className="px-4 py-2 btn-primary rounded-md text-sm hover:opacity-90"
                >
                  Create Request
                </button>
              </div>
            </div>
          )}
        </section>

        <UpdateStatusFooter />
      </nav>

      <ContextMenu
        isOpen={contextMenu.isOpen}
        position={contextMenu.position}
        items={contextMenuItems}
        onClose={closeContextMenu}
        minWidth={150}
      />

      <Modal
        isOpen={showFolderModal}
        onClose={handleCloseFolderModal}
        title="New Folder"
        footer={
          <>
            <button
              type="button"
              onClick={handleCloseFolderModal}
              className="px-4 py-2 text-sm font-medium text-muted-foreground btn-secondary rounded-md"
            >
              Cancel
            </button>
            <button
              type="button"
              onClick={handleCreateFolder}
              disabled={!folderName.trim()}
              className="px-4 py-2 text-sm font-medium btn-primary disabled:opacity-50 disabled:cursor-not-allowed rounded-md transition-colors"
            >
              Create Folder
            </button>
          </>
        }
      >
        <div className="mb-4">
          <label
            htmlFor="folder-name"
            className="block text-sm font-medium text-foreground mb-2"
          >
            Folder name
          </label>
          <Input
            id="folder-name"
            ref={modalInputRef}
            type="text"
            value={folderName}
            onChange={(e) => {
              setFolderName(e.target.value);
              if (folderNameError) setFolderNameError("");
            }}
            onKeyDown={handleKeyPress}
            placeholder="Enter folder name"
            size="md"
            variant="default"
            error={!!folderNameError}
          />
          {folderNameError && (
            <p className="mt-1 text-sm text-red-600">{folderNameError}</p>
          )}
        </div>
      </Modal>

      <EnvironmentModal
        isOpen={showEnvironmentModal}
        onClose={() => setShowEnvironmentModal(false)}
      />
    </>
  );
};

export default Sidebar;
