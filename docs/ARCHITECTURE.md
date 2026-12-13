# Architecture

Tauri 2 shell, React and TypeScript interface, Rust backend. The Rust side keeps the scanned tree in memory and the interface asks for small pieces of it (one folder, one page of results), so large scans do not flood the UI.

Rust modules in `src-tauri/src`: `scanner` (walk and sizes), `analyzer` (categories, largest items), `browse` (one folder level), `search` (filters and sorting), `duplicates` (size grouping, BLAKE3 hashing, hard link handling), `cleanup` (validation and the last copy guard), `junk` (development leftovers), `export`, `persist` (JSON history and settings), `demo` (synthetic sample data). `main.rs` wires them to Tauri commands.

The demo runs the same commands on a synthetic tree. Duplicate groups in the demo use predefined content keys instead of hashing, and cleanup is simulated.
