import { File, X } from "lucide-react";
import type { FileData } from "../models";
import { fileSize } from "./files";
import { t } from "../i18n";

interface Props {
  files: FileData[];
  reading: boolean;
  onRemove: (next: FileData[]) => void;
}

export default function Attachments({ files, reading, onRemove }: Props) {
  if (!files.length) return null;
  return (
    <ul className="compose-files" aria-label={t("附件列表")}>
      {files.map((file, index) => (
        // 两个不同目录中的附件可能同名，不能按名称删除。
        <li key={index} title={file.name}>
          <File size={15} aria-hidden="true" />
          <span>{file.name}</span>
          <small>{fileSize(file.data)}</small>
          <button
            className="compose-icon"
            type="button"
            disabled={reading}
            aria-label={t("移除附件 {{name}}", { name: file.name })}
            onClick={() =>
              onRemove(files.filter((_, position) => position !== index))
            }
          >
            <X size={14} />
          </button>
        </li>
      ))}
    </ul>
  );
}
