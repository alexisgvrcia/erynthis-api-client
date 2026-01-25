import { Command, CornerDownLeft } from "lucide-react";
import { isMac } from "@/hooks/use-platform";

const WelcomeScreen = () => {
  const mac = isMac();

  return (
    <main className="flex-1 flex items-center justify-center">
      <div className="text-center max-w-sm mx-auto p-6">
        <div className="mb-6">
          <img
            src="/icon.svg"
            alt="Erynthis API Client"
            className="w-14 h-14 mx-auto mb-3"
          />
          <h1 className="text-lg font-semibold text-foreground mb-1">
            Erynthis API Client
          </h1>
          <p className="text-muted text-xs">Modern and elegant HTTP client</p>
        </div>

        <div className="mt-8 grid gap-2 text-left">
          <div className="flex items-center justify-between text-xs text-foreground-primary">
            <span>New Request</span>
            <span className="font-mono bg-muted/20 px-1.5 py-0.5 rounded border border-border flex items-center gap-1 min-h-[24px]">
              {mac ? (
                <Command className="w-3 h-3" />
              ) : (
                <span className="text-[10px] font-bold">Ctrl</span>
              )}
              <span>+</span>
              <span className="font-bold">N</span>
            </span>
          </div>
          <div className="flex items-center justify-between text-xs text-foreground-primary">
            <span>Send Request</span>
            <span className="font-mono bg-muted/20 px-1.5 py-0.5 rounded border border-border flex items-center gap-1 min-h-[24px]">
              {mac ? (
                <Command className="w-3 h-3" />
              ) : (
                <span className="text-[10px] font-bold">Ctrl</span>
              )}
              <span>+</span>
              <CornerDownLeft className="w-3 h-3" />
            </span>
          </div>
        </div>
      </div>
    </main>
  );
};

export default WelcomeScreen;
