// A colour's text field (FigCraft's hex `text_field_inline`, and the picker's Hex and CSS fields):
// shows `value`, selects it on focus, commits on Enter or leaving, Escape cancels. What was typed
// goes to the bridge as it is (`onCommit`); reading it as a colour is the bridge's.


import { cn } from "@/lib/utils"
import { useDraft } from "../fields"

export function HexField({
  value,
  label,
  onCommit,
  className,
  disabled,
}: {
  value: string
  label: string
  onCommit: (text: string) => void
  className?: string
  disabled?: boolean
}) {
  const { text, setText, commit } = useDraft((typed) => {
    if (typed.trim() !== "" && typed !== value) onCommit(typed.trim())
  })
  return (
    <input
      aria-label={label}
      value={text ?? value}
      disabled={disabled}
      spellCheck={false}
      onFocus={(e) => {
        setText(value)
        e.currentTarget.select()
      }}
      onChange={(e) => setText(e.target.value)}
      onBlur={commit}
      onKeyDown={(e) => {
        if (e.key === "Enter") {
          e.preventDefault()
          commit()
          e.currentTarget.blur()
        } else if (e.key === "Escape") {
          e.preventDefault()
          setText(null)
          e.currentTarget.blur()
        }
      }}
      className={cn("h-6 min-w-0 bg-transparent text-xs outline-none", className)}
    />
  )
}
