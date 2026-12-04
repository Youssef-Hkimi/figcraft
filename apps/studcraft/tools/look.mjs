// Look at and drive the running StudCraft app for checks, through WebView2's remote debugging.
//
// Start the app with remote debugging on:
//   $env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = "--remote-debugging-port=9333"
//   ..\..\target\release\studcraft-app.exe
// then run one or more steps in order:
//   node tools/look.mjs 9333 "tap New file" "wait 500" "shot out.png"
//
// Steps: `eval <js>` (prints the result), `shot <file.png>`, `tap <text>` (clicks the element
// whose text or aria-label is exactly <text>; `tap shift <text>`, `tap ctrl <text>`, `tap alt <text>`,
// `tap double <text>`), `click <x> <y> [double] [shift|ctrl|alt]`, `rclick <x> <y> [shift|ctrl|alt]` (a
// right-click), `drag <x1> <y1> <x2> <y2> [steps]`,
// `wheel <x> <y> <dx> <dy> [ctrl]` (a mouse wheel; with ctrl it zooms on the canvas),
// `key <Key> [shift|ctrl|alt]...`, `type <text>`, `wait <ms>`, `ax` (the accessibility tree as an
// outline), `size <width> <height>` (the page's size).
// A gesture in parts, to look at it half way: `down <x> <y> [mods]`, `moveto <x> <y> [steps] [mods]`
// (from where the pointer is, the button still held after `down`), `up [mods]`, and
// `hold <Shift|Alt|Control>` / `release <...>` (a modifier key pressed or let go on its own).

const [port = "9333", ...steps] = process.argv.slice(2)

const targets = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json()
const page = targets.find((t) => t.type === "page")
if (!page) throw new Error("no page to debug: is the app running with remote debugging on?")

const ws = new WebSocket(page.webSocketDebuggerUrl)
await new Promise((ok, fail) => {
  ws.onopen = ok
  ws.onerror = fail
})
let next = 1
const waiting = new Map()
ws.onmessage = (m) => {
  const msg = JSON.parse(m.data)
  const w = waiting.get(msg.id)
  if (!w) return
  waiting.delete(msg.id)
  if (msg.error) w.fail(new Error(JSON.stringify(msg.error)))
  else w.ok(msg.result)
}
const send = (method, params = {}) =>
  new Promise((ok, fail) => {
    const id = next++
    waiting.set(id, { ok, fail })
    ws.send(JSON.stringify({ id, method, params }))
  })

const sleep = (ms) => new Promise((r) => setTimeout(r, ms))
const MODS = { alt: 1, ctrl: 2, meta: 4, shift: 8 }
const modsOf = (words) => words.reduce((m, w) => m | (MODS[w] ?? 0), 0)

async function evaluate(expression) {
  const r = await send("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true })
  if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description ?? r.exceptionDetails.text)
  return r.result.value
}

async function mouse(type, x, y, modifiers = 0, clickCount = 1) {
  await send("Input.dispatchMouseEvent", { type, x, y, modifiers, clickCount, button: type === "mouseMoved" ? "none" : "left", buttons: type === "mousePressed" ? 1 : 0 })
}

// The pointer's place and whether its button is held, for gestures in parts.
const at = { x: 0, y: 0, down: false }
const MOD_KEYS = { Shift: [16, "ShiftLeft", 8], Alt: [18, "AltLeft", 1], Control: [17, "ControlLeft", 2] }
let heldMods = 0

async function click(x, y, modifiers = 0, count = 1) {
  await mouse("mouseMoved", x, y, modifiers)
  for (let c = 1; c <= count; c++) {
    await mouse("mousePressed", x, y, modifiers, c)
    await mouse("mouseReleased", x, y, modifiers, c)
  }
}

// The centre of the first visible element whose own text or aria-label is `text`.
async function find(text) {
  const where = await evaluate(`(() => {
    const want = ${JSON.stringify(text)}
    const all = [...document.querySelectorAll("button, a, [role], li, span, div, h1, h2, label, input")]
    const hit = all.find((e) => {
      const r = e.getBoundingClientRect()
      if (!r.width || !r.height) return false
      const own = (e.getAttribute("aria-label") ?? "").trim() === want || (e.innerText ?? "").trim() === want
      return own
    })
    if (!hit) return null
    const r = hit.getBoundingClientRect()
    return { x: r.x + r.width / 2, y: r.y + r.height / 2 }
  })()`)
  if (!where) throw new Error(`nothing shows "${text}"`)
  return where
}

const KEYS = {
  Enter: 13, Escape: 27, Tab: 9, Backspace: 8, Delete: 46, F2: 113, ArrowUp: 38, ArrowDown: 40, ArrowLeft: 37, ArrowRight: 39, " ": 32,
}
async function key(name, modifiers) {
  const vk = KEYS[name] ?? name.toUpperCase().charCodeAt(0)
  const code = name.length === 1 ? `Key${name.toUpperCase()}` : name
  const text = name.length === 1 && !(modifiers & (MODS.ctrl | MODS.alt)) ? name : undefined
  await send("Input.dispatchKeyEvent", { type: text ? "keyDown" : "rawKeyDown", key: name, code, windowsVirtualKeyCode: vk, modifiers, text })
  await send("Input.dispatchKeyEvent", { type: "keyUp", key: name, code, windowsVirtualKeyCode: vk, modifiers })
}

