import type { CSSProperties } from "react";
import type { Account } from "./models";

interface Props {
  account?: Account;
  large?: boolean;
}

// 用首字母和用户选择的颜色标识账户。旁边都有完整地址或提示，读屏软件不必重复朗读。
export default function AccountTile({ account, large }: Props) {
  const label = account?.name || account?.email || "?";
  return (
    <span
      className={large ? "tile large" : "tile"}
      style={{ "--tile": account?.color ?? "transparent" } as CSSProperties}
      title={account?.email}
      aria-hidden="true"
    >
      {Array.from(label.trim())[0]?.toUpperCase()}
    </span>
  );
}
