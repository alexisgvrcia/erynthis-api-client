import { useCallback, useEffect, useRef } from "react";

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
  handleMouseDown: (e: React.MouseEvent) => void;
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

  const handleMouseDown = useCallback(
    (e: React.MouseEvent) => {
      e.preventDefault();
      setIsDragging(true);
    },
    [setIsDragging],
  );

  const handleMouseMove = useCallback(
    (e: MouseEvent) => {
      if (!isDragging) return;

      let newValue: number;

      if (mode === "pixel") {
        newValue = e.clientX;
      } else {
        if (!containerRef.current) return;
        const container = containerRef.current;
        const rect = container.getBoundingClientRect();
        newValue = ((e.clientX - rect.left) / rect.width) * 100;
      }

      const clampedValue = Math.max(minWidth, Math.min(maxWidth, newValue));
      onResize(clampedValue);
    },
    [isDragging, onResize, minWidth, maxWidth, mode],
  );

  const handleMouseUp = useCallback(() => {
    setIsDragging(false);
  }, [setIsDragging]);

  useEffect(() => {
    if (isDragging) {
      document.addEventListener("mousemove", handleMouseMove);
      document.addEventListener("mouseup", handleMouseUp);
      document.body.style.cursor = "col-resize";
      document.body.style.userSelect = "none";
    }

    return () => {
      document.removeEventListener("mousemove", handleMouseMove);
      document.removeEventListener("mouseup", handleMouseUp);
      document.body.style.cursor = "";
      document.body.style.userSelect = "";
    };
  }, [isDragging, handleMouseMove, handleMouseUp]);

  return {
    containerRef,
    handleMouseDown,
  };
};
