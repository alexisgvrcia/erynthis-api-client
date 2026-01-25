import { CloudUpload } from "lucide-react";
import { memo, useMemo, useState } from "react";
import HistoryMenu from "@/components/menus/history-menu";
import ResponseBodyTab from "@/components/response/response-body-tab";
import ResponseHeadersTab from "@/components/response/response-headers-tab";
import EmptyState from "@/components/ui/empty-state";
import { RESPONSE_TABS } from "@/constants";
import { useHttpStore } from "@/store/http-store";
import type { BodyViewType, DropdownOption } from "@/types/data";
import type { HttpError, HttpResponse } from "@/types/http";
import {
  cn,
  formatFileSize,
  formatResponseTime,
  getStatusColor,
} from "@/utils";

interface ResponsePanelProps {
  className?: string;
  isDragging?: boolean;
}

const LoadingState = () => (
  <div className="h-full flex items-center justify-center">
    <div className="flex items-center gap-2.5">
      <div className="w-4 h-4 border-2 border-primary border-t-transparent rounded-full animate-spin" />
      <span className="text-xs text-muted">Sending request...</span>
    </div>
  </div>
);

const ResponseHeader = memo<{
  responseData: HttpResponse | null;
  errorData: HttpError | null;
  responseSize: number;
  onClearResponse: () => void;
  historyOptions: DropdownOption[];
  selectedResponseId: string;
  onResponseSelect: (id: string) => void;
  onDeleteResponse: (id: string) => void;
}>(
  ({
    responseData,
    errorData,
    responseSize,
    onClearResponse,
    historyOptions,
    selectedResponseId,
    onResponseSelect,
    onDeleteResponse,
  }) => (
    <div className="px-4 py-3 border-b border-border/40 shrink-0 bg-background relative z-20">
      <div className="flex items-center justify-between">
        <div className="flex items-center gap-3">
          <div
            className={cn(
              "flex items-center gap-1.5 px-2 py-1 rounded text-xs",
              getStatusColor(responseData?.status || errorData?.status || 0),
            )}
          >
            <span className="font-semibold">
              {responseData?.status || errorData?.status}
            </span>
            <span className="opacity-80">
              {responseData?.status_text || errorData?.error}
            </span>
          </div>
          {responseData && (
            <div className="flex items-center gap-2 text-xs text-muted-foreground">
              <span>{formatResponseTime(responseData.response_time)}</span>
              <span className="opacity-50">•</span>
              <span>{formatFileSize(responseSize)}</span>
            </div>
          )}
        </div>

        <HistoryMenu
          options={historyOptions}
          value={selectedResponseId}
          onSelect={onResponseSelect}
          onClearAll={onClearResponse}
          onDelete={onDeleteResponse}
        />
      </div>
    </div>
  ),
);

const ResponseTabs = memo<{
  responseData: HttpResponse | null;
  activeTab: string;
  onTabChange: (tabId: string) => void;
}>(({ responseData, activeTab, onTabChange }) => {
  const tabs = useMemo(() => {
    if (!responseData) return [];
    const headerCount = responseData?.headers
      ? Object.keys(responseData.headers).length
      : 0;
    return RESPONSE_TABS(headerCount);
  }, [responseData]);

  if (!responseData) return null;

  return (
    <div className="flex border-b border-border/40 shrink-0 px-4">
      {tabs.map((tab) => (
        <button
          type="button"
          key={tab.id}
          onClick={() => onTabChange(tab.id)}
          className={cn(
            "px-4 py-2 text-xs font-medium relative",
            activeTab === tab.id
              ? "text-foreground after:absolute after:bottom-0 after:left-0 after:right-0 after:h-0.5 after:bg-primary"
              : "text-muted-foreground hover:text-foreground",
          )}
        >
          {tab.label}
        </button>
      ))}
    </div>
  );
});

