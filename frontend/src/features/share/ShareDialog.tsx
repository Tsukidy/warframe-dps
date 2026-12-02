// Share (frontend.md §6 row 32, §9; PAR-32): the bare build code `wfd1-…` with Copy as the default action (the local
// server's port can change between runs, so the code is what travels), and the current page URL for this machine.
// The code is the one the last report carries (AD-18: Rust is the only codec); before the first report it is encoded
// through `/api/build/encode`.
import { useEffect, useState } from "react";
import { Input, Label, TextField } from "react-aria-components";
import type { DialogSlotProps } from "../registry";
import { useT, useServerMessage } from "../../i18n/I18nProvider";
import { Button, Dialog, Skeleton } from "../../design/primitives";
import { useAppStore } from "../../state/store";
import { isComplete } from "../../state/defaults";
import { withBuildCode } from "../../state/urlSync";
import { api, ApiError } from "../../api/client";
import type { Message } from "../../api/generated";
import { useCalcSession } from "../shell/useCalcSession";

/** Copies text to the clipboard; false when the browser refuses (no permission, insecure context). */
export async function copyText(text: string): Promise<boolean> {
  try {
    if (!navigator.clipboard) return false;
    await navigator.clipboard.writeText(text);
    return true;
  } catch {
    return false;
  }
}

/** The share code of the current document: the report's, else a fresh encode. */
function useShareCode(): { code?: string; error?: Message } {
  const { report } = useCalcSession();
  const doc = useAppStore((s) => s.doc);
  const [encoded, setEncoded] = useState<{ code?: string; error?: Message }>({});
  const fromReport = report?.code;
  useEffect(() => {
    if (fromReport || !isComplete(doc)) return;
    const ctl = new AbortController();
    api
      .encode(doc, { signal: ctl.signal })
      .then((r) => setEncoded({ code: r.code }))
      .catch((e: unknown) => {
        if (e instanceof ApiError) setEncoded({ error: e.msg });
      });
    return () => ctl.abort();
  }, [fromReport, doc]);
  return fromReport ? { code: fromReport } : encoded;
}

export function ShareDialog({ isOpen, onOpenChange }: DialogSlotProps) {
  const t = useT();
  const fmt = useServerMessage();
  const { code, error } = useShareCode();
  const [status, setStatus] = useState<"idle" | "copied" | "failed">("idle");
  const url = code ? withBuildCode(window.location.href, code) : undefined;
  const copy = async () => setStatus((await copyText(code ?? "")) ? "copied" : "failed");
  return (
    <Dialog isOpen={isOpen} onOpenChange={onOpenChange} title={t("share.title")}>
      <div className="flex flex-col gap-3" data-testid="share-dialog">
        <p className="m-0 text-sm text-fg-2">{t("share.help")}</p>
        {error && <p className="m-0 text-sm text-danger">{fmt(error)}</p>}
        {!code && !error && <Skeleton lines={2} />}
        {code && (
          <>
            <TextField value={code} isReadOnly className="flex flex-col gap-1">
              <Label className="text-xs text-fg-2">{t("share.code")}</Label>
              <Input
                data-testid="share-code"
                onFocus={(e) => e.currentTarget.select()}
                className="num h-9 w-full rounded-md border border-border bg-surface-2 px-2 text-xs text-fg-1 outline-none focus:border-accent"
              />
            </TextField>
            <div className="flex flex-wrap items-center gap-2">
              <Button variant="primary" onPress={() => void copy()} autoFocus>
                {t("share.copy")}
              </Button>
              <span role="status" aria-live="polite" className="text-sm text-fg-2" data-testid="share-status">
                {status === "copied" ? t("share.copied") : status === "failed" ? t("share.copyFailed") : ""}
              </span>
            </div>
            {url && (
              <TextField value={url} isReadOnly className="flex flex-col gap-1">
                <Label className="text-xs text-fg-2">{t("share.url")}</Label>
                <Input
                  onFocus={(e) => e.currentTarget.select()}
                  className="h-8 w-full rounded-md border border-border bg-surface-2 px-2 text-xs text-fg-2 outline-none focus:border-accent"
                />
              </TextField>
            )}
            <p className="m-0 text-xs text-fg-3">{t("share.urlHelp")}</p>
          </>
        )}
      </div>
    </Dialog>
  );
}
