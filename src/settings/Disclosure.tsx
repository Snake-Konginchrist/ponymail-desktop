import type { ReactNode } from "react";
import { ChevronRight } from "lucide-react";

interface Props {
  title: string;
  summary: string;
  children: ReactNode;
}

// 收起时内容仍在表单里，校验和提交不受影响。提交出错时由表单展开对应的一组。
export default function Disclosure({ title, summary, children }: Props) {
  return (
    <details className="pm-settings-more">
      <summary>
        <strong>{title}</strong>
        <span>{summary}</span>
        <ChevronRight />
      </summary>
      <div>{children}</div>
    </details>
  );
}
