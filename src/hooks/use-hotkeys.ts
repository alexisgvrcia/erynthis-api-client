import { useEffect, useCallback } from "react";
import { useHttpStore } from "@/store/http-store";
import { usePlatform } from "@/hooks/use-platform";

export const useHotkeys = () => {
    const { createRequest, sendRequest, activeRequestId } = useHttpStore();
    const platform = usePlatform();

    const handleKeyDown = useCallback(async (e: KeyboardEvent) => {
        const isMac = platform === "macos";
        const isValidModifier = isMac ? e.metaKey : e.ctrlKey;

        if (isValidModifier && e.key.toLowerCase() === "n") {
            e.preventDefault();
            createRequest();
            return;
        }

        if (isValidModifier && e.key === "Enter") {
            if (activeRequestId) {
                e.preventDefault();
                await sendRequest();
            }
            return;
        }
    }, [createRequest, sendRequest, activeRequestId, platform]);

    useEffect(() => {
        window.addEventListener("keydown", handleKeyDown);
        return () => window.removeEventListener("keydown", handleKeyDown);
    }, [handleKeyDown]);
};
