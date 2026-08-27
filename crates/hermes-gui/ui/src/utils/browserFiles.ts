import type { FileAttachment } from "../types";

export const MAX_UPLOAD_BYTES = 10 * 1024 * 1024;

export function fileToAttachment(file: File): Promise<FileAttachment> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => {
      const result = reader.result as string;
      const comma = result.indexOf(",");
      resolve({
        name: file.name,
        mediaType: file.type || "application/octet-stream",
        data: comma >= 0 ? result.slice(comma + 1) : result,
      });
    };
    reader.onerror = () => reject(reader.error ?? new Error("read failed"));
    reader.readAsDataURL(file);
  });
}

export async function attachmentsFromFiles(
  files: FileList | File[]
): Promise<{
  ok: FileAttachment[];
  tooLarge: string[];
  failed: string[];
}> {
  const ok: FileAttachment[] = [];
  const tooLarge: string[] = [];
  const failed: string[] = [];
  for (const file of Array.from(files)) {
    if (file.size > MAX_UPLOAD_BYTES) {
      tooLarge.push(file.name);
      continue;
    }
    try {
      ok.push(await fileToAttachment(file));
    } catch {
      failed.push(file.name);
    }
  }
  return { ok, tooLarge, failed };
}
