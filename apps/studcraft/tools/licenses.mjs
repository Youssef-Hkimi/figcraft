// Third-party licence texts for the installer: the Rust crates the app is built from (its normal
// dependencies on Windows), the npm packages the interface ships, and the fonts the engine embeds,
// each with the licence text it came with. Written to `licenses/THIRD-PARTY-LICENSES.txt`, which
// the setup puts in the install's `licenses` folder beside FigCraft's own LICENSE-MIT,
// LICENSE-APACHE and NOTICE (`src-tauri/tauri.installer.conf.json`).
//
//   npm run licenses        (also the first step of `npm run installer`)
//
// It stops with an error when a package has neither a licence file nor a licence whose standard
// text it has, so nothing ships without its notice. StudCraft's and FigCraft's own crates (path
// dependencies in this repository) are covered by the repository's licence files and left out.

import { execFileSync } from "node:child_process"
import { existsSync, mkdirSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs"
import { dirname, join, relative, resolve, sep } from "node:path"
import { fileURLToPath } from "node:url"

const app = fileURLToPath(new URL("..", import.meta.url))
const repo = resolve(app, "../..")
const ui = join(app, "ui")
const out = join(app, "licenses", "THIRD-PARTY-LICENSES.txt")

// npm packages listed as dependencies that only run while building, so nothing of them ships
// (`@tailwindcss/vite` compiles the CSS), and packages credited without their dependencies (the
// `shadcn` command line copies its components' source into the app; its own tools don't ship).
const NPM_BUILD_ONLY = new Set(["@tailwindcss/vite"])
const NPM_NOT_FOLLOWED = new Set(["shadcn"])
// Fonts the engine's build leaves out (crates/text/build.rs).
const FONTS_LEFT_OUT = new Set(["Source Sans 3", "Source Serif 4"])

/** A file that holds a licence or a notice: LICENSE, LICENSE-MIT, LICENCE.md, COPYING, NOTICE, OFL.txt… */
function isLicenseFile(name) {
  return (
    /^(licen[cs]e|copying|notice|copyright|unlicense|ofl)(?:[-_.][a-z0-9-]+)*$/i.test(name) &&
    !/\.(rs|js|mjs|cjs|ts|json|toml|ya?ml|py|sh|html?)$/i.test(name)
  )
}

/** The licence files in `dir` (and in a REUSE-style `LICENSES/` folder), as [name, text]. */
function licenseFiles(dir) {
  const found = []
  let names = []
  try {
    names = readdirSync(dir)
  } catch {
    return found
  }
  for (const name of names.sort()) {
    const path = join(dir, name)
    let st
    try {
      st = statSync(path)
    } catch {
      continue
    }
    if (st.isDirectory() && /^licen[cs]es$/i.test(name)) {
      for (const inner of readdirSync(path).sort()) {
        const p = join(path, inner)
        if (statSync(p).isFile() && /\.(txt|md)$/i.test(inner)) found.push([`${name}/${inner}`, readFileSync(p, "utf8")])
      }
    } else if (st.isFile() && st.size < 256 * 1024 && isLicenseFile(name)) {
      found.push([name, readFileSync(path, "utf8")])
    }
  }
  return found
}

// Standard texts for packages that name a licence but don't include its file.
const MIT = (holders) => `MIT License

Copyright (c) ${holders}

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
`
const APACHE = readFileSync(join(repo, "LICENSE-APACHE"), "utf8")
const BSL = `Boost Software License - Version 1.0 - August 17th, 2003

Permission is hereby granted, free of charge, to any person or organization
obtaining a copy of the software and accompanying documentation covered by
this license (the "Software") to use, reproduce, display, distribute,
execute, and transmit the Software, and to prepare derivative works of the
Software, and to permit third-parties to whom the Software is furnished to
do so, all subject to the following:

The copyright notices in the Software and this entire statement, including
the above license grant, this restriction and the following disclaimer,
must be included in all copies of the Software, in whole or in part, and
all derivative works of the Software, unless such copies or derivative
works are solely in the form of machine-executable object code generated by
a source language processor.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE, TITLE AND NON-INFRINGEMENT. IN NO EVENT
SHALL THE COPYRIGHT HOLDERS OR ANYONE DISTRIBUTING THE SOFTWARE BE LIABLE
FOR ANY DAMAGES OR OTHER LIABILITY, WHETHER IN CONTRACT, TORT OR OTHERWISE,
ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
DEALINGS IN THE SOFTWARE.
`
// Licences whose text names no copyright holder, so another package's copy of the same licence is
// the same text (MIT and BSD name one, so they are never borrowed).
const SHARED_TEXT = new Set(["Apache-2.0", "BSL-1.0", "MPL-2.0"])

/** The choices of licence expression `expr` ("MIT OR Apache-2.0" → ["MIT", "Apache-2.0"]). */
const choicesOf = (expr) => (expr ?? "").split(/\s+OR\s+|\//).map((s) => s.replace(/[()]/g, "").trim())

/** A standard text for licence expression `expr` (one choice of an `OR`), or null. */
function standardText(expr, holders) {
  const choices = choicesOf(expr)
  if (choices.includes("MIT")) return [`MIT (standard text; the package names its authors: ${holders})`, MIT(holders)]
  if (choices.includes("Apache-2.0")) return ["Apache-2.0 (standard text)", APACHE]
  if (choices.includes("BSL-1.0")) return ["BSL-1.0 (standard text)", BSL]
  return null
}

const entries = [] // { kind, name, version, license, source, holders, texts: [[file, text]] }

/** Record a package with the licence files found in `dirs` (the first that has any). */
function add(kind, name, version, license, dirs, holders, source) {
  let texts = []
  for (const d of dirs) {
    texts = licenseFiles(d)
    if (texts.length) break
  }
  entries.push({ kind, name, version, license, source, holders, texts })
}

const sameSource = (a, b) => a && b && a.toLowerCase().replace(/(\.git)?\/*$/, "") === b.toLowerCase().replace(/(\.git)?\/*$/, "")

/** Give packages without a licence file a text: the files of a package from the same source
 * repository under the same licence, else the standard text of their licence, else (for a licence that names no holder)
 * another package's copy of it. What still has none is returned. */
function fillMissing() {
  const missing = []
  for (const e of entries.filter((e) => !e.texts.length)) {
    const twin = entries.find((o) => o !== e && o.texts.length && o.license === e.license && sameSource(o.source, e.source))
    if (twin) {
      e.texts = twin.texts.map(([f, t]) => [`${f} of ${twin.name}, same source repository`, t])
      continue
    }
    const std = standardText(e.license, e.holders || `the ${e.name} authors`)
    if (std) {
      e.texts = [std]
      continue
    }
    const shared = choicesOf(e.license).find((c) => SHARED_TEXT.has(c))
    const copy = shared && entries.find((o) => o.texts.length === 1 && o.license === shared)
    if (copy) e.texts = [[`${shared} (the same text, from ${copy.name})`, copy.texts[0][1]]]
    else missing.push(`${e.kind} ${e.name} ${e.version ?? ""} (${e.license ?? "no licence named"})`)
  }
  return missing
}

// --- Rust crates: the app's normal dependencies on Windows, walked from studcraft-app. ---------
const meta = JSON.parse(
  execFileSync(
    "cargo",
    ["metadata", "--format-version", "1", "--locked", "--manifest-path", join(app, "Cargo.toml"), "--filter-platform", "x86_64-pc-windows-msvc"],
    { encoding: "utf8", maxBuffer: 1024 * 1024 * 1024 },
  ),
)
const packages = new Map(meta.packages.map((p) => [p.id, p]))
const nodes = new Map(meta.resolve.nodes.map((n) => [n.id, n]))
const root = meta.packages.find((p) => p.name === "studcraft-app")
if (!root) throw new Error("cargo metadata has no studcraft-app package")
const seen = new Set([root.id])
const queue = [root.id]
while (queue.length) {
  const node = nodes.get(queue.shift())
  for (const dep of node?.deps ?? []) {
    // Build scripts' and tests' dependencies don't ship.
    if (!dep.dep_kinds.some((k) => k.kind === null) || seen.has(dep.pkg)) continue
    seen.add(dep.pkg)
    queue.push(dep.pkg)
  }
}
let crates = 0
for (const id of [...seen].sort()) {
  const p = packages.get(id)
  if (!p || p.source === null) continue // this repository's own crates
  const dir = dirname(p.manifest_path)
  const dirs = [dir]
  if (p.license_file) dirs.unshift(dirname(resolve(dir, p.license_file)))
  // A crate in a git checkout (craft-libs) keeps its licence at the checkout's root.
  const at = dir.split(sep)
  const checkouts = at.lastIndexOf("checkouts")
  if (p.source.startsWith("git+") && checkouts > 0) {
    for (let d = dirname(dir); d.split(sep).length >= checkouts + 3; d = dirname(d)) dirs.push(d)
  }
  add("Rust crate", p.name, p.version, p.license, dirs, (p.authors ?? []).join(", "), p.repository)
  crates++
}

// --- npm packages: the interface's dependencies and theirs, as Node finds them. -----------------
const uiPackage = JSON.parse(readFileSync(join(ui, "package.json"), "utf8"))
/** Where Node finds package `name` required from `from` (a package folder). */
function findPackage(name, from) {
  for (let d = from; d.startsWith(ui); d = dirname(d)) {
    const p = join(d, "node_modules", name)
    if (existsSync(join(p, "package.json"))) return p
    if (d === ui) break
  }
  return null
}
const npmSeen = new Map()
const npmQueue = Object.keys(uiPackage.dependencies ?? {})
  .filter((n) => !NPM_BUILD_ONLY.has(n))
  .map((n) => [n, ui])
while (npmQueue.length) {
  const [name, from] = npmQueue.shift()
  const dir = findPackage(name, from)
  if (!dir) throw new Error(`npm package ${name} is not installed: run npm install in apps/studcraft/ui`)
  if (npmSeen.has(dir)) continue
  const pkg = JSON.parse(readFileSync(join(dir, "package.json"), "utf8"))
  npmSeen.set(dir, pkg)
  if (NPM_NOT_FOLLOWED.has(name)) continue
  for (const dep of Object.keys(pkg.dependencies ?? {})) npmQueue.push([dep, dir])
}
for (const [dir, pkg] of [...npmSeen].sort((a, b) => a[1].name.localeCompare(b[1].name))) {
  const license = typeof pkg.license === "string" ? pkg.license : pkg.license?.type
  const author = typeof pkg.author === "string" ? pkg.author : pkg.author?.name
  const repository = typeof pkg.repository === "string" ? pkg.repository : pkg.repository?.url
  add("npm package", pkg.name, pkg.version, license, [dir], author, repository?.replace(/^git\+/, ""))
}

// --- Fonts the engine embeds from craft-fonts (its manifests, as crates/text/build.rs reads them).
const fontsDir = process.env.CRAFT_FONTS_DIR ? resolve(repo, process.env.CRAFT_FONTS_DIR) : resolve(repo, "../craft-fonts")
const families = new Map() // licence folder → family names
const missing = fillMissing()
let fontNote = ""
if (existsSync(fontsDir)) {
  for (const manifest of ["fonts/latin-manifest.txt", "fonts/manifest.txt"]) {
    const path = join(fontsDir, manifest)
    if (!existsSync(path)) continue
    for (const line of readFileSync(path, "utf8").split(/\r?\n/).map((l) => l.trim())) {
      if (!line || line.startsWith("#")) continue
      const [family, , file, scripts = ""] = line.split(" | ").map((s) => s.trim())
      if (!file || FONTS_LEFT_OUT.has(family) || (scripts.includes("Hans") && !process.env.FIGCRAFT_EMBED_CJK)) continue
      // The nearest folder above the font file with a licence file.
      let d = dirname(join(fontsDir, file))
      while (d.startsWith(fontsDir) && !licenseFiles(d).length && d !== fontsDir) d = dirname(d)
      const key = licenseFiles(d).length ? d : ""
      if (!families.has(key)) families.set(key, new Set())
      families.get(key).add(family)
    }
  }
  for (const [d, names] of [...families].sort((a, b) => a[0].localeCompare(b[0]))) {
    const list = [...names].sort().join(", ")
    if (!d) missing.push(`fonts ${list} (no licence file found in craft-fonts)`)
    else entries.push({ kind: "Font", name: list, version: null, license: relative(fontsDir, d) || ".", texts: licenseFiles(d) })
  }
} else {
  fontNote = "No fonts are embedded in this build (craft-fonts was not found)."
}

if (missing.length) {
  console.error(`No licence text for:\n  ${missing.join("\n  ")}`)
  process.exit(1)
}

// --- Write: one block per distinct licence text, naming everything it applies to. ---------------
const norm = (s) => s.replace(/\s+/g, " ").trim()
const blocks = new Map() // normalised text → { text, file, users }
for (const e of entries) {
  // MPL-2.0 asks to tell people where the source is; every package gets its source when known.
  const where = e.source ? `, source: ${e.source}` : ""
  const who = e.kind === "Font" ? `Font: ${e.name}` : `${e.kind} ${e.name} ${e.version}${e.license ? ` (${e.license})` : ""}${where}`
  for (const [file, text] of e.texts) {
    const key = norm(text)
    if (!blocks.has(key)) blocks.set(key, { text: text.replace(/\r\n/g, "\n").trimEnd(), file, users: [] })
    blocks.get(key).users.push(who)
  }
}
const rule = "-".repeat(80)
const fontCount = [...families.values()].reduce((n, s) => n + s.size, 0)
let text = `StudCraft: third-party licences

StudCraft includes the open-source software and fonts listed below. Each section names what it
applies to, then the licence text that came with it. StudCraft's own licence and the notices of
the design engine it is built on are in LICENSE-MIT, LICENSE-APACHE and NOTICE in this folder.

${crates} Rust crates, ${npmSeen.size} npm packages, ${fontCount} font families. ${fontNote}
`
const sorted = [...blocks.values()].sort((a, b) => a.users[0].localeCompare(b.users[0]))
for (const b of sorted) {
  text += `\n${rule}\nApplies to:\n${b.users.map((u) => `  ${u}`).join("\n")}\nText (${b.file}):\n${rule}\n\n${b.text}\n`
}
mkdirSync(dirname(out), { recursive: true })
writeFileSync(out, text.replace(/\n/g, "\r\n"))
console.log(
  `Wrote ${relative(app, out)}: ${crates} Rust crates, ${npmSeen.size} npm packages, ${fontCount} font families, ${blocks.size} licence texts, ${Math.round(text.length / 1024)} KB`,
)
