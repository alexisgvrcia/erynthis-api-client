import { useCallback, useEffect, useRef } from "react";
import Input from "@/components/ui/input";
import Modal from "@/components/ui/modal";
import type { Environment } from "@/types/data";
import { cn } from "@/utils";

interface NewEnvironmentModalProps {
  isOpen: boolean;
  onClose: () => void;
  onCreate: (name: string) => void;
  existingEnvironments: Environment[];
  environmentName: string;
  onNameChange: (name: string) => void;
  error: string;
  onErrorClear: () => void;
}

const NewEnvironmentModal = ({
  isOpen,
  onClose,
  onCreate,
  existingEnvironments,
  environmentName,
  onNameChange,
  error,
  onErrorClear,
}: NewEnvironmentModalProps) => {
  const inputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    if (isOpen && inputRef.current) {
      inputRef.current.focus();
    }
  }, [isOpen]);

  const handleCreate = useCallback(() => {
    const trimmedName = environmentName.trim();

    if (!trimmedName) {
      return;
    }

    if (
      existingEnvironments.some(
        (env) => env.name.toLowerCase() === trimmedName.toLowerCase(),
      )
    ) {
      return;
    }

    onCreate(trimmedName);
  }, [environmentName, existingEnvironments, onCreate]);

  const handleInputChange = useCallback(
    (e: React.ChangeEvent<HTMLInputElement>) => {
      onNameChange(e.target.value);
      if (error) {
        onErrorClear();
      }
    },
    [onNameChange, error, onErrorClear],
  );

  const handleKeyDown = useCallback(
    (e: React.KeyboardEvent) => {
      if (e.key === "Enter") {
        e.preventDefault();
        handleCreate();
      } else if (e.key === "Escape") {
        e.preventDefault();
        onClose();
      }
    },
    [handleCreate, onClose],
  );

  const isValidName = environmentName.trim().length > 0;
  const isDuplicate = existingEnvironments.some(
    (env) => env.name.toLowerCase() === environmentName.trim().toLowerCase(),
  );

  const modalFooter = (
    <div className="flex gap-2">
      <button
        type="button"
        onClick={onClose}
        className="px-3 py-1.5 bg-secondary text-muted rounded hover:bg-primary/10 hover:text-foreground text-xs font-medium transition-colors"
      >
        Cancel
      </button>
      <button
        type="button"
        onClick={handleCreate}
        disabled={!isValidName || isDuplicate}
        className={cn(
          "flex-1 px-3 py-1.5 rounded text-xs font-medium transition-colors",
          isValidName && !isDuplicate
            ? "bg-primary text-primary-foreground hover:bg-primary/90"
            : "bg-secondary text-muted cursor-not-allowed opacity-50",
        )}
      >
        Create Environment
      </button>
    </div>
  );

  return (
    <Modal
      isOpen={isOpen}
      onClose={onClose}
      title="New Environment"
      size="md"
      footer={modalFooter}
    >
      <div className="space-y-3">
        <div>
          <label
            htmlFor="env-name"
            className="block text-xs font-medium text-foreground mb-1.5"
          >
            Environment Name
          </label>
          <Input
            id="env-name"
            type="text"
            ref={inputRef}
            value={environmentName}
            onChange={handleInputChange}
            onKeyDown={handleKeyDown}
            placeholder="Enter environment name"
            size="sm"
            variant="default"
            error={!!error}
            maxLength={50}
            autoComplete="off"
            spellCheck={false}
          />
          {error && (
            <p className="mt-1 text-[10px] text-destructive">{error}</p>
          )}
          {!error && environmentName.trim() && (
            <p className="mt-1 text-[10px] text-muted">
              {isDuplicate
                ? "An environment with this name already exists"
                : `Environment "${environmentName.trim()}" will be created`}
            </p>
          )}
        </div>
      </div>
    </Modal>
  );
};

export default NewEnvironmentModal;
