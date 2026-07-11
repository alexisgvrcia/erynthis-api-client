import { X } from "reicon-react";
import { memo, useCallback, useEffect, useId, useRef } from "react";
import { createPortal } from "react-dom";
import { cn } from "@/utils";
import Tooltip from "./tooltip";

interface ModalProps {
  isOpen: boolean;
  onClose: () => void;
  title: string;
  children: React.ReactNode;
  footer?: React.ReactNode;
  size?: "sm" | "md" | "lg" | "xl";
  closeOnBackdrop?: boolean;
  closeOnEscape?: boolean;
  showCloseButton?: boolean;
  className?: string;
  contentClassName?: string;
}

const Modal = memo(
  ({
    isOpen,
    onClose,
    title,
    children,
    footer,
    size = "md",
    closeOnBackdrop = true,
    closeOnEscape = true,
    showCloseButton = true,
    className = "",
    contentClassName = "",
  }: ModalProps) => {
    const modalRef = useRef<HTMLDivElement>(null);
    const backdropRef = useRef<HTMLDivElement>(null);
    const titleId = useId();

    const handleKeyDown = useCallback(
      (e: KeyboardEvent) => {
        if (e.key === "Escape" && closeOnEscape) {
          e.preventDefault();
          onClose();
        }
      },
      [closeOnEscape, onClose],
    );

    useEffect(() => {
      if (isOpen) {
        const previouslyFocused = document.activeElement as HTMLElement | null;
        const previousOverflow = document.body.style.overflow;
        const handleDocumentClick = (e: MouseEvent) => {
          if (
            backdropRef.current &&
            e.target === backdropRef.current &&
            closeOnBackdrop
          ) {
            onClose();
          }
        };

        document.addEventListener("keydown", handleKeyDown);
        document.addEventListener("mousedown", handleDocumentClick);
        document.body.style.overflow = "hidden";
        modalRef.current?.focus();

        return () => {
          document.removeEventListener("keydown", handleKeyDown);
          document.removeEventListener("mousedown", handleDocumentClick);
          document.body.style.overflow = previousOverflow;
          previouslyFocused?.focus();
        };
      }
    }, [isOpen, handleKeyDown, closeOnBackdrop, onClose]);

    const getSizeClasses = () => {
      switch (size) {
        case "sm":
          return "w-80 max-w-sm";
        case "md":
          return "w-96 max-w-md";
        case "lg":
          return "w-128 max-w-lg";
        case "xl":
          return "w-160 max-w-xl";
        default:
          return "w-96 max-w-md";
      }
    };

    if (!isOpen) return null;

    return createPortal(
      <div
        ref={backdropRef}
        className="fixed inset-0 bg-black/35 flex items-center justify-center z-100 p-4"
      >
        <section
          ref={modalRef}
          role="dialog"
          aria-modal="true"
          aria-labelledby={titleId}
          tabIndex={-1}
          className={cn(
            "bg-background rounded-xl border border-border shadow-xl mx-4 outline-none",
            getSizeClasses(),
            className,
          )}
        >
          <div className="flex items-center justify-between px-4 py-3 border-b border-border shrink-0">
            <h3 id={titleId} className="text-sm font-semibold text-foreground text-balance">{title}</h3>
            {showCloseButton && (
              <Tooltip content="Close" side="bottom">
                <button
                  type="button"
                  onClick={onClose}
                  className="flex h-7 w-7 items-center justify-center rounded-md hover:bg-secondary text-muted hover:text-foreground"
                  aria-label="Close modal"
                >
                  <X className="h-4 w-4" />
                </button>
              </Tooltip>
            )}
          </div>

          <div className={cn("p-4", contentClassName)}>{children}</div>

          {footer && (
            <div className="flex justify-end items-center gap-2 px-4 py-3 border-t border-border bg-secondary rounded-b-xl">
              {footer}
            </div>
          )}
        </section>
      </div>,
      document.body,
    );
  },
);

Modal.displayName = "Modal";

export default Modal;
