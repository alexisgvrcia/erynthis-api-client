import { memo, useEffect, useMemo } from "react";
import { useTheme } from "@/providers/theme-provider";
import { useShikiStore } from "@/store/shiki-store";
import { useUIStore } from "@/store/ui-store";
import { cn } from "@/utils";

interface SyntaxHighlighterProps {
  code: string;
  language: string;
  className?: string;
}

const SyntaxHighlighter = memo(
  ({ code, language = "text", className = "" }: SyntaxHighlighterProps) => {
    const { highlighter, isLoading, initHighlighter } = useShikiStore();
    const { settings } = useUIStore();
    const { isDarkMode } = useTheme();

    useEffect(() => {
      initHighlighter();
    }, [initHighlighter]);

    const theme = isDarkMode ? settings.darkTheme : settings.lightTheme;

    const highlightedCode = useMemo(() => {
      if (isLoading || !highlighter || !code.trim()) {
        return code;
      }

      try {
        return highlighter.codeToHtml(code, {
          lang: language,
          theme: theme,
        });
      } catch {
        return `<pre><code>${code}</code></pre>`;
      }
    }, [code, language, highlighter, theme, isLoading]);

    const fallbackContent = (
      <pre
        className={cn(
          "text-xs text-foreground whitespace-pre-wrap break-all p-3 font-mono",
          className,
        )}
      >
        <code>{code}</code>
      </pre>
    );

    if (isLoading) {
      return (
        <div className={cn("flex items-center justify-center p-3", className)}>
          <div className="w-3.5 h-3.5 border-2 border-primary border-t-transparent rounded-full animate-spin" />
        </div>
      );
    }

    if (!highlightedCode || highlightedCode === code) {
      return fallbackContent;
    }

    return (
      <div
        className={cn("syntax-highlighter overflow-auto min-h-full", className)}
        dangerouslySetInnerHTML={{ __html: highlightedCode }}
      />
    );
  },
);

SyntaxHighlighter.displayName = "SyntaxHighlighter";

export default SyntaxHighlighter;
