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
        "focus:border-primary/40 focus:ring-1 focus:ring-primary/10",
        "hover:border-border",
      ],
      transparent: [
        "bg-transparent border-none rounded",
        "focus:bg-primary/5 focus:ring-1 focus:ring-primary/10",
      ],
    };

    return (
      <input
        ref={ref}
        className={cn(
          "w-full text-foreground placeholder-muted outline-none",
          "disabled:cursor-not-allowed disabled:opacity-50",
          sizeClasses[size],
          variantClasses[variant],
          error && "border-primary focus:border-primary focus:ring-primary/30",
          className,
        )}
        {...props}
      />
    );
  },
);

Input.displayName = "Input";

export default Input;
