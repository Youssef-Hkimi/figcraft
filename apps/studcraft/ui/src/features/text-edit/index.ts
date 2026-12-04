// Typing in a text layer on the canvas (FigCraft's text editing, step 7): the canvas mounts the
// typing box and draws the marks; what keys and text do is the bridge's (`text_edit/`).

import type { Feature } from "@/app/feature"

export { TextInput } from "./TextInput"
export { TextMarks } from "./TextMarks"

export const textEdit: Feature = {
  id: "text-edit",
}
