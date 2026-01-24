import { check, Update } from "@tauri-apps/plugin-updater";

export const checkForUpdates = async (): Promise<Update | null> => {
    try {
        const update = await check();
        if (update?.available) {
            return update;
        }
        return null;
    } catch (error) {
        console.error("Failed to check for updates:", error);
        return null;
    }
};

export const installUpdate = async (update: Update) => {
    try {
        await update.downloadAndInstall();
    } catch (error) {
        console.error("Failed to install update:", error);
        throw error;
    }
};
