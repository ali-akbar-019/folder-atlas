import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { Item } from "./useScan";

type Report = { groups: { size: number; files: (Item & { id: number })[] }[]; totalGroups: number; savings: number; skipped: number };

export function useDuplicates(scannedAt?: number) {
  const [running, setRunning] = useState(false);
  const [progress, setProgress] = useState<[number, number]>();
  const [state, setState] = useState<{ scannedAt?: number; report?: Report; message?: string }>({});

  useEffect(() => {
    const unlisten = listen<[number, number]>("hash-progress", (e) => setProgress(e.payload));
    return () => { void unlisten.then((stop) => stop()); };
  }, []);

  async function start() {
    setRunning(true); setProgress(undefined); setState({});
    try {
      const report = await invoke<Report | null>("find_duplicates");
      setState(report ? { scannedAt, report } : { scannedAt, message: "Duplicate check cancelled." });
    } catch (e) {
      setState({ scannedAt, message: String(e) });
    }
    setRunning(false);
  }

  // Results from an older scan are never shown.
  const current = state.scannedAt === scannedAt ? state : {};
  return { running, progress, ...current, start, cancel: () => invoke("cancel_duplicates") };
}
