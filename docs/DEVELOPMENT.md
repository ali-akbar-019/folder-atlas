# Development

Needs Node.js 20+, Rust (stable) and the [Tauri prerequisites](https://tauri.app/start/prerequisites/).

```
npm install
npm run tauri dev     # desktop app (do not use npm run dev, it opens a plain web page)
npm run build         # typecheck and build the interface
cd src-tauri && cargo test
```

Release builds run from GitHub Actions when you push a tag like `v0.1.0`.
