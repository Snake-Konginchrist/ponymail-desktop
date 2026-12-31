import { createLucideIcon } from "lucide-react";

// 图标库里的项目列表用圆点表示，这里改用短横，与其他图标的画法一致。
export default createLucideIcon("bullet-list", [
  ["path", { d: "M3 6h4", key: "a" }],
  ["path", { d: "M3 12h4", key: "b" }],
  ["path", { d: "M3 18h4", key: "c" }],
  ["path", { d: "M11 6h10", key: "d" }],
  ["path", { d: "M11 12h10", key: "e" }],
  ["path", { d: "M11 18h10", key: "f" }],
]);
