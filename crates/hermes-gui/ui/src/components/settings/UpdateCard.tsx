import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { useUiStore } from "../../store/uiStore";
import { Button } from "../ui";
import { toast } from "../../utils/toast";

interface UpdateInfo {
  current: string;
  latest: string | null;
  newer: boolean;
  htmlUrl: string | null;
  notes: string | null;
}

export function UpdateCard() {
  const t = useUiStore((s) => s.t);
  const [current, setCurrent] = useState<string>("");
  const [info, setInfo] = useState<UpdateInfo | null>(null);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    invoke<string>("app_version")
      .then(setCurrent)
      .catch(() => setCurrent(""));
  }, []);

  const check = async () => {
    setBusy(true);
    try {
      const r = await invoke<UpdateInfo>("check_for_update");
      setInfo(r);
      setCurrent(r.current);
      if (r.newer) toast.info(t("update.newerToast", { v: r.latest ?? "" }));
      else toast.success(t("update.upToDate"));
    } catch (e) {
      toast.error(String(e instanceof Error ? e.message : e));
    } finally {
      setBusy(false);
    }
  };

  return (
    <section className="space-y-2">
      <h3 className="text-xs font-medium text-lebi-ink-muted uppercase tracking-wide">
        {t("update.title")}
      </h3>
      <p className="text-xs text-lebi-ink-muted leading-relaxed">{t("update.hint")}</p>
      <p className="text-sm text-lebi-ink">
        {t("update.current", { v: current || "—" })}
      </p>
      {info?.newer && (
        <div className="rounded-md border border-lebi-line bg-lebi-paper px-3 py-2 space-y-1">
          <p className="text-sm font-medium text-lebi-ink">
            {t("update.available", { v: info.latest ?? "" })}
          </p>
          <p className="text-xs text-lebi-ink-muted">{t("update.installHint")}</p>
          {info.htmlUrl && (
            <a
              href={info.htmlUrl}
              target="_blank"
              rel="noreferrer"
              className="text-xs text-lebi-primary underline"
            >
              {t("update.openRelease")}
            </a>
          )}
        </div>
      )}
      <Button variant="secondary" disabled={busy} onClick={() => void check()}>
        {busy ? t("update.checking") : t("update.check")}
      </Button>
    </section>
  );
}
