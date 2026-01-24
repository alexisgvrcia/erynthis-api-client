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
      sidebarExpanded: true,
      settings: {
        theme: "light" as "light" | "dark" | "system",
        lightTheme: "erynthis-light",
        darkTheme: "erynthis-dark",
        autoUpdate: true,
      },
      setDragScale: (scale) => set({ dragScale: scale }),
      setSidebarWidth: (width) => set({ sidebarWidth: width }),
      toggleSidebar: () =>
        set((state) => ({ sidebarExpanded: !state.sidebarExpanded })),
      updateSettings: (settings) =>
        set((state) => ({
          settings: { ...state.settings, ...settings },
        })),
    }),
    {
      name: "ui-store",
      partialize: (state) => ({
        dragScale: state.dragScale,
        sidebarWidth: state.sidebarWidth,
        sidebarExpanded: state.sidebarExpanded,
        settings: state.settings,
      }),
      merge: (persistedState: any, currentState) => {
        return {
          ...currentState,
          ...persistedState,
          settings: {
            theme: "light",
            lightTheme: "erynthis-light",
            darkTheme: "erynthis-dark",
            autoUpdate: true,
            ...persistedState?.settings,
          },
        };
      },
    },
  ),
);
