import { Check, ChevronDown, Settings } from "lucide-react";
import { memo, useCallback, useEffect, useMemo, useRef, useState } from "react";
import type { DropdownOption } from "@/types/data";
import { cn } from "@/utils";

interface EnvironmentMenuProps {
  options: DropdownOption[];
  value: string;
  onChange: (value: string) => void;
  onManage: () => void;
  placeholder?: string;
  className?: string;
  buttonClassName?: string;
  optionsClassName?: string;
  disabled?: boolean;
}

const EnvironmentMenu = memo(
  ({
    options,
    value,
    onChange,
    onManage,
    placeholder = "Select environment",
    className = "",
    buttonClassName = "",
    optionsClassName = "",
    disabled = false,
  }: EnvironmentMenuProps) => {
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

    const selectedOption = useMemo(
      () => options.find((option) => option.value === value),
      [options, value],
    );

    const displayText = selectedOption?.label || placeholder;

    const handleOptionClick = useCallback(
      (optionValue: string) => {
        onChange(optionValue);
        setIsOpen(false);
      },
      [onChange],
    );

    const handleManageClick = useCallback(() => {
      onManage();
      setIsOpen(false);
    }, [onManage]);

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
            "px-2.5 py-1.5 h-8 rounded-md border border-border/60 bg-background text-foreground text-xs font-medium cursor-pointer focus:outline-none focus:ring-1 focus:ring-primary/10 hover:border-border flex items-center w-full justify-between",
            disabled && "opacity-50 cursor-not-allowed",
            buttonClassName,
          )}
        >
          <div className="flex items-center gap-1.5 min-w-0 flex-1">
            <span className="truncate">{displayText}</span>
          </div>
          <ChevronDown
            className={cn(
              "h-3.5 w-3.5 text-muted shrink-0 ml-1.5",
              isOpen && "rotate-180",
            )}
          />
        </button>

        {isOpen && !disabled && (
          <div
            className={cn(
              "absolute top-full mt-1 bg-background border border-border rounded-md shadow-lg z-50 w-full py-1",
              optionsClassName,
            )}
          >
            <div className="max-h-60 overflow-y-auto">
              {options.map((option) => (
                <button
                  type="button"
                  key={option.value}
                  onClick={() => handleOptionClick(option.value)}
                  className={cn(
                    "w-full px-2.5 py-1.5 text-left text-xs font-medium hover:bg-primary/10 flex items-center justify-between",
                    value === option.value
                      ? "bg-primary/10 text-foreground"
                      : "text-foreground",
                  )}
                >
                  <div className="flex items-center gap-1.5 min-w-0 flex-1">
                    <span className="truncate">{option.label}</span>
                  </div>
                  {value === option.value && (
                    <Check className="h-3.5 w-3.5 text-primary shrink-0 ml-1.5" />
                  )}
                </button>
              ))}
            </div>

            <div className="border-t border-border my-1" />

            <button
              type="button"
              onClick={handleManageClick}
              className="w-full px-2.5 py-1.5 text-left text-xs font-medium text-foreground hover:bg-primary/10 flex items-center gap-1.5"
            >
              <Settings className="h-3.5 w-3.5 text-muted shrink-0" />
              <span>Manage Environments</span>
            </button>
          </div>
        )}
      </div>
    );
  },
);

EnvironmentMenu.displayName = "EnvironmentMenu";

export default EnvironmentMenu;
