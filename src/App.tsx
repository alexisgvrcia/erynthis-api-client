import { Menu } from "reicon-react";
import { useCallback, useState } from "react";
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

  const {
    containerRef: panelContainerRef,
    handlePointerDown: handlePanelPointerDown,
  } = useDragResize({
    onResize: setDragScale,
    isDragging,
    setIsDragging,
    minWidth: 30,
    maxWidth: 90,
    mode: "percentage",
  });

  const { handlePointerDown: handleSidebarResizePointerDown } = useDragResize({
    onResize: setSidebarWidth,
    isDragging: isSidebarDragging,
    setIsDragging: setIsSidebarDragging,
    minWidth: 200,
    maxWidth: 500,
    mode: "pixel",
  });

  const handleTabChange = useCallback((tab: "request" | "response") => {
    setActiveTab(tab);
  }, []);

  return (
    <ThemeProvider>
      <div className="h-screen bg-background flex flex-col select-none overflow-hidden">
        <TitleBar />

        <div className="md:hidden bg-background border-b border-border px-4 py-3 flex items-center justify-between shrink-0">
          <button
            type="button"
            onClick={toggleSidebar}
            className="p-2 rounded-lg hover:bg-secondary text-muted-foreground"
            aria-label="Toggle sidebar"
          >
            <Menu className="h-5 w-5" />
          </button>
          <div className="w-9" />
        </div>

        <div className="md:hidden">
          <button
            type="button"
            className={cn(
              "fixed inset-x-0 bottom-0 top-9 z-30 bg-black/40 transition-opacity duration-200 [transition-timing-function:cubic-bezier(0.23,1,0.32,1)]",
              sidebarExpanded ? "opacity-100" : "opacity-0 pointer-events-none",
            )}
            onClick={toggleSidebar}
            aria-label="Close sidebar"
          />

          <div
            className={cn(
              "fixed left-0 top-9 bottom-0 z-40 w-80 min-w-72 max-w-[90%] transition-transform duration-250 [transition-timing-function:cubic-bezier(0.32,0.72,0,1)]",
              sidebarExpanded ? "translate-x-0" : "-translate-x-full",
            )}
          >
            <Sidebar className="h-full shadow-xl" />
          </div>
        </div>

        <div className="flex-1 flex overflow-hidden min-h-0">
          <div className="hidden md:flex h-full shrink-0">
            <div style={{ width: sidebarWidth }} className="shrink-0 h-full">
              <Sidebar className="h-full" />
            </div>
            <button
              type="button"
              className={cn(
                "group relative w-2 -mx-1 cursor-col-resize shrink-0 z-20 touch-none bg-transparent after:absolute after:inset-y-0 after:left-1/2 after:w-px after:-translate-x-1/2 after:bg-border after:transition-colors",
                isSidebarDragging
                  ? "after:bg-primary"
                  : "hover:after:bg-primary/60",
              )}
              onPointerDown={handleSidebarResizePointerDown}
              data-resize-handle
              aria-label="Resize sidebar"
            />
          </div>

          <div
            className="flex-1 flex flex-col md:flex-row overflow-hidden min-h-0 bg-background"
            ref={panelContainerRef}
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
                    "hidden md:block group relative w-2 -mx-1 cursor-col-resize shrink-0 z-20 touch-none bg-transparent after:absolute after:inset-y-0 after:left-1/2 after:w-px after:-translate-x-1/2 after:bg-border after:transition-colors",
                    isDragging ? "after:bg-primary" : "hover:after:bg-primary/60",
                  )}
                  onPointerDown={handlePanelPointerDown}
                  data-resize-handle
                  aria-label="Resize request and response panels"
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
                  <ResponsePanel isDragging={isDragging} />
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
