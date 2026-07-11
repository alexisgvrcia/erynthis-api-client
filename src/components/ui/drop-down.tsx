import { Check, ChevronDown } from "reicon-react";
import { memo, useCallback, useMemo, useRef, useState } from "react";
import type { DropdownOption } from "@/types/data";
import { cn } from "@/utils";
import { useOutsideClick } from "@/hooks/use-outside-click";

interface DropdownProps {
  options: DropdownOption[];
  value: string;
  onChange: (value: string) => void;
  placeholder?: string;
  className?: string;
  buttonClassName?: string;
  optionsClassName?: string;
  disabled?: boolean;
  showCheck?: boolean;
  showIcon?: boolean;
  customDisplay?: React.ReactNode;
  id?: string;
}

const Dropdown = memo(
  ({
    options,
    value,
    onChange,
    placeholder = "Select option",
    className = "",
    buttonClassName = "",
    optionsClassName = "",
    disabled = false,
    showCheck = true,
    showIcon = true,
    customDisplay,
    id,
  }: DropdownProps) => {
    const [isOpen, setIsOpen] = useState(false);
    const dropdownRef = useRef<HTMLDivElement>(null);

    useOutsideClick(dropdownRef, () => setIsOpen(false), isOpen);

    const selectedOption = useMemo(
      () => options.find((option) => option.value === value),
      [options, value],
    );

    const displayText =
      customDisplay !== undefined
        ? customDisplay
        : selectedOption?.label || placeholder;

    const handleOptionClick = useCallback(
      (optionValue: string) => {
        onChange(optionValue);
        setIsOpen(false);
      },
      [onChange],
    );

    const toggleDropdown = () => {
      if (!disabled) {
        setIsOpen(!isOpen);
      }
    };

    return (
      <div className={cn("relative", className)} ref={dropdownRef}>
        <button
          id={id}
          type="button"
          onClick={toggleDropdown}
          disabled={disabled}
          aria-expanded={isOpen}
          aria-haspopup="listbox"
          className={cn(
            "px-2.5 py-1.5 h-8 rounded-md border border-border bg-background text-foreground text-xs font-medium cursor-pointer focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring/20 hover:border-border flex items-center w-full transition-[border-color,box-shadow] duration-150",
            customDisplay && typeof customDisplay !== "string"
              ? "justify-center"
              : "justify-between",
            disabled && "opacity-50 cursor-not-allowed",
            selectedOption?.color,
            buttonClassName,
          )}
        >
          <div className="flex items-center gap-1.5 min-w-0 flex-1">
            {showIcon && selectedOption?.icon && (
              <selectedOption.icon className="h-3.5 w-3.5 shrink-0" />
            )}
            {typeof displayText === "string" ? (
              <span className="truncate">{displayText}</span>
            ) : (
              displayText
            )}
          </div>
          {!(customDisplay && typeof customDisplay !== "string") && (
            <ChevronDown
              className={cn(
                "h-3.5 w-3.5 text-muted shrink-0 ml-1.5 transition-transform duration-200 [transition-timing-function:cubic-bezier(0.23,1,0.32,1)]",
                isOpen && "rotate-180",
              )}
            />
          )}
        </button>

        {isOpen && !disabled && (
          <div
            className={cn(
              "absolute top-full mt-1 bg-background border border-border rounded-lg shadow-lg z-50 max-h-60 overflow-y-auto w-full p-1",
              optionsClassName,
            )}
              role="listbox"
            >
            {options.map((option) => (
              <button
                type="button"
                key={option.value}
                onClick={() => handleOptionClick(option.value)}
                className={cn(
                  "w-full px-2.5 py-1.5 rounded-md text-left text-xs font-medium hover:bg-secondary flex items-center justify-between",
                  value === option.value
                    ? "bg-secondary text-foreground"
                    : "text-foreground",
                )}
                role="option"
                aria-selected={value === option.value}
              >
                <div className="flex items-center gap-1.5 min-w-0 flex-1">
                  {showIcon && option.icon && (
                    <option.icon className="h-3.5 w-3.5 shrink-0 text-muted" />
                  )}
                  <span className="truncate">{option.label}</span>
                </div>
                {showCheck && value === option.value && (
                  <Check className="h-3.5 w-3.5 text-primary shrink-0 ml-1.5" />
                )}
              </button>
            ))}
          </div>
        )}
      </div>
    );
  },
);

Dropdown.displayName = "Dropdown";

export default Dropdown;
