import { useAutoUpdater } from "@/hooks/use-auto-updater";

const UpdaterHandler = () => {
    useAutoUpdater();
    return null;
};

export default UpdaterHandler;
