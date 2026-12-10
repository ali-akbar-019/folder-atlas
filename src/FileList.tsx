import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { formatDate, formatSize } from "./format";
import type { Item } from "./useScan";
import type { useSelection } from "./useSelection";

type Results = { total: number; hits: (Item & { id: number })[] };
const categories = ["Documents", "Images", "Videos", "Audio", "Archives", "Applications", "Code and Development", "Other"];
const blank = { text: "", category: "", extension: "", min: "", max: "", after: "", before: "" };

export default function FileList({ largest, selection }: { largest: boolean; selection: ReturnType<typeof useSelection> }) {
  const [filters, setFilters] = useState(blank);
  const [folders, setFolders] = useState(false);
  const [sort, setSort] = useState({ sort: "size", ascending: false });
  const [page, setPage] = useState(0);
  const [results, setResults] = useState<Results>();
  const [error, setError] = useState("");

  useEffect(() => {
    let stale = false;
    const bytes = (mb: string) => (mb ? Math.round(Number(mb) * 1048576) : null);
    const seconds = (day: string, time: string) => (day ? Math.floor(new Date(`${day}T${time}`).getTime() / 1000) : null);
    const query = {
      text: filters.text, category: folders ? "" : filters.category, extension: folders ? "" : filters.extension,
      folders, page, ...sort, minSize: bytes(filters.min), maxSize: bytes(filters.max),
      after: seconds(filters.after, "00:00:00"), before: seconds(filters.before, "23:59:59"),
    };
    const timer = setTimeout(() => {
      invoke<Results>("search_files", { query })
        .then((r) => { if (!stale) { setResults(r); setError(""); } })
        .catch((e) => { if (!stale) setError(String(e)); });
    }, 250);
    return () => { stale = true; clearTimeout(timer); };
  }, [filters, folders, sort, page]);

  const field = (key: keyof typeof blank, label: string, type = "text") => (
    <label>{label}
      <input type={type} min={type === "number" ? 0 : undefined} value={filters[key]}
        onChange={(e) => { setFilters({ ...filters, [key]: e.target.value }); setPage(0); }} />
    </label>
  );
  const heading = (key: string, label: string) => (
    <th aria-sort={sort.sort !== key ? "none" : sort.ascending ? "ascending" : "descending"}>
      <button onClick={() => { setSort({ sort: key, ascending: sort.sort === key && !sort.ascending }); setPage(0); }}>{label}</button>
    </th>
  );
  const reveal = (id: number) => invoke("reveal_item", { id }).catch((e) => setError(String(e)));

  return (
    <section>
      <div className="filters">
        {field("text", "Search by name", "search")}
        <label>Show
          <select value={folders ? "folders" : "files"} onChange={(e) => { setFolders(e.target.value === "folders"); setPage(0); }}>
            <option value="files">Files</option><option value="folders">Folders</option>
          </select>
        </label>
        {!folders && (
          <label>Category
            <select value={filters.category} onChange={(e) => { setFilters({ ...filters, category: e.target.value }); setPage(0); }}>
              <option value="">All</option>
              {categories.map((c) => <option key={c}>{c}</option>)}
            </select>
          </label>
        )}
        {!folders && !largest && field("extension", "Extension")}
        {field("min", "Min MB", "number")}
        {field("max", "Max MB", "number")}
        {!largest && field("after", "Modified from", "date")}
        {!largest && field("before", "Modified to", "date")}
        <button className="secondary" onClick={() => { setFilters(blank); setPage(0); }}>Clear filters</button>
      </div>
      {error && <p role="alert">{error}</p>}
      <p role="status">{results ? `${results.total} matching ${folders ? "folders" : "files"}` : "Searching..."}</p>
      {!!results?.hits.length && (
        <table>
          <thead><tr>{!folders && <th>Review</th>}{heading("name", "Name and path")}{heading("size", "Size")}{heading("modified", "Modified")}<th>Action</th></tr></thead>
          <tbody>
            {results.hits.map((h) => (
              <tr key={h.id}>
                {!folders && (
                  <td>
                    <input type="checkbox" aria-label={`Add ${h.path} to cleanup review`} checked={selection.has(h.id)}
                      onChange={(e) => (e.target.checked ? selection.add(h) : selection.remove(h.id))} />
                  </td>
                )}
                <td className="path">{h.path}</td>
                <td>{formatSize(h.size)}</td>
                <td>{h.modified === null ? "Unknown" : formatDate(h.modified)}</td>
                <td><button className="secondary" onClick={() => reveal(h.id)}>Show in folder</button></td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
      {results && results.total > 100 && (
        <p>
          <button className="secondary" disabled={page === 0} onClick={() => setPage(page - 1)}>Previous</button>{" "}
          Page {page + 1} of {Math.ceil(results.total / 100)}{" "}
          <button className="secondary" disabled={(page + 1) * 100 >= results.total} onClick={() => setPage(page + 1)}>Next</button>
        </p>
      )}
    </section>
  );
}
