import { cn } from "@/utils";
import { Trash2, TriangleWarning as FileWarning } from "reicon-react";
import { memo, useCallback } from "react";
import SyntaxHighlighter from "@/components/syntax-highlighter";
import CopyButton from "@/components/ui/copy-button";
import Dropdown from "@/components/ui/drop-down";
import EmptyState from "@/components/ui/empty-state";
import Tooltip from "@/components/ui/tooltip";
import { VIEW_MODE_OPTIONS } from "@/constants/index";
import type { BodyViewType } from "@/types/data";
import type { HttpResponse } from "@/types/http";

interface ResponseBodyTabProps {
  responseData: HttpResponse | null;
  bodyViewMode: BodyViewType;
  onViewModeChange: (mode: BodyViewType) => void;
  onDeleteResponse: () => void;
  requestUrl: string;
  isDragging?: boolean;
}

const ResponseBodyTab = memo(
  ({
    responseData,
    bodyViewMode,
    onViewModeChange,
    onDeleteResponse,
    requestUrl,
    isDragging = false,
  }: ResponseBodyTabProps) => {
    const processHtmlContent = useCallback(
      (htmlContent: string): string => {
        if (!requestUrl) return htmlContent;

        if (htmlContent.includes("<head>")) {
          return htmlContent.replace(
            /<head>/gi,
            `<head><base href="${requestUrl}"/>`,
          );
        }

        if (htmlContent.includes("<html>")) {
          return htmlContent.replace(
            /<html>/gi,
            `<html><head><base href="${requestUrl}"/></head>`,
          );
        }

        return htmlContent;
      },
      [requestUrl],
    );

    const getContentType = useCallback((): string => {
      if (!responseData?.headers["content-type"]) return "text/plain";
      const contentType: string = responseData.headers["content-type"];
      return contentType || "text/plain";
    }, [responseData?.headers]);

    const isHtmlContent = useCallback((): boolean => {
      if (!responseData) return false;
      const contentType = getContentType();
      const body = responseData.body;
      return (
        contentType.includes("text/html") ||
        (body
          ? body.trim().toLowerCase().startsWith("<!doctype html>") ||
            body.trim().toLowerCase().startsWith("<html")
          : false)
      );
    }, [responseData, getContentType]);

    if (!responseData?.body) {
      return <EmptyState icon={FileWarning} title="No response body" />;
    }

    const isHtml = isHtmlContent();

    if (isHtml && bodyViewMode === "pretty") {
      return (
        <div className="flex flex-col h-full">
          <div className="flex items-center justify-between px-4 py-2 border-b border-border/40 bg-background shrink-0">
            <div className="flex items-center gap-2">
              <div className="w-24">
                <Dropdown
                  options={VIEW_MODE_OPTIONS}
                  value={bodyViewMode}
                  onChange={(value: string) =>
                    onViewModeChange(value as BodyViewType)
                  }
                  className="w-full"
                  buttonClassName="h-8 text-xs px-2.5"
                  optionsClassName="z-[60]"
                  showCheck={false}
                />
              </div>
            </div>
            <div className="flex items-center gap-1.5">
              <CopyButton
                content={responseData?.body_pretty || responseData?.body || ""}
                title="Copy response body"
                className="px-2 py-1 text-xs"
              />
            </div>
          </div>
          <div className="flex-1 min-h-0 relative">
            {isDragging && (
              <div className="absolute inset-0 z-50 bg-transparent" />
            )}
            <iframe
              srcDoc={processHtmlContent(responseData?.body || "")}
              className={cn("w-full h-full border-0", isDragging && "pointer-events-none")}
              sandbox="allow-scripts"
              title="HTML Preview"
            />
          </div>
        </div>
      );
    }

    return (
      <div className="flex flex-col h-full">
        <div className="flex items-center justify-between px-4 py-2 border-b border-border/40 shrink-0">
          <div className="flex items-center gap-2">
            <div className="w-24">
              <Dropdown
                options={VIEW_MODE_OPTIONS}
                value={bodyViewMode}
                onChange={(value: string) =>
                  onViewModeChange(value as BodyViewType)
                }
                className="w-full"
                buttonClassName="h-8 text-xs px-2.5"
                optionsClassName="z-[60]"
                showCheck={false}
              />
            </div>
          </div>
          <div className="flex items-center gap-1.5">
            <CopyButton
              content={responseData?.body_pretty || responseData?.body || ""}
              title="Copy response body"
              className="px-2 py-1 text-xs"
            />
            <Tooltip content="Delete response" side="left">
              <button
                type="button"
                onClick={onDeleteResponse}
                className="p-1 rounded-md hover:bg-secondary text-muted hover:text-destructive"
              >
                <Trash2 className="w-3.5 h-3.5" />
              </button>
            </Tooltip>
          </div>
        </div>
        <div className="flex-1 min-h-0 overflow-hidden">
          <SyntaxHighlighter
            code={
              bodyViewMode === "pretty"
                ? responseData?.body_pretty
                : responseData?.body
            }
            language={
              isHtmlContent()
                ? "html"
                : getContentType().includes("json")
                  ? "json"
                  : "text"
            }
            className="h-full p-3"
          />
        </div>
      </div>
    );
  },
);

ResponseBodyTab.displayName = "ResponseBodyTab";
export default ResponseBodyTab;
