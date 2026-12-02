// Explain drawer (frontend.md §4 <ExplainDrawer>, §7): any number with a probe (engine.md §11.2) opens a breakdown
// from `POST /api/explain`: value, equation, formula, inputs, contributions per effect and touched register rows.
//
// The open probe lives in a tiny store so a button in either pane can open it; each pane hosts the drawer for its own
// buttons (`scope`), so it also works when only one pane is mounted (phone layout).
import { create } from "zustand";
import { useMemo } from "react";
import { useIntl } from "react-intl";
import type { ExplainRequest } from "../../api/generated";
import { useCatalog, useExplain } from "../../api/queries";
import { ApiError } from "../../api/client";
import { formatServerMessage, useT, type NameResolver } from "../../i18n/I18nProvider";
import { useFormat } from "../../i18n/format";
import { useAppStore } from "../../state/store";
import { Badge, IconButton, Sheet, Skeleton } from "../../design/primitives";

export type ExplainScope = "results" | "target";

interface ExplainState {
  probe: string | null;
  scope: ExplainScope;
  label: string;
  open: (probe: string, label: string, scope: ExplainScope) => void;
  close: () => void;
}

export const useExplainStore = create<ExplainState>()((set) => ({
  probe: null,
  scope: "results",
  label: "",
  open: (probe, label, scope) => set({ probe, label, scope }),
  close: () => set({ probe: null }),
}));

/** A small button next to a number that opens its explanation. */
export function ExplainButton({ probe, label, scope = "results" }: { probe: string; label: string; scope?: ExplainScope }) {
  const t = useT();
  const open = useExplainStore((s) => s.open);
  return (
    <IconButton
      icon="info"
      label={t("results.explain.open", { what: label })}
      className="size-6"
      onPress={() => open(probe, label, scope)}
      data-probe={probe}
    />
  );
}

/** Item names for message arguments (`item`, `a`, `b` …). */
export function useNameResolver(): NameResolver {
  const catalog = useCatalog().data;
  return useMemo(() => {
    const names = new Map<number, string>();
    for (const i of catalog?.items ?? []) names.set(i.key, i.name);
    for (const w of catalog?.weapons ?? []) names.set(w.key, w.name);
    for (const e of catalog?.enemies ?? []) names.set(e.key, e.name);
    return (k: number) => names.get(k);
  }, [catalog]);
}

/** The drawer of one pane; open while the store's probe belongs to `scope`. */
export function ExplainHost({ scope }: { scope: ExplainScope }) {
  const t = useT();
  const probe = useExplainStore((s) => (s.scope === scope ? s.probe : null));
  const label = useExplainStore((s) => s.label);
  const close = useExplainStore((s) => s.close);
  const doc = useAppStore((s) => s.doc);
  const req = useMemo<ExplainRequest | undefined>(() => (probe ? { input: doc, probe } : undefined), [probe, doc]);
  return (
    <Sheet title={t("results.explain.title", { what: label })} isOpen={probe !== null} onOpenChange={(o) => !o && close()}>
      {req && <ExplainBody req={req} />}
    </Sheet>
  );
}

function ExplainBody({ req }: { req: ExplainRequest }) {
  const t = useT();
  const intl = useIntl();
  const f = useFormat();
  const resolve = useNameResolver();
  const q = useExplain(req);
  const msg = (m: Parameters<typeof formatServerMessage>[1]) => formatServerMessage(intl, m, resolve);
  if (q.isPending) return <Skeleton lines={5} />;
  if (q.isError) {
    const e = q.error;
    return (
      <p role="alert" className="m-0 text-sm text-danger">
        {e instanceof ApiError ? msg(e.msg) : t("common.error.unknown")}
      </p>
    );
  }
  const x = q.data;
  return (
    <div className="flex flex-col gap-4 text-sm" data-testid="explain-body">
      <div>
        <div className="text-xs text-fg-3">{t("results.explain.probe")}</div>
        <code className="text-xs break-all text-fg-2">{x.probe}</code>
      </div>
      <div className="flex items-baseline justify-between gap-2">
        <span className="num-card text-fg-1">{f.number(x.value, 4)}</span>
        <Badge tone="stat">{x.equation}</Badge>
      </div>
      <p className="m-0 text-fg-1">{msg(x.formula)}</p>
      {x.inputs.length > 0 && (
        <section>
          <h3 className="mb-1 text-xs font-semibold text-fg-2">{t("results.explain.inputs")}</h3>
          <dl className="m-0">
            {x.inputs.map((i) => (
              <div key={i.probe} className="flex items-baseline justify-between gap-3 py-0.5">
                <dt className="text-fg-2">{labelOr(msg(i.label), i.label.key, i.probe)}</dt>
                <dd className="num-table m-0 text-fg-1">{f.number(i.value, 4)}</dd>
              </div>
            ))}
          </dl>
        </section>
      )}
      {x.contributions.length > 0 && (
        <section>
          <h3 className="mb-1 text-xs font-semibold text-fg-2">{t("results.explain.contributions")}</h3>
          <dl className="m-0">
            {x.contributions.map((c, i) => (
              <div key={`${c.effect}-${i}`} className="flex items-baseline justify-between gap-3 py-0.5">
                <dt className="text-fg-2">
                  {labelOr(msg(c.label), c.label.key, c.item !== undefined ? (resolve(c.item) ?? c.effect) : c.effect)}
                </dt>
                <dd className="num-table m-0 text-fg-1">{f.number(c.value, 4)}</dd>
              </div>
            ))}
          </dl>
        </section>
      )}
      {x.rows.length > 0 && (
        <section>
          <h3 className="mb-1 text-xs font-semibold text-fg-2">{t("results.explain.rows")}</h3>
          <ul className="m-0 flex list-none flex-col gap-1 p-0">
            {x.rows.map((r) => (
              <li key={r.id}>
                <Badge>{r.id}</Badge> <span className="text-fg-2">{msg(r.text)}</span>
              </li>
            ))}
          </ul>
        </section>
      )}
    </div>
  );
}

/** A server label, or `fallback` when the catalogue has no text for its key (the formatter returned the key). */
function labelOr(text: string, key: string, fallback: string): string {
  return text === key ? fallback : text;
}
