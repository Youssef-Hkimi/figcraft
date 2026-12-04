// What the design panel's Scale tool section shows: studcraft-bridge `design/scale.rs`.

export interface Scale {
  /** The section shows (false: the tool is on with nothing selected; nothing shows). */
  shown: boolean
  width: number
  height: number
  /** The point that stays put: "tl", "t", "tr", "l", "c", "r", "bl", "b", "br". */
  anchor: string
}
