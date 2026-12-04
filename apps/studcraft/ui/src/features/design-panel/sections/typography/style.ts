// Character changes from the Typography section's menus, segments and switches: the bridge sends
// them to the selected characters while a text is typed in, else to the whole layers (FigCraft's
// `apply_style`, `commit_text`), and shows a hovered one on the canvas the same way.

import { act } from "../../fields"

export const setStyle = (ids: string[], props: Record<string, unknown>) => (ids.length ? act("typography", "style", { ids, props }) : undefined)

export const previewStyle = (ids: string[], props: Record<string, unknown>) => (ids.length ? act("typography", "preview", { ids, props }) : undefined)
