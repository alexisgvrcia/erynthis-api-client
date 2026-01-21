import { GripVertical, Trash2 } from "lucide-react";
import { useCallback, useState } from "react";
import Tooltip from "@/components/ui/tooltip";
import type { ItemsType, RequestItem as RequestItemType } from "@/types/data";
import { cn, getMethodColor } from "@/utils";

interface RequestItemProps {
  request: RequestItemType;
  isActive: boolean;
  isDragged: boolean;
  onSelect: (requestId: string) => void;
  onDelete: (requestId: string) => void;
  onDragStart: (e: React.MouseEvent, type: ItemsType, id: string) => void;
}

const RequestItem = ({
  request,
  isActive,
  isDragged,
  onSelect,
  onDelete,
  onDragStart,
}: RequestItemProps) => {
  const [isHovered, setIsHovered] = useState(false);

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

  const handleMouseEnter = useCallback(() => {
    setIsHovered(true);
  }, []);

  const handleMouseLeave = useCallback(() => {
    setIsHovered(false);
  }, []);

  const displayText = request.request.url.trim()
    ? request.request.url
    : request.name || "Untitled Request";

  return (
    <button
      type="button"
      onClick={handleClick}
      onMouseEnter={handleMouseEnter}
      onMouseLeave={handleMouseLeave}
      className={cn(
        "group relative w-full px-2 py-1.5 rounded-md cursor-pointer text-left transition-colors",
        isActive
          ? "bg-primary/10 text-foreground"
          : "hover:bg-primary/5 text-muted hover:text-foreground",
        isDragged && "opacity-50 rotate-1",
        "select-none",
      )}
      aria-label={`Select request: ${displayText}`}
    >
      <div className="flex items-center gap-1.5">
        <button
          type="button"
          className="flex items-center justify-center h-5 w-5 opacity-0 group-hover:opacity-100 cursor-grab active:cursor-grabbing rounded hover:bg-primary/10 transition-colors"
          onMouseDown={handleDragStart}
          onClick={(e) => e.stopPropagation()}
          aria-label={`Drag to reorder request: ${displayText}`}
        >
          <GripVertical className="h-3 w-3 text-muted" />
        </button>

        <span
          className={cn(
            "text-[10px] px-1.5 py-0.5 rounded font-semibold",
            getMethodColor(request.request.method),
          )}
        >
          {request.request.method}
        </span>

        <span className="text-xs truncate flex-1 min-w-0" title={displayText}>
          {displayText}
        </span>

        {isHovered && (
          <Tooltip content="Delete">
            <button
              type="button"
              onClick={handleDelete}
              className="p-0.5 rounded hover:bg-primary/10 text-muted hover:text-destructive transition-colors opacity-0 group-hover:opacity-100"
              title="Delete request"
              aria-label={`Delete request: ${displayText}`}
            >
              <Trash2 className="h-3 w-3" />
            </button>
          </Tooltip>
        )}
      </div>
    </button>
  );
};

export default RequestItem;
