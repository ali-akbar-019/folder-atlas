import { useState } from "react";
import type { Item } from "./useScan";

export type Picked = Item & { id: number };

/** Files chosen for cleanup review. Cleared automatically when a new scan replaces the old one. */
export function useSelection(scannedAt?: number) {
  const [state, setState] = useState<{ at?: number; items: Picked[] }>({ items: [] });
  const items = state.at === scannedAt ? state.items : [];
  const set = (next: Picked[]) => setState({ at: scannedAt, items: next });
  return {
    items,
    has: (id: number) => items.some((i) => i.id === id),
    add: (p: Picked) => { if (!items.some((i) => i.id === p.id)) set([...items, p]); },
    remove: (id: number) => set(items.filter((i) => i.id !== id)),
    removeMany: (ids: number[]) => set(items.filter((i) => !ids.includes(i.id))),
  };
}
