import { useLayoutEffect, useRef, type ReactNode } from "react";

interface Props {
  title: string;
  onCancel: () => void;
  children: ReactNode;
  main?: boolean;
}

// 使用原生模态层隔离背景和键盘焦点。只让最上层处理 Esc；点击遮罩不关闭，
// 关闭行为统一交给写信窗口决定，避免编辑正文时意外丢稿。
export default function Dialog({ title, onCancel, main, children }: Props) {
  const ref = useRef<HTMLDialogElement>(null);
  useLayoutEffect(() => {
    const dialog = ref.current!;
    dialog.showModal();
    // 原生 dialog 默认会选中标题栏的关闭按钮。等模态层可聚焦后再定位，
    // 只在打开时执行，避免字段变化把输入法光标抢走。
    if (main) {
      dialog
        .querySelector<HTMLElement>("[data-compose-focus], .compose-editor")
        ?.focus();
    }
    return () => dialog.close();
  }, [main]);
  return (
    <dialog
      aria-label={title}
      ref={ref}
      className={main ? "compose-window" : "compose-sheet"}
      onKeyDown={(event) => {
        event.stopPropagation();
        if (event.key === "Escape" && !event.nativeEvent.isComposing) {
          event.preventDefault();
          onCancel();
        }
      }}
      onCancel={(event) => {
        event.preventDefault();
        event.stopPropagation();
        onCancel();
      }}
    >
      {children}
    </dialog>
  );
}
