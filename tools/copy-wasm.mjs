// Copy the built WebAssembly core into the app (part of `pnpm build:wasm`). A script rather than
// `mkdir -p && cp`, which the Windows command prompt does not understand.
import { copyFileSync, mkdirSync } from "node:fs";

mkdirSync("apps/desktop/src/wasm", { recursive: true });
copyFileSync("target/wasm32-unknown-unknown/release/cardsmith_wasm.wasm", "apps/desktop/src/wasm/cardsmith.wasm");
