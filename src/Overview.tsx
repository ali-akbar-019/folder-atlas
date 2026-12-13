import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { save } from "@tauri-apps/plugin-dialog";
import { formatDate, formatSize } from "./format";
import type { useScan, Group, Item } from "./useScan";

type Result = NonNullable<ReturnType<typeof useScan>["result"]>;

function Groups({ title, groups, total }: { title: string; groups: Group[]; total: number }) {
  return (
    <table>
      <caption>{title}</caption>
      <thead><tr><th>Group</th><th>Files</th><th>Size</th><th>Share</th></tr></thead>
      <tbody>
        {groups.filter((g) => g.count).map((g) => {
          const share = total ? (g.size / total) * 100 : 0;
          return (
            <tr key={g.label}>
              <td>{g.label}</td><td>{g.count}</td><td>{formatSize(g.size)}</td>
              <td><meter max={100} value={share} aria-hidden="true" /> {share.toFixed(1)}%</td>
            </tr>
          );
        })}
      </tbody>
    </table>
  );
}

function Items({ title, items }: { title: string; items: Item[] }) {
  return (
    <table>
      <caption>{title}</caption>
      <thead><tr><th>Path</th><th>Size</th><th>Modified</th></tr></thead>
      <tbody>
        {items.map((i) => (
          <tr key={i.path}>
            <td>{i.path}</td><td>{formatSize(i.size)}</td><td>{i.modified === null ? "Unknown" : formatDate(i.modified)}</td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}

const exports = [
  { kind: "report", label: "Readable report", ext: "txt" },
  { kind: "json", label: "Summary as JSON", ext: "json" },
  { kind: "csv", label: "File list as CSV", ext: "csv" },
];

function Export() {
  const [message, setMessage] = useState("");
  async function run(kind: string, ext: string) {
    const path = await save({ defaultPath: `folderatlas.${ext}`, filters: [{ name: ext.toUpperCase(), extensions: [ext] }] });
    if (!path) return;
    setMessage("Exporting...");
    try { await invoke("export_scan", { kind, path }); setMessage(`Exported to ${path}.`); }
    catch (e) { setMessage(`Export failed. ${String(e)}`); }
  }
  return (
    <div>
      <h2>Export</h2>
      <p>Exports include full file and folder paths, names, sizes and modified times from this scan. They stay on this computer, in the place you choose.</p>
      {exports.map((x) => <button key={x.kind} className="secondary" onClick={() => run(x.kind, x.ext)}>{x.label}</button>)}
      <p role="status">{message}</p>
    </div>
  );
}

export default function Overview({ result, onResetDemo, onExitDemo }: { result: Result; onResetDemo: () => void; onExitDemo: () => void }) {
  const { stats, analysis } = result;
  if (!stats.fileCount) return <p className="empty">No files found in this folder.</p>;
  return (
    <section>
      {result.demo && (
        <p role="status">
          This is sample data from a made up laptop. Nothing here is on your computer, and cleanup is simulated.{" "}
          <button className="secondary" onClick={onResetDemo}>Reset demo</button>{" "}
          <button className="secondary" onClick={onExitDemo}>Exit demo</button>
        </p>
      )}
      <p>
        <strong>{formatSize(stats.totalSize)}</strong> logical size in {stats.fileCount} files and {stats.folderCount} folders.
        {stats.errorCount > 0 && ` ${stats.errorCount} items could not be read, so totals are incomplete.`}
      </p>
      <Groups title="Storage by category" groups={analysis.categories} total={stats.totalSize} />
      <Items title="Largest files" items={analysis.largestFiles} />
      <Items title="Largest folders" items={analysis.largestFolders} />
      <Groups title="File sizes" groups={analysis.sizeRanges} total={stats.totalSize} />
      {analysis.oldest && <Items title="Oldest modified file" items={[analysis.oldest]} />}
      {analysis.newest && <Items title="Newest modified file" items={[analysis.newest]} />}
      <Export />
    </section>
  );
}
