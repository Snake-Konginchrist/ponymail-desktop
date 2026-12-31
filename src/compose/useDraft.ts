import { useEffect, useRef, useState } from "react";
import { saveDraft } from "../api";
import type { Draft } from "../models";
import { forStorage, restore } from "./content";

type Status = "idle" | "dirty" | "saving" | "saved" | "failed";

// 每次打开写信窗口只消费一次 initial，父组件刷新账号或信件时不能覆盖正在输入的正文。
export function useDraft(initial: Draft) {
  const [version, setVersion] = useState(() => restore(initial));
  const [status, setStatus] = useState<Status>("idle");
  const current = useRef(version);
  const timer = useRef<number | undefined>(undefined);
  const tail = useRef(Promise.resolve());
  const revision = useRef("");
  const queued = useRef<typeof version | null>(null);

  useEffect(() => () => window.clearTimeout(timer.current), []);

  // 手动保存、自动保存与丢弃共用一条串行队列。相同快照直接等待原来的
  // Promise；失败可以重试，旧快照完成时不能把新输入误标成“已保存”。
  function flush(discard = false): Promise<void> {
    window.clearTimeout(timer.current);
    const snapshot = current.current;
    if (!discard && queued.current === snapshot) return tail.current;
    queued.current = discard ? null : snapshot;
    setStatus("saving");
    revision.current = crypto.randomUUID();
    const value = discard
      ? null
      : {
          ...forStorage(snapshot.draft, snapshot.signed),
          revision: revision.current,
        };
    const write = tail.current.catch(() => {}).then(() => saveDraft(value));
    tail.current = write;
    write.then(
      () => {
        if (current.current === snapshot && tail.current === write)
          setStatus("saved");
      },
      () => {
        if (tail.current !== write) return;
        queued.current = null;
        if (current.current === snapshot) setStatus("failed");
      },
    );
    return write;
  }

  function edit(patch: Partial<Draft>, signed = current.current.signed) {
    // 从最近一次输入合并，避免异步附件读取完成后覆盖期间编辑的地址或正文。
    current.current = { draft: { ...current.current.draft, ...patch }, signed };
    setVersion(current.current);
    setStatus("dirty");
    window.clearTimeout(timer.current);
    timer.current = window.setTimeout(() => void flush(), 700);
  }

  return { ...version, status, edit, flush, revision };
}
