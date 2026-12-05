// Builds StudCraft's built-in icon library from a folder of icon packs (folders and zips):
//
//   node tools/icon-library.mjs <packs folder> [out folder, default ../../icon-library]
//
// - A pack can be a folder, a zip, or both: zips are unpacked to a temporary folder, a zip and a
//   folder holding the same icons are one pack, and the copy with more (then larger) icons is used.
// - Mac junk (`._*`, `.DS_Store`, `__MACOSX`), licence and readme files and anything that isn't SVG
//   or PNG are skipped; an icon found twice (same bytes) is kept once.
// - One file per icon: the SVG when there is one, otherwise the largest PNG (size folders such as
//   `256px`, `PNG_4x` or `Double` are versions of the same icon).
// - Writes `<out>/<pack>/<icon>.svg|png` and `<out>/catalog.json` (id, name, pack, category, tags,
//   size, format per icon), which the engine searches (`studcraft.icons.search`).

import { createHash } from "node:crypto"
import { execFileSync } from "node:child_process"
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs"
import { tmpdir } from "node:os"
import { basename, dirname, extname, join, relative, resolve, sep } from "node:path"
import { fileURLToPath } from "node:url"

/** Display name and category of the packs StudCraft ships, by the source folder or zip name. */
export const PACKS = {
  "free icon pack v3.1 (basic)": { id: "game-icons", name: "Game Icons", category: "General" },
  "free icon pack": { id: "outlined-game-icons", name: "Outlined Game Icons", category: "General" },
  "free icon pack zxgly icons (v3)": { id: "outlined-game-icons", name: "Outlined Game Icons", category: "General" },
  "20free_icons": { id: "food-icons", name: "Food Icons", category: "General" },
  currency_icons_512_png: { id: "coins-and-money", name: "Coins and Money", category: "Currency" },
  currency_icons_140_png: { id: "coins-and-money", name: "Coins and Money", category: "Currency" },
  "game_cursor-pack": { id: "game-cursors", name: "Game Cursors", category: "Cursors" },
  "gamecursor-pack": { id: "game-cursors", name: "Game Cursors", category: "Cursors" },
  "vector-keyboard-controls": { id: "keyboard-and-mouse", name: "Keyboard and Mouse", category: "Keyboard and controls" },
}
export const CATEGORIES = ["General", "Currency", "Cursors", "Keyboard and controls"]

/** Folder names that only say which size or format a file is (not part of the icon's identity). */
const FORMAT_FOLDER = /^(svg|png|png_?\d+x|vector|\d+(px|w)|default|double|@?\d+x)$/i
/** Words that say nothing about the icon. */
const STOP = new Set(["icon", "icons", "iocn", "png", "svg", "px", "the", "and", "of", "old", "copy", "1st", "2nd", "3rd", "4th", "img", "image"])

/** A file to skip: Mac junk, licences, readmes, links. */
export function isJunk(path) {
  const parts = path.split(/[\\/]/)
  const name = parts[parts.length - 1]
  if (parts.some((p) => p === "__MACOSX") || name.startsWith("._") || name === ".DS_Store") return true
  if (/licen[cs]e|readme|copying/i.test(name)) return true
  // A picture of the whole pack, not an icon.
  if (/(^|[\s_-])(thumbnail|preview|cover)\.(png|svg)$/i.test(name)) return true
  return !/\.(svg|png)$/i.test(name)
}

/** A file name without its extension and its size or copy marks: "Coin 2nd 256px.png" → "Coin 2nd". */
export function stemOf(file) {
  let s = basename(file, extname(file)).trim()
  s = s.replace(/[\s_-]*(\d+px|\d+x|@\dx)$/i, "").trim()
  s = s.replace(/\s+copy(\s*\d+)?$/i, "").trim()
  return s
}

/** Words of a name: "SafeCoins_Blue_GoldIcon" → ["Safe", "Coins", "Blue", "Gold", "Icon"]. */
export function wordsOf(text) {
  return text
    .replace(/([a-z])([A-Z])/g, "$1 $2")
    .replace(/([A-Za-z])(\d)/g, "$1 $2")
    .replace(/(\d)(?!(st|nd|rd|th)\b)([A-Za-z]{2,})/g, "$1 $3")
    .split(/[\s_\-.()[\]]+/)
    .filter(Boolean)
}

/** An icon's display name: words title-cased, without "Icon": "coin_gold_01" → "Coin Gold 01". */
export function nameOf(stem) {
  const words = wordsOf(stem).filter((w) => !/^(icon|icons|iocn)$/i.test(w))
  return words.map((w) => w.charAt(0).toUpperCase() + w.slice(1)).join(" ") || stem
}

