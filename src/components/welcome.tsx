import { Command, Keyboard } from "reicon-react";
import { isMac } from "@/hooks/use-platform";

const WelcomeScreen = () => {
  const mac = isMac();

  return (
    <main className="flex-1 flex items-center justify-center bg-background">
      <div className="text-center max-w-sm mx-auto p-6">
        <div className="mb-6">
          <img
            src="/icon.svg"
            alt="Erynthis API Client"
            className="w-14 h-14 mx-auto mb-4 drop-shadow-[0_10px_24px_rgba(55,98,227,0.22)]"
          />
          <h1 className="text-xl font-semibold tracking-[-0.025em] text-foreground mb-1 text-balance">
            Erynthis API Client
          </h1>
          <p className="text-muted-foreground text-sm text-pretty">A focused workspace for building and testing HTTP requests.</p>
        </div>

        <div className="mt-8 grid gap-2.5 text-left border-t border-border/70 pt-5">
          <div className="flex items-center justify-between text-xs text-muted-foreground">
            <span>New Request</span>
            <span className="font-mono bg-muted/20 px-1.5 py-0.5 rounded border border-border flex items-center gap-1 min-h-6">
              {mac ? (
                <Command className="w-3 h-3" />
              ) : (
                <span className="text-xs font-bold">Ctrl</span>
              )}
              <span>+</span>
              <span className="font-bold">N</span>
            </span>
          </div>
          <div className="flex items-center justify-between text-xs text-muted-foreground">
            <span>Send Request</span>
            <span className="font-mono bg-muted/20 px-1.5 py-0.5 rounded border border-border flex items-center gap-1 min-h-6">
              {mac ? (
                <Command className="w-3 h-3" />
              ) : (
                <span className="text-xs font-bold">Ctrl</span>
              )}
              <span>+</span>
              <Keyboard className="w-3 h-3" />
            </span>
          </div>
        </div>
      </div>
    </main>
  );
};

export default WelcomeScreen;
