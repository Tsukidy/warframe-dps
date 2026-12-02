// The loadout's undoable toast (frontend.md §5: a weapon switch drops illegal mods "with an undoable toast"). One
// toast at a time, announced politely, with Undo and Dismiss; it closes by itself after `TOAST_MS`.
import { createContext, useCallback, useContext, useEffect, useRef, useState, type ReactNode } from "react";
import { useT } from "../../i18n/I18nProvider";
import { Button, IconButton } from "../../design/primitives";
import { Icon } from "../../design/Icon";
import { useAppStore } from "../../state/store";

export const TOAST_MS = 10_000;

export interface ToastSpec {
  text: string;
  /** Detail lines (the dropped items). */
  details?: string[];
  onUndo?: () => void;
  /**
   * The store `revision` right after the change Undo reverts: Undo is offered only while the document is still at
   * that revision (a later edit, undo or redo would make the global undo revert something else).
   */
  undoRevision?: number;
}

type Show = (t: ToastSpec) => void;

const ToastContext = createContext<Show>(() => undefined);

export function useToast(): Show {
  return useContext(ToastContext);
}

export function ToastProvider({ children }: { children: ReactNode }) {
  const t = useT();
  const [toast, setToast] = useState<(ToastSpec & { id: number }) | null>(null);
  const seq = useRef(0);
  const revision = useAppStore((s) => s.revision);
  const show = useCallback<Show>((spec) => setToast({ ...spec, id: ++seq.current }), []);
  useEffect(() => {
    if (!toast) return;
    const h = setTimeout(() => setToast(null), TOAST_MS);
    return () => clearTimeout(h);
  }, [toast]);
  return (
    <ToastContext.Provider value={show}>
      {children}
      <div role="status" aria-live="polite" className="pointer-events-none fixed bottom-4 left-4 z-50 max-w-sm">
        {toast && (
          <div
            data-testid="loadout-toast"
            className="pointer-events-auto flex items-start gap-2 rounded-md border border-border-strong bg-surface-3 px-3 py-2 text-sm text-fg-1 shadow-[var(--shadow-raised)]"
          >
            <Icon name="info" size={16} className="mt-0.5 shrink-0 text-stat" />
            <div className="min-w-0 flex-1">
              <p className="m-0">{toast.text}</p>
              {toast.details && toast.details.length > 0 && (
                <p className="m-0 mt-0.5 truncate text-xs text-fg-2">{toast.details.join(", ")}</p>
              )}
            </div>
            {toast.onUndo && (toast.undoRevision === undefined || toast.undoRevision === revision) && (
              <Button
                size="sm"
                variant="ghost"
                onPress={() => {
                  toast.onUndo?.();
                  setToast(null);
                }}
              >
                {t("shell.toast.undo")}
              </Button>
            )}
            <IconButton icon="close" label={t("shell.toast.dismiss")} onPress={() => setToast(null)} />
          </div>
        )}
      </div>
    </ToastContext.Provider>
  );
}
