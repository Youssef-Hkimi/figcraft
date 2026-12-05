// Tests for the built-in icon library builder: `node --test tools/icon-library.test.mjs`.

import assert from "node:assert/strict"
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs"
import { tmpdir } from "node:os"
import { join } from "node:path"
import { test } from "node:test"

import { build, groupKey, isJunk, nameOf, pickBest, sizeOf, stemOf, tagsOf } from "./icon-library.mjs"

/** A PNG header that says `w` × `h` (enough for the size reader). */
function png(w, h, extra = 0) {
  const b = Buffer.alloc(24 + extra)
  Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]).copy(b)
  b.write("IHDR", 12, "ascii")
  b.writeUInt32BE(w, 16)
  b.writeUInt32BE(h, 20)
  return b
}

test("tags come from the file name, cleaned up", () => {
  assert.deepEqual(tagsOf("coin_gold_01"), ["coin", "gold"])
  assert.deepEqual(tagsOf("SafeCoins_Blue_GoldIcon", ["GoldCoins"]), ["safe", "coins", "blue", "gold"])
  assert.deepEqual(tagsOf("Golden Coin 1st Outline"), ["golden", "coin", "outline"])
  assert.deepEqual(tagsOf("f6_noOutline", ["Keyboard Keys"], { keepNumbers: true }), ["f", "6", "no", "outline", "keyboard", "keys"])
})

test("names drop sizes, copies and the word icon", () => {
  assert.equal(stemOf("Golden Key Outline 256px .png"), "Golden Key Outline")
  assert.equal(stemOf("q_black_4x.png"), "q_black")
  assert.equal(stemOf("Fish_Icon copy.png"), "Fish_Icon")
  assert.equal(nameOf("Fish_Icon"), "Fish")
  assert.equal(nameOf("Banana 2nd"), "Banana 2nd")
  assert.equal(nameOf("LeftClick-Blue"), "Left Click Blue")
})

test("junk, licences and pack pictures are skipped", () => {
  for (const f of ["._coin.png", "a/.DS_Store", "__MACOSX/a/coin.png", "LICENSE.txt", "License.png", "readme.md", "Visit site.url", "Free Pack Thumbnail.png"]) {
    assert.ok(isJunk(f), f)
  }
  assert.ok(!isJunk("Currency/Coin/256px/Coin.png"))
})

test("size folders are versions of one icon; SVG first, else the largest PNG", () => {
  assert.equal(groupKey("UI/Close/256px/Close 256px.png"), groupKey("UI/Close/64px/Close 64px.png"))
  assert.equal(groupKey("Keys/Black/SVG/q_black.svg"), groupKey("Keys/Black/PNG_4x/q_black_4x.png"))
  assert.notEqual(groupKey("Basic/hand.svg"), groupKey("Outline/hand.svg"))
  const small = { rel: "a/64px/x.png", format: "png", bytes: png(64, 64), size: { w: 64, h: 64 } }
  const big = { rel: "a/256px/x.png", format: "png", bytes: png(256, 256), size: { w: 256, h: 256 } }
  const svg = { rel: "a/x.svg", format: "svg", bytes: Buffer.from("<svg/>"), size: null }
  assert.equal(pickBest([small, big]), big)
  assert.equal(pickBest([small, svg, big]), svg)
  assert.deepEqual(sizeOf(png(512, 256), "png"), { w: 512, h: 256 })
  assert.deepEqual(sizeOf(Buffer.from('<svg viewBox="0 0 55 40">'), "svg"), { w: 55, h: 40 })
})

test("a pack folder becomes the library: one copy per icon, duplicates once, a catalog", () => {
  const dir = mkdtempSync(join(tmpdir(), "studcraft-lib-test-"))
  try {
    const src = join(dir, "packs")
    const pack = join(src, "Currency_Icons_512_PNG", "GoldCoins")
    mkdirSync(join(pack, "small"), { recursive: true })
    writeFileSync(join(pack, "coin_gold_01.png"), png(512, 512, 1))
    writeFileSync(join(pack, "coin_gold_01 copy.png"), png(512, 512, 1))
    writeFileSync(join(pack, "bag_gold.png"), png(512, 512, 2))
    writeFileSync(join(pack, "._bag_gold.png"), "junk")
    writeFileSync(join(pack, "LICENSE.txt"), "licence")
    const out = join(dir, "out")
    const { catalog } = build(src, out)
    assert.deepEqual(catalog.packs, [{ id: "coins-and-money", name: "Coins and Money", category: "Currency", count: 2 }])
    const coin = catalog.icons.find((i) => i.name === "Coin Gold 01")
    assert.deepEqual(coin, { id: "coins-and-money/coin-gold-01", name: "Coin Gold 01", pack: "Coins and Money", category: "Currency", tags: ["coin", "gold", "coins"], size: "512x512", format: "png" })
    assert.deepEqual(readFileSync(join(out, "coins-and-money", "coin-gold-01.png")), png(512, 512, 1))
    assert.deepEqual(JSON.parse(readFileSync(join(out, "catalog.json"), "utf8")), catalog)
  } finally {
    rmSync(dir, { recursive: true, force: true })
  }
})