/** Search words for an icon, from its file name and folders: "coin_gold_01" → ["coin", "gold"]. */
export function tagsOf(stem, folders = [], { keepNumbers = false } = {}) {
  const tags = []
  for (const w of [...wordsOf(stem), ...folders.flatMap(wordsOf)]) {
    const t = w.toLowerCase()
    if (STOP.has(t) || (!keepNumbers && /^\d+$/.test(t))) continue
    if (!tags.includes(t)) tags.push(t)
  }
  return tags
}

/** Which icon a file is a version of: its folders (without size and format folders) and its stem. */
export function groupKey(rel) {
  const parts = rel.split(/[\\/]/)
  const folders = parts.slice(0, -1).filter((p) => !FORMAT_FOLDER.test(p))
  return [...folders, stemOf(parts[parts.length - 1]).toLowerCase()].join("/")
}

/** A PNG's width and height from its header; SVG: from width/height or the viewBox. */
export function sizeOf(bytes, format) {
  if (format === "png") {
    if (bytes.length < 24 || bytes.toString("ascii", 12, 16) !== "IHDR") return null
    return { w: bytes.readUInt32BE(16), h: bytes.readUInt32BE(20) }
  }
  const head = bytes.toString("utf8", 0, Math.min(bytes.length, 4000))
  const tag = head.match(/<svg[^>]*>/i)?.[0] ?? ""
  const num = (a) => {
    const m = tag.match(new RegExp(`\\s${a}="\\s*([\\d.]+)(px)?\\s*"`, "i"))
    return m ? Math.round(Number(m[1])) : null
  }
  let w = num("width")
  let h = num("height")
  const vb = tag.match(/viewBox="\s*[-\d.]+[\s,]+[-\d.]+[\s,]+([\d.]+)[\s,]+([\d.]+)\s*"/i)
  if ((!w || !h) && vb) [w, h] = [Math.round(Number(vb[1])), Math.round(Number(vb[2]))]
  return w && h ? { w, h } : null
}

/** The best file of an icon's versions: an SVG, otherwise the largest PNG. */
export function pickBest(files) {
  const score = (f) => (f.format === "svg" ? [1, f.bytes.length] : [0, (f.size?.w ?? 0) * (f.size?.h ?? 0)])
  return [...files].sort((a, b) => {
    const [x, y] = [score(a), score(b)]
    return y[0] - x[0] || y[1] - x[1] || a.rel.localeCompare(b.rel)
  })[0]
}

export function slugOf(text) {
  return text
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-|-$/g, "")
}

function walk(dir, out = []) {
  for (const e of readdirSync(dir, { withFileTypes: true })) {
    const p = join(dir, e.name)
    if (e.isDirectory()) walk(p, out)
    else out.push(p)
  }
  return out
}

/** The icons of one copy of a pack (a folder): one best file per icon. */
export function readCopy(dir) {
  const groups = new Map()
  for (const path of walk(dir)) {
    const rel = relative(dir, path).split(sep).join("/")
    if (isJunk(rel)) continue
    const format = extname(path).slice(1).toLowerCase()
    const bytes = readFileSync(path)
    const key = groupKey(rel)
    if (!groups.has(key)) groups.set(key, [])
    groups.get(key).push({ rel, format, bytes, size: sizeOf(bytes, format) })
  }
  return [...groups.values()].map(pickBest)
}

/** A pack whose zip just wraps one folder: that folder; otherwise the folder itself. */
function contentRoot(dir) {
  const inside = readdirSync(dir, { withFileTypes: true }).filter((e) => e.name !== "__MACOSX" && !e.name.startsWith("."))
  return inside.length === 1 && inside[0].isDirectory() ? join(dir, inside[0].name) : dir
}

function unzip(zip, into) {
  mkdirSync(into, { recursive: true })
  const tar = process.platform === "win32" ? join(process.env.SystemRoot ?? "C:\\Windows", "System32", "tar.exe") : "tar"
  execFileSync(tar, ["-xf", zip, "-C", into], { stdio: "ignore" })
  return contentRoot(into)
}

/** Same pack: most of one copy's icon names are in the other. */
function samePack(a, b) {
  const names = (icons) => new Set(icons.map((i) => stemOf(i.rel).toLowerCase()))
  const [x, y] = [names(a), names(b)]
  const shared = [...x].filter((n) => y.has(n)).length
  return shared >= 0.5 * Math.min(x.size, y.size)
}

/** Better copy: more icons, then more pixels (SVGs count as large). */
function better(a, b) {
  const pixels = (icons) => icons.reduce((s, i) => s + (i.format === "svg" ? 1e7 : (i.size?.w ?? 0) * (i.size?.h ?? 0)), 0)
  if (a.length !== b.length) return a.length > b.length ? a : b
  const [x, y] = [pixels(a), pixels(b)]
  return x !== y ? (x > y ? a : b) : a.fromFolder ? a : b
}

