import { Send } from "lucide-react";
import { memo, useCallback, useMemo, useState } from "react";
import AuthTab from "@/components/request/auth-tab";
import BodyTab from "@/components/request/body-tab";
import HeadersTab from "@/components/request/headers-tab";
import ParamsTab from "@/components/request/params-tab";
import Dropdown from "@/components/ui/drop-down";
import Input from "@/components/ui/input";
import Modal from "@/components/ui/modal";
import Tooltip from "@/components/ui/tooltip";
import { httpMethods, TABS } from "@/constants";

import { useHttpStore } from "@/store/http-store";
import { cn } from "@/utils";

interface RequestPanelProps {
  className?: string;
}

const RequestPanel = memo(({ className }: RequestPanelProps) => {
  const {
    getSelectedRequest,
    setMethod,
    setUrl,
    setActiveRequestTab,
    sendRequest,
  } = useHttpStore();

  const [customMethod, setCustomMethod] = useState("");
  const [isCustomMethodActive, setIsCustomMethodActive] = useState(false);
  const [isCustomModalOpen, setIsCustomModalOpen] = useState(false);
  const [tempCustomMethod, setTempCustomMethod] = useState("");
  const request = getSelectedRequest();

  const executeRequest = useCallback(async () => {
    if (!request) return;

    if (!request.request.url.trim()) return;

    try {
      await sendRequest();
    } catch {}
  }, [sendRequest, request]);

  const isValidRequest = useCallback(() => {
    if (!request) return false;

    return request.request.url.trim().length > 0;
  }, [request]);

  const isCustomMethodValid =
    tempCustomMethod.trim().length > 0 && tempCustomMethod.trim().length <= 15;

  const openCustomModal = useCallback(() => {
    setTempCustomMethod(customMethod);
    setIsCustomModalOpen(true);
  }, [customMethod]);

  const closeCustomModal = useCallback(() => {
    setIsCustomModalOpen(false);
    setTempCustomMethod("");
  }, []);

  const handleCustomMethodChange = useCallback((value: string) => {
    setTempCustomMethod(value.toUpperCase());
  }, []);

  const handleCustomMethodSave = useCallback(() => {
    if (isCustomMethodValid) {
      const trimmedValue = tempCustomMethod.trim();
      setCustomMethod(trimmedValue);
      setMethod(trimmedValue);
      setIsCustomMethodActive(true);
      closeCustomModal();
    }
  }, [isCustomMethodValid, tempCustomMethod, setMethod, closeCustomModal]);

  const handleCustomMethodCancel = useCallback(() => {
    closeCustomModal();
  }, [closeCustomModal]);

  const handleCustomMethodKeyDown = useCallback(
    (e: React.KeyboardEvent) => {
      if (e.key === "Enter") {
        e.preventDefault();
        handleCustomMethodSave();
      } else if (e.key === "Escape") {
        e.preventDefault();
        handleCustomMethodCancel();
      }
    },
    [handleCustomMethodSave, handleCustomMethodCancel],
  );

  const handleMethodChange = useCallback(
    (method: string) => {
      if (method === "CUSTOM") {
        openCustomModal();
      } else {
        setIsCustomMethodActive(false);
        setMethod(method);
      }
    },
    [openCustomModal, setMethod],
  );

  const getCurrentDisplayMethod = () => {
    if (isCustomMethodActive && customMethod) {
      return customMethod;
    }
    return request?.request.method;
  };

  const handleUrlChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    setUrl(e.target.value);
  };

  const handleKeyPress = useCallback(
    (e: React.KeyboardEvent) => {
      if (e.key === "Enter" && (e.ctrlKey || e.metaKey)) {
        e.preventDefault();
        if (isValidRequest()) {
          executeRequest();
        }
      }
    },
    [isValidRequest, executeRequest],
  );

  const handleExecuteRequest = () => {
    executeRequest();
  };

  const renderActiveTab = useMemo(() => {
    switch (request?.request.activeRequestTab) {
      case "headers":
        return <HeadersTab className="h-full" />;
      case "body":
        return <BodyTab className="h-full" />;
      case "auth":
        return <AuthTab className="h-full" />;
      case "params":
        return <ParamsTab className="h-full" />;
      default:
        return <HeadersTab className="h-full" />;
    }
  }, [request?.request.activeRequestTab]);

  if (!request) return null;

  return (
    <div className={cn("flex flex-col h-full bg-background", className)}>
      <div className="px-4 py-3 bg-background">
        <div className="flex items-center gap-2">
          <div className="shrink-0">
            <Dropdown
              options={httpMethods}
              value={request.request.method}
              onChange={handleMethodChange}
              customDisplay={getCurrentDisplayMethod()}
              className="w-28"
              buttonClassName="h-9 text-xs font-semibold text-foreground transition-colors"
            />
          </div>

          <div className="flex-1 relative group">
            <div className="relative flex items-center">
              <Input
                size="sm"
                type="text"
                value={request.request.url}
                onChange={handleUrlChange}
                onKeyDown={handleKeyPress}
                placeholder="https://api.example.com/v1/resource"
                variant="default"
                className="h-9 pr-10 font-mono text-sm transition-colors focus:ring-1 focus:border-primary/40 placeholder:text-muted-foreground/50"
              />
              <div className="absolute right-1 top-1/2 -translate-y-1/2">
                <Tooltip content="Send Request (Ctrl+Enter)" side="bottom">
                  <button
                    type="button"
                    onClick={handleExecuteRequest}
                    className="h-7 w-7 rounded-md flex items-center justify-center text-muted-foreground hover:text-primary hover:bg-background shadow-sm transition-all active:scale-95"
                  >
                    <Send className="h-3.5 w-3.5" />
                  </button>
                </Tooltip>
              </div>
            </div>
          </div>
        </div>
      </div>

      <div className="flex-1 min-h-0 flex flex-col">
        <div className="flex border-b border-border/40 px-4">
          {TABS.map((tab) => (
            <button
              type="button"
              key={tab.id}
              onClick={() => setActiveRequestTab(tab.id)}
              className={cn(
                "px-4 py-2 text-xs font-medium relative transition-colors duration-200",
                request.request.activeRequestTab === tab.id
                  ? "text-foreground after:absolute after:bottom-0 after:left-0 after:right-0 after:h-[1.5px] after:bg-primary"
                  : "text-muted-foreground hover:text-foreground",
              )}
            >
              {tab.label}
            </button>
          ))}
        </div>

        <div className="flex-1 min-h-0 overflow-hidden bg-background">
          {renderActiveTab}
        </div>
      </div>

      <Modal
        isOpen={isCustomModalOpen}
        onClose={closeCustomModal}
        title="Custom Method"
        footer={
          <>
            <button
              type="button"
              onClick={handleCustomMethodCancel}
              className="px-3 py-1.5 text-xs font-medium text-foreground border border-border rounded-md hover:bg-primary/5"
            >
              Cancel
            </button>
            <button
              type="button"
              onClick={handleCustomMethodSave}
              disabled={!isCustomMethodValid}
              className={cn(
                "px-3 py-1.5 text-xs font-medium rounded-md",
                isCustomMethodValid
                  ? "bg-primary text-primary-foreground hover:opacity-90"
                  : "bg-border text-muted cursor-not-allowed",
              )}
            >
              Save
            </button>
          </>
        }
      >
        <div className="mb-3">
          <label
            htmlFor="customMethod"
            className="block text-xs font-medium text-foreground mb-1.5"
          >
            Method name
          </label>
          <Input
            id="customMethod"
            type="text"
            size="sm"
            value={tempCustomMethod}
            onChange={(e) => handleCustomMethodChange(e.target.value)}
            placeholder="e.g. TRACE, CONNECT"
            variant="default"
            maxLength={15}
            onKeyDown={handleCustomMethodKeyDown}
            className="h-7"
          />
          <p className="mt-1 text-xs text-muted">
            Max 15 characters. Will be converted to uppercase.
          </p>
        </div>
      </Modal>
    </div>
  );
});

RequestPanel.displayName = "RequestPanel";

export default RequestPanel;