function outline(nodes) {
  const byId = new Map(nodes.map((n) => [n.nodeId, n]))
  const lines = []
  const walk = (n, depth) => {
    const role = n.role?.value
    const name = n.name?.value
    const shown = !n.ignored && role && role !== "generic" && role !== "none" && role !== "StaticText" && role !== "InlineTextBox"
    if (shown) {
      const props = (n.properties ?? []).filter((p) => ["selected", "expanded", "checked", "pressed", "level"].includes(p.name) && p.value?.value !== undefined).map((p) => `${p.name}=${p.value.value}`)
      lines.push(`${"  ".repeat(depth)}${role}${name ? ` "${name}"` : ""}${props.length ? ` [${props.join(" ")}]` : ""}`)
    }
    for (const c of n.childIds ?? []) {
      const child = byId.get(c)
      if (child) walk(child, shown ? depth + 1 : depth)
    }
  }
  const root = nodes.find((n) => !n.parentId)
  if (root) walk(root, 0)
  return lines.join("\n")
}

for (const step of steps) {
  const [cmd, ...rest] = step.split(" ")
  const arg = rest.join(" ")
  if (cmd === "eval") console.log(JSON.stringify(await evaluate(arg), null, 1))
  else if (cmd === "shot") {
    const { writeFile } = await import("node:fs/promises")
    const r = await send("Page.captureScreenshot", { format: "png" })
    await writeFile(arg, Buffer.from(r.data, "base64"))
    console.log(`saved ${arg}`)
  } else if (cmd === "tap") {
    const words = [...rest]
    let modifiers = 0
    let count = 1
    while (words.length > 1 && (words[0] in MODS || words[0] === "double")) {
      const w = words.shift()
      if (w === "double") count = 2
      else modifiers |= MODS[w]
    }
    const { x, y } = await find(words.join(" "))
    await click(x, y, modifiers, count)
  } else if (cmd === "click") await click(Number(rest[0]), Number(rest[1]), modsOf(rest.slice(2)), rest.includes("double") ? 2 : 1)
  else if (cmd === "rclick") {
    const [x, y] = rest.slice(0, 2).map(Number)
    const modifiers = modsOf(rest.slice(2))
    await mouse("mouseMoved", x, y, modifiers)
    await send("Input.dispatchMouseEvent", { type: "mousePressed", x, y, modifiers, clickCount: 1, button: "right", buttons: 2 })
    await send("Input.dispatchMouseEvent", { type: "mouseReleased", x, y, modifiers, clickCount: 1, button: "right", buttons: 0 })
  }
  else if (cmd === "drag") {
    const [x1, y1, x2, y2, n = "12"] = rest.map(Number)
    await mouse("mouseMoved", x1, y1)
    await mouse("mousePressed", x1, y1)
    for (let i = 1; i <= n; i++) {
      await send("Input.dispatchMouseEvent", { type: "mouseMoved", x: x1 + ((x2 - x1) * i) / n, y: y1 + ((y2 - y1) * i) / n, button: "left", buttons: 1 })
      await sleep(16)
    }
    await mouse("mouseReleased", x2, y2)
  } else if (cmd === "wheel") {
    const [x, y, dx, dy] = rest.slice(0, 4).map(Number)
    await send("Input.dispatchMouseEvent", { type: "mouseWheel", x, y, deltaX: dx, deltaY: dy, modifiers: modsOf(rest.slice(4)) })
  } else if (cmd === "key") await key(rest[0], modsOf(rest.slice(1)))
  else if (cmd === "down") {
    const [x, y] = rest.slice(0, 2).map(Number)
    const m = modsOf(rest.slice(2)) | heldMods
    await mouse("mouseMoved", x, y, m)
    await mouse("mousePressed", x, y, m)
    Object.assign(at, { x, y, down: true })
  } else if (cmd === "moveto") {
    const [x, y] = rest.slice(0, 2).map(Number)
    const n = Number.isFinite(Number(rest[2])) ? Number(rest[2]) : 12
    const m = modsOf(rest.slice(2)) | heldMods
    for (let i = 1; i <= n; i++) {
      const px = at.x + ((x - at.x) * i) / n
      const py = at.y + ((y - at.y) * i) / n
      await send("Input.dispatchMouseEvent", { type: "mouseMoved", x: px, y: py, modifiers: m, button: at.down ? "left" : "none", buttons: at.down ? 1 : 0 })
      await sleep(16)
    }
    Object.assign(at, { x, y })
  } else if (cmd === "up") {
    await mouse("mouseReleased", at.x, at.y, modsOf(rest) | heldMods)
    at.down = false
  } else if (cmd === "hold" || cmd === "release") {
    const [vk, code, bit] = MOD_KEYS[rest[0]] ?? []
    if (!vk) throw new Error(`not a modifier: ${rest[0]}`)
    heldMods = cmd === "hold" ? heldMods | bit : heldMods & ~bit
    await send("Input.dispatchKeyEvent", { type: cmd === "hold" ? "rawKeyDown" : "keyUp", key: rest[0], code, windowsVirtualKeyCode: vk, modifiers: heldMods })
  } else if (cmd === "type") await send("Input.insertText", { text: arg })
  else if (cmd === "wait") await sleep(Number(arg))
  else if (cmd === "ax") console.log(outline((await send("Accessibility.getFullAXTree")).nodes))
  else if (cmd === "size") console.log(JSON.stringify(await evaluate("({ w: innerWidth, h: innerHeight, dpr: devicePixelRatio })")))
  else throw new Error(`unknown step "${cmd}"`)
}
ws.close()
