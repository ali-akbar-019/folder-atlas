import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { formatDate, formatSize } from "./format";
import type { useDuplicates } from "./useDuplicates";
import type { useSelection } from "./useSelection";

export default function Duplicates({ check, selection }: { check: ReturnType<typeof useDuplicates>; selection: ReturnType<typeof useSelection> }) {
  const { running, progress, report, message } = check;
  const [error, setError] = useState("");
  if (running) {
    return (
      <section>
        <p role="status">Comparing file contents...</p>
        {progress && <p><progress value={progress[0]} max={progress[1]} /> {formatSize(progress[0])} of {formatSize(progress[1])}</p>}
        <button className="secondary" onClick={check.cancel}>Cancel</button>
      </section>
    );
  }
  return (
    <section>
      <button className="primary" onClick={check.start}>Check for duplicates</button>
      {error && <p role="alert">{error}</p>}
      {message && <p role="status">{message}</p>}
      {report && (
        <>
          <p role="status">
            {report.totalGroups ? `${report.totalGroups} groups. Up to ${formatSize(report.savings)} could be freed by keeping one copy of each.` : "No duplicates found."}
            {report.skipped > 0 && ` ${report.skipped} files could not be checked.`}
          </p>
          <p>Identical files are not always unnecessary. Check each location before removing anything.</p>
          {report.totalGroups > report.groups.length && <p>Showing the {report.groups.length} largest groups.</p>}
          {report.groups.map((g) => (
            <table key={g.files[0].id}>
              <caption>{g.files.length} identical files, {formatSize(g.size)} each</caption>
              <tbody>
                {g.files.map((f) => (
                  <tr key={f.id}>
                    <td className="path">{f.path}</td>
                    <td>{f.modified === null ? "Unknown" : formatDate(f.modified)}</td>
                    <td>
                      {(() => {
                        const picked = selection.has(f.id);
                        const lastCopy = !picked && g.files.every((o) => o.id === f.id || selection.has(o.id));
                        return (
                          <button className="secondary" disabled={lastCopy} title={lastCopy ? "Keep at least one copy" : undefined}
                            onClick={() => (picked ? selection.remove(f.id) : selection.add(f))}>
                            {picked ? "Remove from review" : "Add to review"}
                          </button>
                        );
                      })()}
                    </td>
                    <td><button className="secondary" onClick={() => invoke("reveal_item", { id: f.id }).catch((e) => setError(String(e)))}>Show in folder</button></td>
                  </tr>
                ))}
              </tbody>
            </table>
          ))}
        </>
      )}
    </section>
  );
}
