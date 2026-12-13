export const pages = [
  { id: "overview", name: "Overview", needsScan: false, empty: "See what's taking up space." },
  { id: "scan", name: "Scan location", needsScan: false, empty: "" },
  { id: "map", name: "Storage map", needsScan: true, empty: "Scan a folder to see its storage map." },
  { id: "explorer", name: "File explorer", needsScan: true, empty: "Scan a folder to browse its files." },
  { id: "largest", name: "Largest items", needsScan: true, empty: "Scan a folder to find its largest items." },
  { id: "duplicates", name: "Duplicates", needsScan: true, empty: "Scan a folder to check for identical files." },
  { id: "junk", name: "Dev leftovers", needsScan: true, empty: "Scan a folder to look for development leftovers." },
  { id: "cleanup", name: "Cleanup review", needsScan: true, empty: "No files selected for review." },
  { id: "history", name: "Scan history", needsScan: false, empty: "No scans yet." },
  { id: "settings", name: "Settings", needsScan: false, empty: "Preferences are not built yet." },
] as const;

export type PageId = (typeof pages)[number]["id"];
