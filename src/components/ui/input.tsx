import type React from "react";
import { forwardRef } from "react";
import { cn } from "@/utils";

interface InputProps extends Omit<
  React.InputHTMLAttributes<HTMLInputElement>,
  "size"
> {
  size?: "xs" | "sm" | "md";
  variant?: "default" | "transparent";
  error?: boolean;
}

const Input = forwardRef<HTMLInputElement, InputProps>(
  (
    { size = "sm", variant = "default", error = false, className, ...props },
    ref,
  ) => {
    const sizeClasses = {
      xs: "px-2 py-1 text-xs h-6",
      sm: "px-2 py-1.5 text-xs h-7",
      md: "px-3 py-2 text-sm h-8",
    };

    const variantClasses = {
      default: [
        "bg-background border border-border/60 rounded-md",
        "focus-visible:border-ring/60 focus-visible:ring-2 focus-visible:ring-ring/15",
        "hover:border-border",
      ],
      transparent: [
        "bg-transparent border-none rounded",
        "focus-visible:bg-secondary/70 focus-visible:ring-2 focus-visible:ring-ring/15",
      ],
    };

    return (
      <input
        ref={ref}
        className={cn(
          "w-full text-foreground placeholder:text-muted-foreground outline-none transition-[border-color,box-shadow,background-color] duration-150",
          "disabled:cursor-not-allowed disabled:opacity-50",
          sizeClasses[size],
          variantClasses[variant],
          error && "border-destructive focus-visible:border-destructive focus-visible:ring-destructive/15",
          "aria-invalid:border-destructive",
          className,
        )}
        {...props}
      />
    );
  },
);

Input.displayName = "Input";

export default Input;
