// The keyboard while a text is typed in (FigCraft's canvas while `text_edit` is on): a hidden text
// box at the caret takes the keys, so the system's IME and dead keys work and the IME's window opens
// at the caret. Typed characters go to the bridge as text, an IME composition as it goes and when
// committed; every other key goes to the bridge's keys, which hand them to the editor
// (studcraft-bridge `text_edit/`). Nothing is decided here.

import { useEffect, useRef, type RefObject } from "react"

import type { Keys, TextOverlay } from "@/bridge"
import type { Loop } from "@/app/loop"

const MODIFIERS = new Set(["Shift", "Alt", "Control", "Meta", "AltGraph", "CapsLock"])
/** Keys the system is still composing with (a dead key's accent, the IME's own). */
const COMPOSING = new Set(["Dead", "Process", "Unidentified"])

const keysOf = (e: React.KeyboardEvent): Keys => ({ shift: e.shiftKey, alt: e.altKey, ctrl: e.ctrlKey, meta: e.metaKey })

/** A key that types its character (one character, no shortcut modifier; AltGr types too). */
function types(e: React.KeyboardEvent): boolean {
  if ([...e.key].length !== 1) return false
  return (!e.ctrlKey && !e.altKey && !e.metaKey) || e.getModifierState("AltGraph")
}

interface Props {
  loop: Loop
  /** The text being typed in (`null`: none). */
  text: TextOverlay | null
  /** The canvas, which has the keyboard otherwise. */
  canvas: RefObject<HTMLDivElement | null>
}

export function TextInput({ loop, text, canvas }: Props) {
  const box = useRef<HTMLTextAreaElement>(null)
  const editing = text !== null
  /** Typing is on, for the event handlers. */
  const live = useRef(editing)

  // Typing starts: the box takes the keyboard from the canvas. It ends: the canvas gets it back.
  useEffect(() => {
    live.current = editing
    const t = box.current
    if (!t) return
    const a = document.activeElement
    if (editing && (a === canvas.current || a === document.body || a === null)) t.focus({ preventScroll: true })
    if (!editing && a === t) canvas.current?.focus({ preventScroll: true })
  }, [editing, canvas])

  // A press on the canvas while typing (which focuses the canvas) leaves the keyboard here.
  useEffect(() => {
    const c = canvas.current
    if (!c) return
    const take = () => {
      if (live.current) box.current?.focus({ preventScroll: true })
    }
    c.addEventListener("focus", take)
    return () => c.removeEventListener("focus", take)
  }, [canvas])

  const [top, bottom] = text?.caret ?? [
    [0, 0],
    [0, 16],
  ]
  const height = Math.max(8, bottom[1] - top[1])

  return (
    <textarea
      ref={box}
      tabIndex={editing ? 0 : -1}
      aria-hidden={!editing}
      aria-label={text ? `Typing in ${text.name}` : undefined}
      autoComplete="off"
      autoCorrect="off"
      autoCapitalize="off"
      spellCheck={false}
      rows={1}
      className="pointer-events-none absolute w-px resize-none overflow-hidden border-0 bg-transparent p-0 text-transparent caret-transparent opacity-0 outline-none"
      style={{ left: top[0], top: top[1], height, fontSize: height * 0.8, lineHeight: `${height}px` }}
      onKeyDown={(e) => {
        // The canvas's keys aren't the editor's.
        e.stopPropagation()
        if (!live.current) return
        // The IME's own keys (Enter picks a candidate, Escape cancels), a dead key's accent.
        if (e.nativeEvent.isComposing || COMPOSING.has(e.key) || MODIFIERS.has(e.key)) return
        // A character comes as typed text.
        if (types(e)) return
        if (!e.key.startsWith("F")) e.preventDefault()
        loop.push({ t: "key", key: e.key, code: e.code, keys: keysOf(e), repeat: e.repeat })
      }}
      onKeyUp={(e) => e.stopPropagation()}
      onInput={(e) => {
        const t = e.currentTarget
        // While composing, the box holds the composition: it shows at the caret as it goes.
        if ((e.nativeEvent as InputEvent).isComposing) {
          loop.push({ t: "preedit", text: t.value, cursor: t.selectionStart })
          return
        }
        const typed = t.value
        t.value = ""
        if (typed && live.current) loop.push({ t: "text", text: typed })
      }}
      onCompositionEnd={(e) => {
        e.currentTarget.value = ""
        loop.push({ t: "commit", text: e.data })
      }}
    />
  )
}
