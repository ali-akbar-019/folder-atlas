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

export default function Overview({ result }: { result: Result }) {
  const { stats, analysis } = result;
  if (!stats.fileCount) return <p className="empty">No files found in this folder.</p>;
  return (
    <section>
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
    </section>
  );
}
