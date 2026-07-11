import { Trash2 } from "reicon-react";
import { useCallback, useState } from "react";
import Tooltip from "@/components/ui/tooltip";
import type { ItemsType, RequestItem as RequestItemType } from "@/types/data";
import { cn } from "@/utils";

interface RequestItemProps {
  request: RequestItemType;
  isActive: boolean;
  isDragged: boolean;
  isDragging: boolean;
  onSelect: (requestId: string) => void;
  onDelete: (requestId: string) => void;
  onDragStart: (e: React.MouseEvent, type: ItemsType, id: string) => void;
}

const RequestItem = ({
  request,
  isActive,
  isDragged,
  isDragging,
  onSelect,
  onDelete,
  onDragStart,
}: RequestItemProps) => {
  const [dragPosition, setDragPosition] = useState<"top" | "bottom" | null>(
    null,
  );

  const handleClick = useCallback(() => {
    onSelect(request.id);
  }, [onSelect, request.id]);

  const handleDelete = useCallback(
    (e: React.MouseEvent) => {
      e.stopPropagation();
      onDelete(request.id);
    },
    [onDelete, request.id],
  );

  const handleDragStart = useCallback(
    (e: React.MouseEvent) => {
      onDragStart(e, "request", request.id);
    },
    [onDragStart, request.id],
  );

  const handleMouseMove = useCallback(
    (e: React.MouseEvent) => {
      if (!isDragging || isDragged) {
        if (dragPosition) setDragPosition(null);
        return;
      }

      const rect = e.currentTarget.getBoundingClientRect();
      const midY = rect.top + rect.height / 2;
      const newPos = e.clientY < midY ? "top" : "bottom";

      if (dragPosition !== newPos) {
        setDragPosition(newPos);
      }
    },
    [isDragging, isDragged, dragPosition],
  );

  const handleMouseLeave = useCallback(() => {
    setDragPosition(null);
  }, []);

  const displayText = request.request.url.trim()
    ? request.request.url
    : request.name || "Untitled Request";

  return (
    <div
      className="relative"
      onMouseMove={handleMouseMove}
      onMouseLeave={handleMouseLeave}
      data-request-id={request.id}
      data-drop-position={dragPosition}
    >
      {dragPosition === "top" && (
        <div className="absolute -top-0.5 left-0 right-0 h-0.5 bg-primary z-50 pointer-events-none" />
      )}
      <div
        role="button"
        tabIndex={0}
        onClick={handleClick}
        onKeyDown={(e) => {
          if (e.key === "Enter" || e.key === " ") {
            handleClick();
            e.preventDefault();
          }
        }}
        onMouseDown={handleDragStart}
        className={cn(
          "group relative w-full min-h-8 px-2 py-1.5 rounded-md cursor-pointer text-left focus:outline-none focus:ring-2 focus:ring-ring/30",
          isActive
            ? "bg-background text-foreground"
            : "hover:bg-background text-muted-foreground hover:text-foreground",
          isDragged && "opacity-40",
          "select-none",
        )}
        aria-label={`Select request: ${displayText}`}
      >
        <div className="flex items-center gap-2">
          <span
            className={cn(
              "text-xs px-1.5 py-0.5 rounded-sm font-semibold uppercase tracking-wider",
              "text-muted-foreground bg-muted/10",
            )}
          >
            {request.request.method}
          </span>

          <span className="text-xs truncate flex-1 min-w-0">{displayText}</span>

          <Tooltip content="Delete">
            <button
              type="button"
              onClick={handleDelete}
              onMouseDown={(event) => event.stopPropagation()}
              className={cn(
                "opacity-0 group-hover:opacity-100 group-focus-within:opacity-100 flex h-6 w-6 items-center justify-center rounded-md hover:bg-secondary text-muted hover:text-destructive transition-opacity",
                isDragging && "opacity-0 pointer-events-none",
              )}
              aria-label={`Delete request: ${displayText}`}
            >
              <Trash2 className="h-3 w-3" />
            </button>
          </Tooltip>
        </div>
      </div>
      {dragPosition === "bottom" && (
        <div className="absolute -bottom-0.5 left-0 right-0 h-0.5 bg-primary z-50 pointer-events-none" />
      )}
    </div>
  );
};

export default RequestItem;