const ResponsePanel = memo(({ className, isDragging = false }: ResponsePanelProps) => {
  const {
    getSelectedRequest,
    isLoading,
    clearResponse,
    deleteResponse,
    setActiveResponseTab,
  } = useHttpStore();
  const { selectResponse } = useHttpStore();
  const [bodyViewMode, setBodyViewMode] = useState<BodyViewType>("pretty");

  const requestItem = getSelectedRequest();
  const selectedResponseId = requestItem?.selectedResponseId;

  const historyOptions = useMemo(() => {
    if (!requestItem?.responses || requestItem.responses.length === 0)
      return [];

    return requestItem.responses.map((response) => ({
      value: response.id,
      label: `${response.response?.status || response.error?.status || 404} - ${formatResponseTime(response.response?.response_time ?? 0)}`,
    }));
  }, [requestItem?.responses]);

  const selectedResponse = useMemo(
    () =>
      requestItem?.responses?.find((r) => r.id === selectedResponseId) ||
      requestItem?.responses?.[0],
    [requestItem?.responses, selectedResponseId],
  );

  const responseData = selectedResponse?.response || null;
  const errorData = selectedResponse?.error || null;

  const responseSize = useMemo(() => {
    return responseData?.body ? new Blob([responseData.body]).size : 0;
  }, [responseData?.body]);

  const handleResponseSelect = (responseId: string) => {
    if (requestItem) {
      selectResponse(requestItem.id, responseId);
    }
  };

  const handleDeleteResponse = () => {
    if (requestItem && selectedResponse) {
      deleteResponse(requestItem.id, selectedResponse.id);
    }
  };

  const handleDeleteSpecificResponse = (responseId: string) => {
    if (requestItem) {
      deleteResponse(requestItem.id, responseId);
    }
  };

  const renderTabContent = () => {
    switch (requestItem?.request.activeResponseTab) {
      case "body":
        return (
          <ResponseBodyTab
            responseData={responseData}
            bodyViewMode={bodyViewMode}
            onViewModeChange={setBodyViewMode}
            onDeleteResponse={handleDeleteResponse}
            requestUrl={requestItem?.request.url || ""}
            isDragging={isDragging}
          />
        );
      case "headers":
        return <ResponseHeadersTab responseData={responseData} />;
      default:
        return (
          <ResponseBodyTab
            responseData={responseData}
            bodyViewMode={bodyViewMode}
            onViewModeChange={setBodyViewMode}
            onDeleteResponse={handleDeleteResponse}
            requestUrl={requestItem?.request.url || ""}
            isDragging={isDragging}
          />
        );
    }
  };

  if (!requestItem) return null;

  if (isLoading) {
    return <LoadingState />;
  }

  if (!responseData && !errorData && requestItem.responses.length === 0) {
    return (
      <div className="flex-1 flex items-center justify-center p-6">
        <EmptyState
          icon={CloudUpload}
          title="No response yet"
          subtitle="Send a request to see the response"
        />
      </div>
    );
  }

  return (
    <div className={cn("flex flex-col h-full", className)}>
      {(responseData || errorData) && (
        <>
          <ResponseHeader
            responseData={responseData}
            errorData={errorData}
            responseSize={responseSize}
            onClearResponse={clearResponse}
            historyOptions={historyOptions}
            selectedResponseId={
              selectedResponseId || requestItem?.responses[0]?.id || ""
            }
            onResponseSelect={handleResponseSelect}
            onDeleteResponse={handleDeleteSpecificResponse}
          />
        </>
      )}

      {responseData && (
        <div className="flex-1 min-h-0 flex flex-col overflow-hidden">
          <ResponseTabs
            responseData={responseData}
            activeTab={requestItem.request.activeResponseTab}
            onTabChange={setActiveResponseTab}
          />
          <div className="flex-1 min-h-0 overflow-hidden">
            {renderTabContent()}
          </div>
        </div>
      )}
    </div>
  );
});

export default ResponsePanel;
