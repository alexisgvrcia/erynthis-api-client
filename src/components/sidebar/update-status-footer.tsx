import { useAutoUpdater } from "@/hooks/use-auto-updater";
import { Loader2, Download, CheckCircle2, AlertCircle, RefreshCw } from "lucide-react";

const UpdateStatusFooter = () => {
    const { status, progress, error, check, install, restart } = useAutoUpdater();

    if (status === 'IDLE' || status === 'UP_TO_DATE' || status === 'CHECKING') return null;

    return (
        <div className="px-2 py-2 border-t border-border shrink-0">
            {status === 'AVAILABLE' && (
                <div className="flex flex-col gap-2">
                    <div className="flex items-center gap-2 text-xs text-primary px-1">
                        <Download className="w-3.5 h-3.5" />
                        <span>Update available</span>
                    </div>
                    <button
                        onClick={install}
                        className="h-7 w-full px-2 py-1 bg-primary text-primary-foreground rounded text-xs hover:opacity-90 transition-opacity flex items-center justify-center gap-2"
                    >
                        <Download className="w-3.5 h-3.5" />
                        Download & Install
                    </button>
                </div>
            )}

            {status === 'DOWNLOADING' && (
                <div className="space-y-2 px-1">
                    <div className="flex justify-between items-center text-xs text-muted-foreground">
                        <span className="flex items-center gap-2">
                            <Download className="w-3.5 h-3.5 animate-bounce" />
                            Downloading...
                        </span>
                        <span>{progress}%</span>
                    </div>
                    <div className="h-1 w-full bg-secondary rounded-full overflow-hidden">
                        <div
                            className="h-full bg-primary transition-all duration-300 ease-out"
                            style={{ width: `${progress}%` }}
                        />
                    </div>
                </div>
            )}

            {status === 'DOWNLOADED' && (
                <div className="flex flex-col gap-2">
                    <div className="flex items-center gap-2 text-xs text-green-500 px-1">
                        <CheckCircle2 className="w-3.5 h-3.5" />
                        <span>Ready to install</span>
                    </div>
                    <button
                        onClick={restart}
                        className="h-7 w-full px-2 py-1 bg-primary text-primary-foreground rounded text-xs hover:opacity-90 transition-opacity flex items-center justify-center gap-2"
                    >
                        <RefreshCw className="w-3.5 h-3.5" />
                        Restart now
                    </button>
                </div>
            )}

            {status === 'ERROR' && (
                <div className="flex flex-col gap-1 text-xs text-destructive px-1">
                    <div className="flex items-center gap-2">
                        <AlertCircle className="w-3.5 h-3.5" />
                        <span>Update failed</span>
                    </div>
                    <button
                        onClick={check}
                        className="mt-1 flex items-center gap-1 text-xs hover:underline opacity-80"
                        title={error || 'Unknown error'}
                    >
                        <RefreshCw className="w-3.5 h-3.5" /> Retry
                    </button>
                </div>
            )}
        </div>
    );
};

export default UpdateStatusFooter;
