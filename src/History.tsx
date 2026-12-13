import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { formatSize } from "./format";

type Entry = { id: number; root: string; completedAt: number; totalSize: number; fileCount: number; folderCount: number; errorCount: number };

export default function History() {
  const [entries, setEntries] = useState<Entry[]>();
  const [error, setError] = useState("");
  const load = () => invoke<Entry[]>("get_history").then(setEntries).catch((e) => setError(String(e)));
  useEffect(() => { void load(); }, []);
  const remove = (id?: number) => invoke("delete_history", { id }).then(load).catch((e) => setError(String(e)));

  if (!entries) return <p role="status">Loading...</p>;
  return (
    <section>
      <p>History stores only the location, date and totals of each scan, never file names or contents.</p>
      {error && <p role="alert">{error}</p>}
      {!entries.length ? <p className="empty">No scans yet.</p> : (
        <>
          <button className="secondary" onClick={() => remove()}>Clear all history</button>
          <table>
            <thead><tr><th>Location</th><th>Scanned</th><th>Summary</th><th>Action</th></tr></thead>
            <tbody>
              {entries.map((e) => (
                <tr key={e.id}>
                  <td className="path">{e.root}</td>
                  <td>{new Date(e.completedAt * 1000).toLocaleString()}</td>
                  <td>{formatSize(e.totalSize)}, {e.fileCount} files, {e.folderCount} folders, {e.errorCount} unreadable</td>
                  <td><button className="secondary" onClick={() => remove(e.id)}>Delete entry</button></td>
                </tr>
              ))}
            </tbody>
          </table>
        </>
      )}
    </section>
  );
}
