import { AnimatePresence, motion } from "framer-motion";
import { Menu } from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import RequestPanel from "@/components/panels/request-panel";
import ResponsePanel from "@/components/panels/response-panel";
import Sidebar from "@/components/sidebar/sidebar";
import TitleBar from "@/components/title-bar";
import WelcomeScreen from "@/components/welcome";
import { useAutoUpdater } from "@/hooks/use-auto-updater";
import { useDragResize } from "@/hooks/use-drag-resize";
import { useHotkeys } from "@/hooks/use-hotkeys";
import { ThemeProvider } from "@/providers/theme-provider";
import { useHttpStore } from "@/store/http-store";
import { useUIStore } from "@/store/ui-store";
import { cn } from "@/utils";
import { overlayAnimations, sidebarAnimations } from "@/utils/animations";

const App = () => {
  const {
    dragScale,
    setDragScale,
    sidebarWidth,
    setSidebarWidth,
    sidebarExpanded,
    toggleSidebar,
  } = useUIStore();
  const [activeTab, setActiveTab] = useState<"request" | "response">("request");
  const [isDragging, setIsDragging] = useState(false);
  const [isSidebarDragging, setIsSidebarDragging] = useState(false);

  const { activeRequestId } = useHttpStore();
  useAutoUpdater();
  useHotkeys();

  const { containerRef, handleMouseDown } = useDragResize({
    setDragScale,
    isDragging,
    setIsDragging,
    minWidth: 30,
    maxWidth: 90,
  });

  const handleTabChange = useCallback((tab: "request" | "response") => {
    setActiveTab(tab);
  }, []);

  const handleSidebarMouseDown = useCallback((e: React.MouseEvent) => {
    e.preventDefault();
    setIsSidebarDragging(true);
  }, []);

  useEffect(() => {
    if (!isSidebarDragging) return;

    const handleMouseMove = (e: MouseEvent) => {
      const newWidth = Math.max(200, Math.min(500, e.clientX));
      setSidebarWidth(newWidth);
    };

    const handleMouseUp = () => {
      setIsSidebarDragging(false);
    };

    document.addEventListener("mousemove", handleMouseMove);
    document.addEventListener("mouseup", handleMouseUp);
    document.body.style.cursor = "col-resize";
    document.body.style.userSelect = "none";

    return () => {
      document.removeEventListener("mousemove", handleMouseMove);
      document.removeEventListener("mouseup", handleMouseUp);
      document.body.style.cursor = "";
      document.body.style.userSelect = "";
    };
  }, [isSidebarDragging, setSidebarWidth]);

  return (
    <ThemeProvider>
      <div className="h-screen bg-background flex flex-col select-none overflow-hidden">
        <TitleBar />

        <div className="md:hidden bg-background border-b border-border px-4 py-3 flex items-center justify-between shrink-0">
          <button
            type="button"
            onClick={toggleSidebar}
            className="p-2 rounded-lg hover:bg-muted text-muted-foreground"
          >
            <Menu className="h-5 w-5" />
          </button>
          <div className="w-9" />
        </div>

        <div className="md:hidden">
          <AnimatePresence>
            {sidebarExpanded && (
              <motion.div
                {...overlayAnimations}
                className="fixed inset-x-0 bottom-0 top-7 z-30 bg-black/50"
                onClick={toggleSidebar}
              />
            )}
          </AnimatePresence>

          <AnimatePresence>
            {sidebarExpanded && (
              <motion.div
                {...sidebarAnimations.mobile}
                className="fixed left-0 top-9 bottom-0 z-40 w-80 min-w-72 max-w-[90%]"
              >
                <Sidebar className="h-full shadow-xl" />
              </motion.div>
            )}
          </AnimatePresence>
        </div>

        <div className="flex-1 flex overflow-hidden min-h-0">
          <div className="hidden md:flex h-full shrink-0">
            <div style={{ width: sidebarWidth }} className="shrink-0 h-full">
              <Sidebar className="h-full" />
            </div>
            <button
              type="button"
              className={cn(
                "w-[1px] bg-border hover:bg-primary/50 cursor-col-resize shrink-0 z-20",
                isSidebarDragging && "bg-primary/50",
              )}
              onMouseDown={handleSidebarMouseDown}
            />
          </div>

          <div
            className="flex-1 flex flex-col md:flex-row overflow-hidden min-h-0"
            ref={containerRef}
          >
            {activeRequestId ? (
              <>
                <div className="md:hidden bg-background border-b border-border px-4 shrink-0 relative z-10">
                  <div className="flex space-x-1">
                    <button
                      type="button"
                      onClick={() => handleTabChange("request")}
                      className={cn(
                        "flex-1 px-4 py-3 text-sm font-medium",
                        activeTab === "request"
                          ? "text-foreground border-b-2 border-primary"
                          : "text-muted-foreground hover:text-foreground",
                      )}
                    >
                      Request
                    </button>
                    <button
                      type="button"
                      onClick={() => handleTabChange("response")}
                      className={cn(
                        "flex-1 px-4 py-3 text-sm font-medium",
                        activeTab === "response"
                          ? "text-foreground border-b-2 border-primary"
                          : "text-muted-foreground hover:text-foreground",
                      )}
                    >
                      Response
                    </button>
                  </div>
                </div>

                <div
                  className={cn(
                    "flex-col min-w-0 h-full",
                    activeTab === "request" ? "flex" : "hidden",
                    "md:flex md:w-[var(--req-width)] md:border-r md:border-border",
                  )}
                  style={
                    { "--req-width": `${dragScale}%` } as React.CSSProperties
                  }
                >
                  <RequestPanel />
                </div>

                <button
                  type="button"
                  className={cn(
                    "hidden md:block w-[1px] bg-border hover:bg-primary/50 cursor-col-resize z-20",
                    isDragging && "bg-primary/50",
                  )}
                  onMouseDown={handleMouseDown}
                />

                <div
                  className={cn(
                    "flex-col min-w-0 h-full",
                    activeTab === "response" ? "flex" : "hidden",
                    "md:flex md:w-[var(--res-width)]",
                  )}
                  style={
                    {
                      "--res-width": `${100 - dragScale}%`,
                    } as React.CSSProperties
                  }
                >
                  <ResponsePanel />
                </div>
              </>
            ) : (
              <WelcomeScreen />
            )}
          </div>
        </div>
      </div>
    </ThemeProvider>
  );
};

export default App;
