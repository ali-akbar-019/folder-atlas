import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { formatSize } from "./format";

type Leftover = { id: number; path: string; size: number; kind: string };

export default function DevLeftovers() {
  const [items, setItems] = useState<Leftover[]>();
  const [error, setError] = useState("");
  useEffect(() => { invoke<Leftover[]>("find_leftovers").then(setItems).catch((e) => setError(String(e))); }, []);

  if (error) return <p role="alert">{error}</p>;
  if (!items) return <p role="status">Looking...</p>;
  if (!items.length) return <p className="empty">No development leftovers found in this scan.</p>;
  return (
    <section>
      <p role="status">{items.length} folders, {formatSize(items.reduce((s, i) => s + i.size, 0))} in total.</p>
      <p>These folders are rebuilt by their tools, but check that you don't need an old build before removing one. FolderAtlas does not move folders. Open one in your file manager to remove it.</p>
      <table>
        <thead><tr><th>Folder</th><th>Type</th><th>Size</th><th>Action</th></tr></thead>
        <tbody>
          {items.map((i) => (
            <tr key={i.id}>
              <td className="path">{i.path}</td><td>{i.kind}</td><td>{formatSize(i.size)}</td>
              <td><button className="secondary" onClick={() => invoke("reveal_item", { id: i.id }).catch((e) => setError(String(e)))}>Show in folder</button></td>
            </tr>
          ))}
        </tbody>
      </table>
    </section>
  );
}
