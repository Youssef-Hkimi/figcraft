// Makes the Windows app icon (src-tauri/icons) from the dark logo tile with Tauri's own icon maker,
// keeping only the files the app uses. Run from apps/studcraft: `node brand/make-icons.mjs`.

import { execFileSync } from "node:child_process"
import { copyFileSync, mkdtempSync, rmSync } from "node:fs"
import { tmpdir } from "node:os"
import { join } from "node:path"

const out = mkdtempSync(join(tmpdir(), "studcraft-icons-"))
try {
  execFileSync("npx", ["tauri", "icon", "brand/studcraft-logo-dark.svg", "-o", out], { stdio: "inherit", shell: true })
  for (const f of ["icon.ico", "icon.png", "32x32.png", "128x128.png"]) copyFileSync(join(out, f), join("src-tauri", "icons", f))
  console.log("icons updated")
} finally {
  rmSync(out, { recursive: true, force: true })
}
