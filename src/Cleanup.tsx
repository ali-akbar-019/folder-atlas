import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { formatSize } from "./format";
import type { useSelection } from "./useSelection";

type Moved = { id: number; path: string; ok: boolean; message: string };

export default function Cleanup({ selection, onRescan, demo }: { selection: ReturnType<typeof useSelection>; onRescan: () => void; demo: boolean }) {
  const [confirming, setConfirming] = useState(false);
  const [working, setWorking] = useState(false);
  const [results, setResults] = useState<Moved[]>();
  const [error, setError] = useState("");
  const dialog = useRef<HTMLDialogElement>(null);
  const items = selection.items;
  const total = items.reduce((sum, i) => sum + i.size, 0);

  useEffect(() => {
    if (confirming) dialog.current?.showModal(); else dialog.current?.close();
  }, [confirming]);

  async function move() {
    setConfirming(false); setWorking(true); setError("");
    try {
      const moved = await invoke<Moved[]>("trash_items", { ids: items.map((i) => i.id) });
      setResults(moved);
      selection.removeMany(moved.filter((m) => m.ok).map((m) => m.id));
    } catch (e) {
      setError(String(e));
    }
    setWorking(false);
  }

  const done = results?.filter((r) => r.ok).length ?? 0;
  const failed = (results?.length ?? 0) - done;

  return (
    <section>
      {error && <p role="alert">{error}</p>}
      {results && (
        <div role="status">
          <p>
            {failed === 0 ? (demo ? `Removed ${done} sample files. Nothing on your computer changed.` : `Moved ${done} files to the system trash.`)
              : done === 0 ? "No files were moved."
              : `Moved ${done} of ${results.length} files. ${failed} could not be moved.`}
          </p>
          <ul>{results.filter((r) => !r.ok).map((r) => <li key={r.id}>{r.path || "Unknown item"}: {r.message}</li>)}</ul>
          {done > 0 && <p>Storage views are out of date until you {demo ? "refresh" : "scan again"}. <button className="secondary" onClick={onRescan}>{demo ? "Refresh sample summary" : "Rescan folder"}</button></p>}
        </div>
      )}
      {!items.length ? <p className="empty">No files selected for review. Add files from File explorer, Largest items or Duplicates.</p> : (
        <>
          <p role="status">{items.length} files selected, {formatSize(total)} in total. Nothing is moved until you confirm.</p>
          <table>
            <thead><tr><th>Full path</th><th>Size</th><th>Action</th></tr></thead>
            <tbody>
              {items.map((i) => (
                <tr key={i.id}>
                  <td className="path">{i.path}</td><td>{formatSize(i.size)}</td>
                  <td><button className="secondary" onClick={() => selection.remove(i.id)}>Remove from selection</button></td>
                </tr>
              ))}
            </tbody>
          </table>
          <button className="danger" disabled={working} onClick={() => setConfirming(true)}>
            {working ? "Moving..." : "Move selected files to trash"}
          </button>
        </>
      )}
      <dialog ref={dialog} onClose={() => setConfirming(false)} aria-labelledby="confirm-title">
        <h2 id="confirm-title">Move {items.length} files to the trash?</h2>
        <p>{demo ? "This is a simulation on sample data. No real files are touched. " : ""}{formatSize(total)} will be moved. FolderAtlas asks your operating system to move them to the trash, and files are not deleted permanently. Restoring is not guaranteed on external or network drives, or if the system trash is unavailable.</p>
        <button className="secondary" autoFocus onClick={() => setConfirming(false)}>Cancel</button>{" "}
        <button className="danger" onClick={move}>Move to trash</button>
      </dialog>
    </section>
  );
}
