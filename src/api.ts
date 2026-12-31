import { invoke } from "@tauri-apps/api/core";
import type { Account, Draft, Folder, Mail, Detail, Job } from "./models";

// 只传递邮件标识和明确的操作。文件路径、凭据和原始 MIME 始终由原生端控制。
export const saveDraft = (draft: Draft | null) =>
  invoke<void>("save_draft", { draft });
export const api = {
  accounts: () => invoke<Account[]>("accounts"),
  save: (account: Account, password: string, proxyPassword: string) =>
    invoke<void>("save_account", { account, password, proxyPassword }),
  remove: (id: string) => invoke<void>("remove_account", { id }),
  watch: (id: string) => invoke<boolean>("watch_inbox", { id }),
  folders: (id: string) => invoke<Folder[]>("folders", { id }),
  cached: (id: string, folder: string, query: string) =>
    invoke<Mail[]>("cached", { id, folder, query }),
  fetch: (id: string, folder: string, query: string, offset: number) =>
    invoke<Mail[]>("sync", { id, folder, query, offset }),
  detail: (id: number) => invoke<Detail>("detail", { id }),
  attachment: (id: number, index: number, preview: boolean) =>
    invoke<string>("attachment", { id, index, preview }),
  images: (id: number) => invoke<Record<string, string>>("images", { id }),
  apply: (ids: number[], action: string, target?: string) =>
    invoke<void>("apply", { ids, action, target }),
  clear: () => invoke<void>("clear_cache"),
  loadDraft: () => invoke<Draft | null>("load_draft"),
  send: (draft: Draft, when: number | null) =>
    invoke<void>("send", { draft, when }),
  jobs: () => invoke<Job[]>("jobs"),
  cancel: (id: string) => invoke<void>("cancel", { id }),
  checkUpdate: () => invoke<string | null>("check_update"),
  installUpdate: () => invoke<void>("install_update"),
  notify: (title: string) => invoke<void>("notify", { title }),
};
