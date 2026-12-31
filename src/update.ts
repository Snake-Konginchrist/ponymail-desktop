import { useSyncExternalStore } from "react";
import { getVersion } from "@tauri-apps/api/app";
import { isTauri } from "@tauri-apps/api/core";
import { api } from "./api";
import { errorText } from "./errors";

interface State {
  current: string;
  /** 可安装的新版本，没有时为空。 */
  version: string;
  phase: "idle" | "checking" | "latest" | "installing" | "installed";
  error: string;
  /** 用户点了“稍后”，本次运行不再弹出提示。 */
  dismissed: boolean;
}

// 提示条和设置页显示同一份状态，因此放在组件之外。
let state: State = {
  current: "",
  version: "",
  phase: "idle",
  error: "",
  dismissed: false,
};
const listeners = new Set<() => void>();

function set(change: Partial<State>) {
  state = { ...state, ...change };
  listeners.forEach((listener) => listener());
}

export const useUpdate = () =>
  useSyncExternalStore(
    (listener) => {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
    () => state,
  );

const busy = () =>
  state.phase === "installed" ||
  state.phase === "checking" ||
  state.phase === "installing";

export async function checkUpdate(quiet = false) {
  if (busy()) return;
  set({ phase: "checking", error: "" });
  try {
    const version = (await api.checkUpdate()) ?? "";
    // 发现了更新的版本时重新提示，即使用户忽略过上一个。
    const dismissed = state.dismissed && version === state.version;
    set({ version, dismissed, phase: version ? "idle" : "latest" });
  } catch (cause) {
    // 自动检查失败（例如断网）不打扰用户，手动检查才显示原因。
    set({
      version: "",
      dismissed: true,
      phase: "idle",
      error: quiet ? "" : errorText(cause),
    });
  }
}

export async function installUpdate() {
  if (busy() || !state.version) return;
  set({ phase: "installing", error: "" });
  try {
    await api.installUpdate();
    // 退出请求未生效时，避免界面一直停在下载中。
    setTimeout(() => {
      set({
        phase: "installed",
        version: "",
        error: "更新已安装，请手动重启应用",
        dismissed: false,
      });
    }, 10000);
  } catch (cause) {
    set({
      version: "",
      phase: "idle",
      error: errorText(cause),
      dismissed: false,
    });
  }
}

export const dismissUpdate = () => set({ dismissed: true });

/** 启动时检查一次，之后每 6 小时检查一次。返回停止函数。 */
export function watchUpdates() {
  if (!isTauri()) return () => {};
  getVersion().then(
    (current) => set({ current }),
    () => {},
  );
  void checkUpdate(true);
  const timer = setInterval(() => void checkUpdate(true), 6 * 3600 * 1000);
  return () => clearInterval(timer);
}
