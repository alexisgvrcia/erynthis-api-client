import { useCallback, useRef } from "react";

interface UseDragResizeProps {
  onResize: (value: number) => void;
  minWidth?: number;
  maxWidth?: number;
  isDragging: boolean;
  setIsDragging: (isDragging: boolean) => void;
  mode?: "percentage" | "pixel";
}

interface UseDragResizeReturn {
  containerRef: React.RefObject<HTMLDivElement | null>;
  handlePointerDown: (e: React.PointerEvent<HTMLElement>) => void;
}

export const useDragResize = ({
  onResize,
  minWidth = 47,
  maxWidth = 70,
  isDragging,
  setIsDragging,
  mode = "percentage",
}: UseDragResizeProps): UseDragResizeReturn => {
  const containerRef = useRef<HTMLDivElement>(null);

  const handlePointerDown = useCallback(
    (e: React.PointerEvent<HTMLElement>) => {
      e.preventDefault();
      if (isDragging) return;

      const handle = e.currentTarget;
      const previousCursor = document.body.style.cursor;
      const previousUserSelect = document.body.style.userSelect;

      const handlePointerMove = (event: PointerEvent) => {
        let newValue: number;

        if (mode === "pixel") {
          newValue = event.clientX;
        } else {
          if (!containerRef.current) return;
          const rect = containerRef.current.getBoundingClientRect();
          newValue = ((event.clientX - rect.left) / rect.width) * 100;
        }

        onResize(Math.max(minWidth, Math.min(maxWidth, newValue)));
      };

      const stopDragging = () => {
        handle.removeEventListener("pointermove", handlePointerMove);
        handle.removeEventListener("pointerup", stopDragging);
        handle.removeEventListener("pointercancel", stopDragging);
        handle.removeEventListener("lostpointercapture", stopDragging);
        document.body.style.cursor = previousCursor;
        document.body.style.userSelect = previousUserSelect;
        setIsDragging(false);
      };

      handle.setPointerCapture(e.pointerId);
      handle.addEventListener("pointermove", handlePointerMove);
      handle.addEventListener("pointerup", stopDragging);
      handle.addEventListener("pointercancel", stopDragging);
      handle.addEventListener("lostpointercapture", stopDragging);
      document.body.style.cursor = "col-resize";
      document.body.style.userSelect = "none";
      setIsDragging(true);
    },
    [isDragging, maxWidth, minWidth, mode, onResize, setIsDragging],
  );

  return {
    containerRef,
    handlePointerDown,
  };
};
