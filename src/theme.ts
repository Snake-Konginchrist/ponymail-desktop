import { useMemo, useSyncExternalStore } from "react";
import { isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";

/** 正文在隔离的文档里显示，继承不到主窗口的颜色，需要把当前取值传进去。 */
export interface Palette {
  scheme: string;
  base: string;
  ink: string;
  link: string;
}

const scheme = matchMedia("(prefers-color-scheme: dark)");

function subscribe(changed: () => void) {
  const observer = new MutationObserver(changed);
  observer.observe(document.documentElement, {
    attributeFilter: ["data-theme"],
  });
  scheme.addEventListener("change", changed);
  return () => {
    observer.disconnect();
    scheme.removeEventListener("change", changed);
  };
}

// 返回字符串，颜色没有变化时不会触发重新渲染。
function snapshot() {
  const style = getComputedStyle(document.documentElement);
  return [
    style.colorScheme === "dark" ? "dark" : "light",
    ...["--base", "--ink", "--link"].map((name) =>
      style.getPropertyValue(name).trim(),
    ),
  ].join("|");
}

export function usePalette(): Palette {
  const value = useSyncExternalStore(subscribe, snapshot);
  return useMemo(() => {
    const [scheme, base, ink, link] = value.split("|");
    return { scheme, base, ink, link };
  }, [value]);
}

/** 外观保存在本机。系统标题栏一起切换，避免窗口顶部与内容深浅不同。 */
export function applyTheme(theme: string) {
  document.documentElement.dataset.theme = theme;
  localStorage.theme = theme;
  if (!isTauri()) return;
  // 个别 Linux 桌面不支持设置标题栏，不影响窗口内容。
  void (async () =>
    getCurrentWindow().setTheme(
      theme === "light" || theme === "dark" ? theme : null,
    ))().catch(() => {});
}
