import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { hierarchy, treemap, type HierarchyRectangularNode } from "d3-hierarchy";
import { formatDate, formatSize } from "./format";

type Child = { id: number; name: string; size: number; isDir: boolean; category: string; modified: number | null };
type Folder = { crumbs: { id: number; name: string }[]; size: number; items: Child[]; hiddenCount: number; hiddenSize: number };

const colors: Record<string, string> = {
  Folder: "#CFDCD3", Documents: "#C9D9E0", Images: "#E8D6B8", Videos: "#E5C3BF", Audio: "#D8CDE3",
  Archives: "#D9D3C3", Applications: "#C5CDE0", "Code and Development": "#C4E0D8", Other: "#E2E4E1",
};

function layout(items: Child[]) {
  const root = hierarchy<{ children?: Child[] }>({ children: items }).sum((d) => (d as Partial<Child>).size ?? 0);
  return treemap<{ children?: Child[] }>().size([1000, 560]).paddingInner(2)(root)
    .leaves() as unknown as HierarchyRectangularNode<Child>[];
}

export default function StorageMap({ id, setId }: { id: number; setId: (id: number) => void }) {
  const [folder, setFolder] = useState<Folder>();
  const [selected, setSelected] = useState<Child>();
  const [view, setView] = useState<"map" | "list">("map");
  const [error, setError] = useState("");

  useEffect(() => {
    let stale = false;
    setSelected(undefined);
    invoke<Folder>("get_folder", { id })
      .then((f) => { if (!stale) { setFolder(f); setError(""); } })
      .catch((e) => { if (!stale) setError(String(e)); });
    return () => { stale = true; };
  }, [id]);

  if (error) return <p role="alert">{error}</p>;
  if (!folder) return <p role="status">Loading folder...</p>;

  const share = (size: number) => `${folder.size ? ((size / folder.size) * 100).toFixed(1) : "0.0"}%`;
  const describe = (c: Child) => `${c.name}, ${c.category}, ${formatSize(c.size)}, ${share(c.size)}`;
  const pick = (c: Child) => (c.isDir ? setId(c.id) : setSelected(c));

  return (
    <section>
      <nav className="crumbs" aria-label="Folder path">
        {folder.crumbs.map((c, i) => (
          <button key={c.id} onClick={() => setId(c.id)} disabled={i === folder.crumbs.length - 1}>{c.name}</button>
        ))}
      </nav>
      <p>
        <button className="secondary" onClick={() => setView(view === "map" ? "list" : "map")}>
          {view === "map" ? "Show as list" : "Show as map"}
        </button>
      </p>
      {!folder.items.length ? <p>This folder is empty.</p> : view === "map" ? (
        folder.size === 0 ? <p>Nothing here takes up space. Use the list to see the items.</p> : (
          <div className="treemap">
            {layout(folder.items.filter((c) => c.size > 0)).map((n) => (
              <button
                key={n.data.id} title={describe(n.data)} aria-label={describe(n.data)} onClick={() => pick(n.data)}
                style={{
                  left: `${n.x0 / 10}%`, top: `${n.y0 / 5.6}%`, width: `${(n.x1 - n.x0) / 10}%`,
                  height: `${(n.y1 - n.y0) / 5.6}%`, background: colors[n.data.category],
                }}
              >
                {n.x1 - n.x0 > 90 && n.y1 - n.y0 > 50 && <>{n.data.name}<br />{n.data.category}, {formatSize(n.data.size)}</>}
              </button>
            ))}
          </div>
        )
      ) : (
        <table>
          <thead><tr><th>Name</th><th>Type</th><th>Size</th><th>Share</th></tr></thead>
          <tbody>
            {folder.items.map((c) => (
              <tr key={c.id}>
                <td><button className="secondary" onClick={() => pick(c)}>{c.name}</button></td>
                <td>{c.category}</td><td>{formatSize(c.size)}</td><td>{share(c.size)}</td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
      {folder.hiddenCount > 0 && (
        <p>{folder.hiddenCount} smaller items ({formatSize(folder.hiddenSize)}) are not shown.</p>
      )}
      {selected && (
        <p role="status">
          {describe(selected)}. Modified: {selected.modified === null ? "unknown" : formatDate(selected.modified)}.
          <br />
          <span className="location">{[...folder.crumbs.map((c) => c.name), selected.name].join(" / ")}</span>
        </p>
      )}
    </section>
  );
}
