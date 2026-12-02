// Import (frontend.md §9; PAR-31, PAR-32): accepts our code, our URL, or a warframe-damage.com link (`?p=<LZString>&n=1`
// or legacy base64), decodes it through `/api/build/decode` (the server maps the inspiration's keys), shows the report
// before applying, and offers Undo after. The boot code's report (the shell's `bootDecode`) is shown here too and can
// be dismissed.
import { useState } from "react";
import { Label, TextArea, TextField } from "react-aria-components";
import type { DialogSlotProps } from "../registry";
import type { DecodeResponse, Message } from "../../api/generated";
import { api, ApiError, NETWORK_ERROR } from "../../api/client";
import { useServerMessage, useT } from "../../i18n/I18nProvider";
import { Button, Dialog } from "../../design/primitives";
import { reportHasEntries, useAppStore } from "../../state/store";
import { ImportReport } from "./ImportReport";

type Stage =
  | { kind: "edit" }
  | { kind: "decoding" }
  | { kind: "decoded"; res: DecodeResponse }
  | { kind: "failed"; error: Message; issues: Message[] }
  | { kind: "applied" };

export function ImportDialog({ isOpen, onOpenChange }: DialogSlotProps) {
  const t = useT();
  const fmt = useServerMessage();
  const [text, setText] = useState("");
  const [stage, setStage] = useState<Stage>({ kind: "edit" });
  const replaceDoc = useAppStore((s) => s.replaceDoc);
  const undo = useAppStore((s) => s.undo);
  const boot = useAppStore((s) => s.bootDecode);
  const dismissBoot = useAppStore((s) => s.setBootDecode);

  const decode = async () => {
    setStage({ kind: "decoding" });
    try {
      const res = await api.decode(text.trim());
      setStage({ kind: "decoded", res });
    } catch (e) {
      setStage(e instanceof ApiError ? { kind: "failed", error: e.msg, issues: e.issues } : { kind: "failed", error: NETWORK_ERROR, issues: [] });
    }
  };

  return (
    <Dialog isOpen={isOpen} onOpenChange={onOpenChange} title={t("share.import.title")} size="lg">
      {(close) => (
        <div className="flex flex-col gap-3" data-testid="import-dialog">
          {boot?.report && reportHasEntries(boot.report) && stage.kind === "edit" && (
            <section className="flex flex-col gap-2 rounded-md border border-warning p-2" aria-label={t("share.import.bootReport")}>
              <h3 className="m-0 text-sm font-semibold text-fg-1">{t("share.import.bootReport")}</h3>
              <ImportReport report={boot.report} />
              <Button size="sm" variant="ghost" className="self-start" onPress={() => dismissBoot(null)}>
                {t("shell.toast.dismiss")}
              </Button>
            </section>
          )}
          {(stage.kind === "edit" || stage.kind === "decoding" || stage.kind === "failed") && (
            <>
              <TextField value={text} onChange={setText} className="flex flex-col gap-1" autoFocus>
                <Label className="text-xs text-fg-2">{t("share.import.label")}</Label>
                <TextArea
                  rows={4}
                  placeholder={t("share.import.placeholder")}
                  className="num w-full rounded-md border border-border bg-surface-1 p-2 text-xs text-fg-1 outline-none focus:border-accent"
                />
              </TextField>
              <p className="m-0 text-xs text-fg-3">{t("share.import.help")}</p>
              {stage.kind === "failed" && (
                <div role="alert" className="text-sm text-danger" data-testid="import-error">
                  <p className="m-0">{fmt(stage.error)}</p>
                  {stage.issues.map((m, i) => (
                    <p key={i} className="m-0 text-xs">
                      {fmt(m)}
                    </p>
                  ))}
                </div>
              )}
              <div className="flex gap-2">
                <Button variant="primary" isDisabled={text.trim().length === 0 || stage.kind === "decoding"} onPress={() => void decode()}>
                  {t("share.import.read")}
                </Button>
                <Button variant="ghost" onPress={close}>
                  {t("common.cancel")}
                </Button>
              </div>
            </>
          )}
          {stage.kind === "decoded" && (
            <>
              <ImportReport report={stage.res.report} source={stage.res.source} />
              <div className="flex gap-2">
                <Button
                  variant="primary"
                  onPress={() => {
                    replaceDoc(stage.res.input, { label: "import" });
                    setStage({ kind: "applied" });
                  }}
                >
                  {t("share.import.apply")}
                </Button>
                <Button variant="ghost" onPress={() => setStage({ kind: "edit" })}>
                  {t("share.import.back")}
                </Button>
              </div>
            </>
          )}
          {stage.kind === "applied" && (
            <>
              <p role="status" className="m-0 text-sm text-fg-1">
                {t("share.import.applied")}
              </p>
              <div className="flex gap-2">
                <Button
                  variant="secondary"
                  onPress={() => {
                    undo();
                    setStage({ kind: "edit" });
                  }}
                >
                  {t("shell.toast.undo")}
                </Button>
                <Button variant="primary" onPress={close}>
                  {t("common.close")}
                </Button>
              </div>
            </>
          )}
        </div>
      )}
    </Dialog>
  );
}
