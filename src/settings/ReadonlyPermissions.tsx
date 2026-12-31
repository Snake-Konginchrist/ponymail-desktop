import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import { t } from "../i18n";

type Permission = { id: string; email: string; enabled: boolean };

export default function ReadonlyPermissions() {
  const [rows, setRows] = useState<Permission[]>([]);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");

  useEffect(() => {
    let active = true;
    invoke<Permission[]>("readonly_permissions").then(
      (data) => {
        if (active) setRows(data);
      },
      (reason) => {
        if (active) setError(String(reason));
      },
    );
    return () => {
      active = false;
    };
  }, []);

  async function toggle({ id, enabled }: Permission) {
    setBusy(true);
    setError("");
    try {
      await invoke("set_readonly_permission", { id, enabled: !enabled });
      setRows((old) =>
        old.map((row) => (row.id === id ? { ...row, enabled: !enabled } : row)),
      );
    } catch (reason) {
      setError(String(reason));
    } finally {
      setBusy(false);
    }
  }

  return (
    <section>
      <h3>{t("MCP / CLI 只读权限")}</h3>
      <p>
        {t(
          "默认关闭。开启后，本机 MCP 和命令行均可读取该邮箱的邮件正文和附件名。",
        )}
      </p>
      <p>
        {t(
          "停止后台服务不会撤权，命令行仍可读取。关闭下方开关才会撤权，从下次请求起生效。",
        )}
      </p>
      {error && <p role="alert">{t(error)}</p>}
      {rows.map((row) => (
        <div className="pm-settings-row" key={row.id}>
          <span style={{ overflowWrap: "anywhere" }}>{row.email}</span>
          <button
            className="pm-settings-switch"
            role="switch"
            aria-label={`MCP / CLI: ${row.email}`}
            aria-checked={row.enabled}
            disabled={busy}
            onClick={() => toggle(row)}
          />
        </div>
      ))}
    </section>
  );
}
