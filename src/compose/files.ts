import type { FileData } from "../models";
import { t } from "../i18n";

// 限额针对接口实际传输的 Base64 字符串（ASCII，一个字符一个字节），
// 包括已恢复的附件和每个文件各自的补位，不包含 Data URL 前缀。
export const limit = 15 * 1024 * 1024;

export function payloadSize(files: FileData[]) {
  return files.reduce((sum, file) => sum + file.data.length, 0);
}

export function fileSize(data: string) {
  const bytes =
    data.length * 0.75 - (data.endsWith("==") ? 2 : data.endsWith("=") ? 1 : 0);
  return formatBytes(bytes);
}

export function formatBytes(bytes: number) {
  if (bytes < 1024) return bytes + " B";
  if (bytes < 1024 * 1024) return (bytes / 1024).toFixed(1) + " KB";
  return (bytes / 1024 / 1024).toFixed(1) + " MB";
}

function encode(file: File) {
  return new Promise<FileData>((resolve, reject) => {
    const reader = new FileReader();
    const failure = () =>
      reject(new Error(t("无法读取附件：{{name}}", { name: file.name })));
    reader.onerror = reader.onabort = failure;
    reader.onload = () => {
      const result = reader.result;
      if (typeof result !== "string" || !result.includes(",")) return failure();
      resolve({
        name: file.name,
        mime: file.type || "application/octet-stream",
        data: result.slice(result.indexOf(",") + 1),
      });
    };
    reader.readAsDataURL(file);
  });
}

export async function readFiles(existing: FileData[], picked: File[]) {
  const bytes = picked.reduce(
    (sum, file) => sum + 4 * Math.ceil(file.size / 3),
    payloadSize(existing),
  );
  if (bytes > limit)
    throw new Error(
      t("附件编码后合计不能超过 15 MB，请减少文件或压缩后再试。"),
    );
  // 预检通过后顺序读取，整批成功才交给草稿，失败时不留下半批附件。
  const files = [...existing];
  for (const file of picked) files.push(await encode(file));
  return files;
}
