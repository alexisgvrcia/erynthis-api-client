import { Send } from "lucide-react";
import { memo, useCallback, useMemo, useState } from "react";
import AuthTab from "@/components/tabs/auth-tab";
import BodyTab from "@/components/tabs/body-tab";
import HeadersTab from "@/components/tabs/headers-tab";
import ParamsTab from "@/components/tabs/params-tab";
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
    <div className={cn("flex flex-col", className)}>
      <div className="px-3 py-2.5 border-b border-border relative z-50">
        <div className="flex items-center gap-2">
          <Dropdown
            options={httpMethods}
            value={request.request.method}
            onChange={handleMethodChange}
            customDisplay={getCurrentDisplayMethod()}
            className="w-24"
            buttonClassName="h-8 text-xs px-2.5"
          />

          <div className="flex-1">
            <Input
              size="sm"
              type="text"
              value={request.request.url}
              onChange={handleUrlChange}
              onKeyDown={handleKeyPress}
              placeholder="Enter request URL..."
              variant="default"
              className="h-8"
            />
          </div>

          <Tooltip content="Send Request" side="bottom">
            <button
              type="button"
              onClick={handleExecuteRequest}
              className="h-8 px-3 rounded-md text-xs font-medium flex items-center justify-center bg-primary text-primary-foreground hover:opacity-90 transition-opacity"
            >
              <Send className="h-3.5 w-3.5" />
            </button>
          </Tooltip>
        </div>
      </div>

      <div className="flex-1 min-h-0 flex flex-col">
        <div className="flex border-b border-border shrink-0">
          {TABS.map((tab) => (
            <button
              type="button"
              key={tab.id}
              onClick={() => setActiveRequestTab(tab.id)}
              className={cn(
                "px-3 py-2 text-xs font-medium relative transition-colors",
                request.request.activeRequestTab === tab.id
                  ? "text-foreground border-b-2 border-primary"
                  : "text-muted hover:text-foreground hover:bg-primary/5",
              )}
            >
              {tab.label}
            </button>
          ))}
        </div>

        <div className="flex-1 min-h-0 overflow-visible">{renderActiveTab}</div>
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
              className="px-3 py-1.5 text-xs font-medium text-foreground border border-border rounded-md hover:bg-primary/5 transition-colors"
            >
              Cancel
            </button>
            <button
              type="button"
              onClick={handleCustomMethodSave}
              disabled={!isCustomMethodValid}
              className={cn(
                "px-3 py-1.5 text-xs font-medium rounded-md transition-opacity",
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
          <p className="mt-1 text-[10px] text-muted">
            Max 15 characters. Will be converted to uppercase.
          </p>
        </div>
      </Modal>
    </div>
  );
});

RequestPanel.displayName = "RequestPanel";

export default RequestPanel;
