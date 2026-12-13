import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { open } from "@tauri-apps/plugin-dialog";

export type Stats = { totalSize: number; fileCount: number; folderCount: number; errorCount: number; skippedLinks: number; excludedFolders: number; currentPath: string };
export type Item = { path: string; size: number; modified: number | null };
export type Group = { label: string; size: number; count: number };
export type Analysis = { categories: Group[]; sizeRanges: Group[]; largestFiles: Item[]; largestFolders: Item[]; oldest: Item | null; newest: Item | null };
type Outcome = { stats: Stats; warnings: string[]; analysis: Analysis; demo: boolean };

export function useScan() {
  const [path, setPath] = useState<string>();
  const [status, setStatus] = useState<"idle" | "scanning" | "cancelled" | "done" | "failed">("idle");
  const [progress, setProgress] = useState<Stats>();
  const [result, setResult] = useState<Outcome & { path: string; scannedAt: number }>();
  const [error, setError] = useState("");
  const [folderId, setFolderId] = useState(0);

  useEffect(() => {
    const unlisten = listen<Stats>("scan-progress", (e) => setProgress(e.payload));
    return () => { void unlisten.then((stop) => stop()); };
  }, []);

  async function choose() {
    const picked = await open({ directory: true });
    if (picked) { setPath(picked); setStatus("idle"); }
  }

  async function start() {
    if (!path) return;
    setStatus("scanning"); setProgress(undefined); setError("");
    try {
      const outcome = await invoke<Outcome | null>("start_scan", { path });
      if (outcome) { setResult({ ...outcome, path, scannedAt: Date.now() }); setFolderId(0); }
      setStatus(outcome ? "done" : "cancelled");
    } catch (e) {
      setError(String(e)); setStatus("failed");
    }
  }

  async function loadDemo() {
    const outcome = await invoke<Outcome>("load_demo");
    setResult({ ...outcome, path: "Sample Laptop", scannedAt: Date.now() }); setFolderId(0);
  }
  async function refreshDemo() {
    const outcome = await invoke<Outcome>("refresh_demo");
    setResult({ ...outcome, path: "Sample Laptop", scannedAt: Date.now() }); setFolderId(0);
  }
  const exitDemo = () => { setResult(undefined); setFolderId(0); };
  const cancel = () => invoke("cancel_scan");
  return { loadDemo, refreshDemo, exitDemo, folderId, setFolderId, path, status, progress, result, error, choose, start, cancel };
}
