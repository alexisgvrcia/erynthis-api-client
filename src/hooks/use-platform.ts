import { type Platform, platform } from "@tauri-apps/plugin-os";
import { useEffect, useState } from "react";

const getFallbackPlatform = (): Platform => {
  if (typeof navigator === "undefined") return "linux";
  const ua = navigator.userAgent;
  if (ua.includes("Mac")) return "macos";
  if (ua.includes("Windows")) return "windows";
  return "linux";
};

export const usePlatform = () => {
  const [currentPlatform, setCurrentPlatform] =
    useState<Platform>(getFallbackPlatform);

  useEffect(() => {
    try {
      const result = platform();
      setCurrentPlatform(result);
    } catch (error) {
      console.error(error);
    }
  }, []);

  return currentPlatform;
};

export const isMac = () => {
  const platform = usePlatform();
  return platform === "macos";
};

export const isWindows = () => {
  const platform = usePlatform();
  return platform === "windows";
};

export const isLinux = () => {
  const platform = usePlatform();
  return platform === "linux";
};
