import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

export default function Settings() {
  const [text, setText] = useState("");
  const [message, setMessage] = useState("");
  useEffect(() => {
    invoke<{ excluded: string[] }>("get_settings").then((s) => setText(s.excluded.join("\n"))).catch((e) => setMessage(String(e)));
  }, []);

  async function save() {
    const excluded = text.split("\n").map((l) => l.trim()).filter(Boolean);
    try { await invoke("save_settings", { settings: { excluded } }); setMessage("Preferences saved. They apply to the next scan."); }
    catch (e) { setMessage(String(e)); }
  }

  return (
    <section>
      <label>Excluded folder names, one per line
        <textarea rows={6} value={text} onChange={(e) => setText(e.target.value)} placeholder="node_modules" />
      </label>
      <p>Any folder with a matching name is skipped during scans. Skipped folders are counted on the Scan location page.</p>
      <button className="primary" onClick={save}>Save preferences</button>
      <p role="status">{message}</p>
      <h2>Privacy</h2>
      <p>Scanning, hashing and analysis happen on this computer. FolderAtlas has no accounts, analytics or network requests. It stores scan summaries and these preferences in its local app data folder.</p>
      <h2>About</h2>
      <p>FolderAtlas 0.1.0, MIT license. Made by Ali Akbar.</p>
    </section>
  );
}
