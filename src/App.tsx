import { useState } from "react";
import { pages, type PageId } from "./pages";
import Overview from "./Overview";
import StorageMap from "./StorageMap";
import FileList from "./FileList";
import Duplicates from "./Duplicates";
import { useDuplicates } from "./useDuplicates";
import Cleanup from "./Cleanup";
import { useSelection } from "./useSelection";
import DevLeftovers from "./DevLeftovers";
import History from "./History";
import Settings from "./Settings";
import ScanPage from "./ScanPage";
import { useScan } from "./useScan";

export default function App() {
  const [current, setCurrent] = useState<PageId>("overview");
  const scan = useScan();
  const selection = useSelection(scan.result?.scannedAt);
  const duplicates = useDuplicates(scan.result?.scannedAt);
  const page = pages.find((p) => p.id === current)!;

  return (
    <div className="shell">
      <aside>
        <strong className="brand">FolderAtlas</strong>
        <nav aria-label="Main">
          {pages.map((p) => (
            <button key={p.id} aria-current={p.id === current ? "page" : undefined} onClick={() => setCurrent(p.id)}>
              {p.name}{p.id === "cleanup" && selection.items.length > 0 ? ` (${selection.items.length})` : ""}
            </button>
          ))}
        </nav>
        <small>Made by Ali Akbar</small>
      </aside>
      <main>
        <header>
          <h1>{page.name}</h1>
          <span className="location">{scan.result?.path ?? "No folder scanned"}</span>
          {scan.result?.demo && <span className="badge">Sample data</span>}
        </header>
        {current === "history" ? (
          <History />
        ) : current === "settings" ? (
          <Settings />
        ) : current === "junk" && scan.result ? (
          <DevLeftovers key={scan.result.scannedAt} />
        ) : current === "scan" ? (
          <ScanPage scan={scan} />
        ) : current === "overview" && scan.result ? (
          <Overview result={scan.result} onResetDemo={scan.loadDemo} onExitDemo={scan.exitDemo} />
        ) : current === "map" && scan.result ? (
          <StorageMap key={scan.result.scannedAt} id={scan.folderId} setId={scan.setFolderId} />
        ) : (current === "explorer" || current === "largest") && scan.result ? (
          <FileList key={`${current}-${scan.result.scannedAt}`} largest={current === "largest"} selection={selection} />
        ) : current === "duplicates" && scan.result ? (
          <Duplicates check={duplicates} selection={selection} />
        ) : current === "cleanup" && scan.result ? (
          <Cleanup selection={selection} demo={scan.result.demo} onRescan={() => { if (scan.result?.demo) { void scan.refreshDemo(); setCurrent("overview"); } else { setCurrent("scan"); void scan.start(); } }} />
        ) : (
          <>
            <p className="empty">{page.needsScan && scan.result ? "This view is not built yet." : page.empty}</p>
            {current === "overview" && !scan.result && (
              <button className="secondary" onClick={() => void scan.loadDemo()}>Explore FolderAtlas with sample data</button>
            )}
            {(current === "overview" || (page.needsScan && !scan.result)) && (
              <button className="primary" onClick={() => setCurrent("scan")}>Scan a folder</button>
            )}
          </>
        )}
      </main>
    </div>
  );
}
