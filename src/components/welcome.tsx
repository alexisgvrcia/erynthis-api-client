import { Plus, Zap } from "lucide-react";

import { useHttpStore } from "@/store/http-store";

const WelcomeScreen = () => {
  const { createRequest } = useHttpStore();

  return (
    <main className="flex-1 flex items-center justify-center">
      <div className="text-center max-w-sm mx-auto p-6">
        <div className="mb-6">
          <div className="w-14 h-14 mx-auto mb-3 bg-gradient-to-br from-primary to-primary/70 rounded-xl flex items-center justify-center">
            <Zap className="h-7 w-7 text-primary-foreground" />
          </div>
          <h1 className="text-lg font-semibold text-foreground mb-1">
            Erynthis API Client
          </h1>
          <p className="text-muted text-xs">
            Modern and elegant HTTP client
          </p>
        </div>

        <button
          type="button"
          onClick={createRequest}
          className="w-full flex items-center justify-center gap-2 px-4 py-2.5 rounded-md bg-secondary border border-border hover:bg-primary/10 transition-colors"
        >
          <Plus className="h-4 w-4 text-primary" />
          <span className="text-foreground text-xs font-medium">
            Create your first request
          </span>
        </button>
      </div>
    </main>
  );
};

export default WelcomeScreen;
