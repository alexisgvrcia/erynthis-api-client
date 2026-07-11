import { create } from "zustand";
import { persist } from "zustand/middleware";
import type { Settings } from "@/types/data";

export interface UIStore {
  dragScale: number;
  sidebarWidth: number;
  sidebarExpanded: boolean;
  setDragScale: (scale: number) => void;
  setSidebarWidth: (width: number) => void;
  settings: Settings;
  toggleSidebar: () => void;
  updateSettings: (settings: Partial<Settings>) => void;
}

export const useUIStore = create<UIStore>()(
  persist(
    (set) => ({
      dragScale: 55,
      sidebarWidth: 320,
      sidebarExpanded: false,
      settings: {
        theme: "light" as "light" | "dark" | "system",
        lightTheme: "erynthis-light",
        darkTheme: "erynthis-dark",
        autoUpdate: true,
      },
      setDragScale: (scale) => set({ dragScale: Math.max(30, Math.min(90, scale)) }),
      setSidebarWidth: (width) =>
        set({ sidebarWidth: Math.max(200, Math.min(500, width)) }),
      toggleSidebar: () =>
        set((state) => ({ sidebarExpanded: !state.sidebarExpanded })),
      updateSettings: (settings) => {
        set((state) => ({
          settings: { ...state.settings, ...settings },
        }));
        void emit("settings-changed", settings);
      },
    }),
    {
      name: "ui-store",
      partialize: (state) => ({
        dragScale: state.dragScale,
        sidebarWidth: state.sidebarWidth,
        sidebarExpanded: state.sidebarExpanded,
        settings: state.settings,
      }),
      merge: (persistedState: unknown, currentState) => {
        const persisted = persistedState as Partial<UIStore>;
        return {
          ...currentState,
          ...persisted,
          dragScale: Math.max(
            30,
            Math.min(90, persisted.dragScale ?? currentState.dragScale),
          ),
          sidebarWidth: Math.max(
            200,
            Math.min(500, persisted.sidebarWidth ?? currentState.sidebarWidth),
          ),
          settings: {
            theme: "light",
            lightTheme: "erynthis-light",
            darkTheme: "erynthis-dark",
            autoUpdate: true,
            ...persisted.settings,
          },
        };
      },
    },
  ),
);
import { emit } from "@tauri-apps/api/event";
