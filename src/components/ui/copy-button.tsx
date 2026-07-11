import { Check, Copy } from "reicon-react";
import { memo, useCallback, useEffect, useState } from "react";
import { cn, copyToClipboard } from "@/utils";
import Tooltip from "./tooltip";

interface CopyButtonProps {
  content: string;
  title?: string;
  className?: string;
  size?: "sm" | "md" | "lg";
  variant?: "default" | "ghost";
  tooltipSide?: "top" | "right" | "bottom" | "left";
}

const CopyButton = memo(
  ({
    content,
    title = "Copy",
    className = "",
    size = "md",
    variant = "default",
    tooltipSide,
  }: CopyButtonProps) => {
    const [isCopied, setIsCopied] = useState(false);

    const handleCopy = useCallback(async () => {
      try {
        await copyToClipboard(content);
        setIsCopied(true);
      } catch (error) {
        console.error("Failed to copy:", error);
      }
    }, [content]);

    useEffect(() => {
      if (isCopied) {
        const timer = setTimeout(() => {
          setIsCopied(false);
        }, 2000);
        return () => clearTimeout(timer);
      }
    }, [isCopied]);

    const getSizeClasses = () => {
      switch (size) {
        case "sm":
          return "w-3 h-3";
        case "md":
          return "w-3.5 h-3.5";
        case "lg":
          return "w-4 h-4";
        default:
          return "w-3.5 h-3.5";
      }
    };

    const getButtonClasses = () => {
      const baseClasses = "rounded flex items-center justify-center";
      const sizeClasses = size === "sm" ? "p-0.5" : "p-1";

      if (variant === "ghost") {
        return `${baseClasses} ${sizeClasses} hover:bg-secondary text-muted hover:text-foreground`;
      }

      return `${baseClasses} ${sizeClasses} hover:bg-secondary text-muted hover:text-foreground`;
    };

    const buttonTitle = isCopied ? "Copied" : title;

    return (
      <Tooltip content={buttonTitle} side={tooltipSide}>
        <button
          type="button"
          onClick={handleCopy}
          className={cn(getButtonClasses(), className)}
          disabled={isCopied}
          aria-label={buttonTitle}
        >
          <div className="relative">
            <Copy
              className={cn(
                getSizeClasses(),
                "transition-[transform,opacity,filter] duration-200 [transition-timing-function:cubic-bezier(0.2,0,0,1)]",
                isCopied
                  ? "scale-25 opacity-0 blur-[4px]"
                  : "scale-100 opacity-100 blur-0",
              )}
            />
            <Check
              className={cn(
                getSizeClasses(),
                "absolute inset-0 text-green-500 transition-[transform,opacity,filter] duration-200 [transition-timing-function:cubic-bezier(0.2,0,0,1)]",
                isCopied
                  ? "scale-100 opacity-100 blur-0"
                  : "scale-25 opacity-0 blur-[4px]",
              )}
            />
          </div>
        </button>
      </Tooltip>
    );
  },
);

CopyButton.displayName = "CopyButton";

export default CopyButton;
