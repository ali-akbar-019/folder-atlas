import { useState } from "react";
import { pages, type PageId } from "./pages";

export default function App() {
  const [current, setCurrent] = useState<PageId>("overview");
  const page = pages.find((p) => p.id === current)!;

  return (
    <div className="shell">
      <aside>
        <strong className="brand">FolderAtlas</strong>
        <nav aria-label="Main">
          {pages.map((p) => (
            <button key={p.id} aria-current={p.id === current ? "page" : undefined} onClick={() => setCurrent(p.id)}>
              {p.name}
            </button>
          ))}
        </nav>
        <small>Made by Ali Akbar</small>
      </aside>
      <main>
        <header>
          <h1>{page.name}</h1>
          <span className="location">No folder scanned</span>
        </header>
        <p className="empty">{page.empty}</p>
        {page.needsScan && (
          <button className="primary" onClick={() => setCurrent("scan")}>Go to Scan location</button>
        )}
      </main>
    </div>
  );
}
