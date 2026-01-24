import Modal from "@/components/ui/modal";
import { useState } from "react";
import type { SettingsTabId } from "./config";
import SettingsContent from "./settings-content";
import SettingsSidebar from "./settings-sidebar";

interface SettingsModalProps {
    isOpen: boolean;
    onClose: () => void;
}

const SettingsModal = ({ isOpen, onClose }: SettingsModalProps) => {
    const [activeTab, setActiveTab] = useState<SettingsTabId>("general");

    return (
        <Modal
            isOpen={isOpen}
            onClose={onClose}
            title="Settings"
            size="xl"
            className="w-full max-w-3xl h-[80vh] flex flex-col"
            contentClassName="p-0 flex-1 min-h-0"
        >
            <div className="flex h-full min-h-full">
                <SettingsSidebar activeTab={activeTab} onTabChange={setActiveTab} />
                <SettingsContent activeTab={activeTab} />
            </div>
        </Modal>
    );
};

export default SettingsModal;
