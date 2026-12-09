export function formatSize(bytes: number) {
  const units = ["B", "KB", "MB", "GB", "TB"];
  const i = bytes ? Math.min(Math.floor(Math.log(bytes) / Math.log(1024)), 4) : 0;
  return `${(bytes / 1024 ** i).toFixed(i ? 1 : 0)} ${units[i]}`;
}

export const formatDate = (seconds: number) => new Date(seconds * 1000).toLocaleDateString();
