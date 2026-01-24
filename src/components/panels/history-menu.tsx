import { Check, History, Trash2 } from "lucide-react";
import { memo, useCallback, useEffect, useRef, useState } from "react";
import Tooltip from "@/components/ui/tooltip";
import type { DropdownOption } from "@/types/data";
import { cn } from "@/utils";

interface HistoryMenuProps {
  options: DropdownOption[];
  value: string;
  onSelect: (value: string) => void;
  onClearAll: () => void;
  onDelete: (id: string) => void;
  className?: string;
  disabled?: boolean;
}

const HistoryMenu = memo(
  ({
    options,
    value,
    onSelect,
    onClearAll,
    onDelete,
    className = "",
    disabled = false,
  }: HistoryMenuProps) => {
    const [isOpen, setIsOpen] = useState(false);
    const dropdownRef = useRef<HTMLDivElement>(null);

    const handleClickOutside = useCallback((event: MouseEvent) => {
      if (
        dropdownRef.current &&
        !dropdownRef.current.contains(event.target as Node)
      ) {
        setIsOpen(false);
      }
    }, []);

    useEffect(() => {
      document.addEventListener("mousedown", handleClickOutside);
      return () =>
        document.removeEventListener("mousedown", handleClickOutside);
    }, [handleClickOutside]);

    const handleOptionClick = useCallback(
      (optionValue: string) => {
        onSelect(optionValue);
        setIsOpen(false);
      },
      [onSelect],
    );

    const handleClearAllClick = useCallback(() => {
      onClearAll();
      setIsOpen(false);
    }, [onClearAll]);

    const handleDeleteClick = useCallback(
      (e: React.MouseEvent, id: string) => {
        e.stopPropagation();
        onDelete(id);
      },
      [onDelete],
    );

    const toggleDropdown = () => {
      if (!disabled) {
        setIsOpen(!isOpen);
      }
    };

    return (
      <div className={cn("relative", className)} ref={dropdownRef}>
        <button
          type="button"
          onClick={toggleDropdown}
          disabled={disabled}
          className={cn(
            "p-1 rounded hover:bg-primary/10 text-muted hover:text-foreground transition-colors shrink-0 flex items-center justify-center",
            isOpen && "bg-primary/10 text-foreground",
            disabled && "opacity-50 cursor-not-allowed",
          )}
          title="Response history"
        >
          <History className="h-3.5 w-3.5" />
        </button>

        {isOpen && !disabled && (
          <div className="absolute top-full right-0 mt-1 bg-background border border-border rounded-md shadow-lg z-50 w-56 py-1">
            <button
              type="button"
              onClick={handleClearAllClick}
              className="w-full px-2.5 py-1.5 text-left text-xs font-medium text-destructive hover:bg-primary/10 flex items-center gap-2"
            >
              <Trash2 className="h-3.5 w-3.5 shrink-0" />
              <span>Delete all responses</span>
            </button>

            {options.length > 0 && (
              <>
                <div className="border-t border-border my-1" />
                <div className="max-h-60 overflow-y-auto">
                  {options.map((option) => (
                    <div
                      key={option.value}
                      className={cn(
                        "group relative flex items-center w-full hover:bg-primary/10",
                        value === option.value && "bg-primary/5",
                      )}
                    >
                      <button
                        type="button"
                        onClick={() => handleOptionClick(option.value)}
                        className={cn(
                          "flex-1 px-2.5 py-1.5 text-left text-xs font-medium flex items-center gap-2 min-w-0",
                          value === option.value
                            ? "text-foreground"
                            : "text-foreground/80",
                        )}
                      >
                        <div className="flex items-center gap-2 min-w-0 flex-1">
                          {option.label}
                        </div>
                        {value === option.value && (
                          <Check className="h-3.5 w-3.5 text-primary shrink-0" />
                        )}
                        <div className="w-4" />
                      </button>

                      <Tooltip
                        content="Delete response"
                        side="left"
                        sideOffset={20}
                      >
                        <button
                          type="button"
                          onClick={(e) => handleDeleteClick(e, option.value)}
                          className="absolute right-1 top-1/2 -translate-y-1/2 p-1 rounded hover:bg-destructive/15 text-muted-foreground hover:text-destructive transition-all"
                        >
                          <Trash2 className="h-3 w-3" />
                        </button>
                      </Tooltip>
                    </div>
                  ))}
                </div>
              </>
            )}

            {options.length === 0 && (
              <div className="px-2.5 py-2 text-xs text-muted text-center">
                No history
              </div>
            )}
          </div>
        )}
      </div>
    );
  },
);

HistoryMenu.displayName = "HistoryMenu";

export default HistoryMenu;
