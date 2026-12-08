import type { useScan } from "./useScan";

function formatSize(bytes: number) {
  const units = ["B", "KB", "MB", "GB", "TB"];
  const i = bytes ? Math.min(Math.floor(Math.log(bytes) / Math.log(1024)), 4) : 0;
  return `${(bytes / 1024 ** i).toFixed(i ? 1 : 0)} ${units[i]}`;
}

export default function ScanPage({ scan }: { scan: ReturnType<typeof useScan> }) {
  const { path, status, progress, result, error } = scan;
  const scanning = status === "scanning";
  const stats = scanning ? progress : status === "done" ? result?.stats : undefined;

  return (
    <section>
      <p className="location">{path ?? "No folder chosen"}</p>
      <button className="secondary" onClick={scan.choose} disabled={scanning}>Choose folder</button>{" "}
      {scanning
        ? <button className="secondary" onClick={scan.cancel}>Cancel scan</button>
        : <button className="primary" onClick={scan.start} disabled={!path}>Start scan</button>}

      <p role="status">
        {scanning && "Scanning..."}
        {status === "cancelled" && "Scan cancelled. No results were saved from it."}
        {status === "done" && (result?.stats.errorCount ? "Scan completed with warnings." : "Scan completed.")}
        {status === "failed" && `Could not scan this folder. ${error} Choose another folder or try again.`}
      </p>
      {stats && (
        <p className="location">
          {formatSize(stats.totalSize)} logical size, {stats.fileCount} files, {stats.folderCount} folders,{" "}
          {stats.skippedLinks} links skipped, {stats.errorCount} unreadable
        </p>
      )}
      {scanning && progress && <p className="location">{progress.currentPath}</p>}
      {status === "done" && !!result?.warnings.length && (
        <details>
          <summary>Show warnings (up to 100)</summary>
          <ul>{result.warnings.map((w, i) => <li key={i}>{w}</li>)}</ul>
        </details>
      )}
    </section>
  );
}
