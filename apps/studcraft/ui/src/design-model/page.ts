// What the page's sections show with nothing selected: studcraft-bridge `design/page.rs`.

import type { PaintView } from "./paints"

export interface PageProfile {
  id: string
  label: string
  srgb: boolean
}

/** One style's row. */
export interface PageStyleRow {
  id: string
  /** The last part of its name. */
  name: string
  /** Its whole name and description. */
  tip: string
  /** "text", "paint", "effect" or "grid". */
  kind: string
  /** A colour style's swatch, as CSS (null: an image or pattern). */
  swatch: string | null
  /** A text style's size and line height ("32/Auto"). */
  meta: string | null
}

export interface PageStyleFolder {
  /** Empty: styles in no folder. */
  name: string
  styles: PageStyleRow[]
}

export interface PageStyleGroup {
  title: string
  folders: PageStyleFolder[]
}

export interface Page {
  /** The open page. */
  id: string
  /** The background: "RRGGBB", its swatch (a solid paint) and its opacity in percent. */
  hex: string
  paint: PaintView
  opacity: number
  /** The colour variable the background follows, shown in place of the hex. */
  bound: string | null
  /** The file's colour profile id ("srgb", "displayP3"). */
  profile: string
  profiles: PageProfile[]
  /** How many variables are this file's own. */
  variables: number
  styles: PageStyleGroup[]
}