export function build(source, out) {
  const temp = mkdtempSync(join(tmpdir(), "studcraft-icons-"))
  const report = []
  try {
    // Every copy (folder or unpacked zip), read.
    const copies = []
    for (const e of readdirSync(source, { withFileTypes: true })) {
      if (e.name.startsWith(".") || e.name === "__MACOSX") continue
      const src = join(source, e.name)
      const label = e.isDirectory() ? e.name : basename(e.name, extname(e.name))
      if (e.isDirectory()) copies.push({ label, from: e.name, icons: Object.assign(readCopy(src), { fromFolder: true }) })
      else if (/\.zip$/i.test(e.name)) copies.push({ label, from: e.name, icons: readCopy(unzip(src, join(temp, slugOf(label)))) })
    }
    // Copies of the same pack become one: the better copy is used.
    const packs = []
    for (const c of copies.filter((c) => c.icons.length > 0)) {
      const twin = packs.find((p) => samePack(p.icons, c.icons))
      if (!twin) packs.push({ ...c, others: [] })
      else {
        const keep = better(twin.icons, c.icons) === c.icons ? c : twin
        const drop = keep === c ? twin : c
        Object.assign(twin, { label: keep.label, from: keep.from, icons: keep.icons, others: [...twin.others, drop.from] })
      }
    }

    rmSync(out, { recursive: true, force: true })
    mkdirSync(out, { recursive: true })
    const seen = new Set()
    const catalog = { version: 1, name: "StudCraft built-in", packs: [], icons: [] }
    for (const p of packs) {
      const meta = PACKS[p.label.toLowerCase()] ?? PACKS[basename(p.from, extname(p.from)).toLowerCase()] ?? { id: slugOf(p.label), name: nameOf(p.label), category: "General" }
      const names = new Set()
      let count = 0
      let skipped = 0
      for (const icon of [...p.icons].sort((a, b) => a.rel.localeCompare(b.rel))) {
        const hash = createHash("sha1").update(icon.bytes).digest("hex")
        if (seen.has(hash)) {
          skipped++
          continue
        }
        seen.add(hash)
        const parts = icon.rel.split("/")
        const folders = parts.slice(0, -1).filter((f) => !FORMAT_FOLDER.test(f))
        const stem = stemOf(parts[parts.length - 1])
        let name = nameOf(stem)
        // Two icons with one name (an Outline and a Basic version): the folder tells them apart.
        for (const f of [...folders].reverse()) {
          if (!names.has(name.toLowerCase())) break
          name = `${name} ${nameOf(f)}`
        }
        for (let n = 2; names.has(name.toLowerCase()); n++) name = `${nameOf(stem)} ${n}`
        names.add(name.toLowerCase())
        const id = `${meta.id}/${slugOf(name)}`
        mkdirSync(join(out, meta.id), { recursive: true })
        writeFileSync(join(out, `${id}.${icon.format}`), icon.bytes)
        const tags = tagsOf(stem, folders, { keepNumbers: meta.category === "Keyboard and controls" })
        const size = icon.size ? `${icon.size.w}x${icon.size.h}` : null
        catalog.icons.push({ id, name, pack: meta.name, category: meta.category, tags, size, format: icon.format })
        count++
      }
      catalog.packs.push({ id: meta.id, name: meta.name, category: meta.category, count })
      report.push({ pack: meta.name, category: meta.category, from: p.from, notUsed: p.others, icons: count, duplicates: skipped })
    }
    writeFileSync(join(out, "catalog.json"), JSON.stringify(catalog))
    return { report, catalog }
  } finally {
    rmSync(temp, { recursive: true, force: true })
  }
}

function folderBytes(dir) {
  return walk(dir).reduce((s, f) => s + statSync(f).size, 0)
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const [source, outArg] = process.argv.slice(2)
  if (!source || !existsSync(source)) {
    console.error("usage: node tools/icon-library.mjs <packs folder> [out folder]")
    process.exit(1)
  }
  const out = resolve(outArg ?? join(dirname(fileURLToPath(import.meta.url)), "..", "..", "..", "icon-library"))
  const { report, catalog } = build(source, out)
  for (const r of report) console.log(`${r.pack} (${r.category}): ${r.icons} icons from ${r.from}${r.notUsed.length ? `, not used: ${r.notUsed.join(", ")}` : ""}${r.duplicates ? `, ${r.duplicates} duplicates skipped` : ""}`)
  const formats = catalog.icons.reduce((m, i) => ({ ...m, [i.format]: (m[i.format] ?? 0) + 1 }), {})
  console.log(`Total: ${catalog.icons.length} icons (${Object.entries(formats).map(([k, v]) => `${v} ${k}`).join(", ")}), ${(folderBytes(out) / 1048576).toFixed(1)} MB in ${out}`)
}
