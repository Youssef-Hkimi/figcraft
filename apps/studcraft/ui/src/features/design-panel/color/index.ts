// Colour components for the design panel (FigCraft's `widgets/colorpicker.rs` and the swatch of
// `widgets.rs`), for any section with a colour: Fill and Stroke now; Effects, Selection colors and
// the layout grid colour next. The colour maths are the bridge's (studcraft-bridge
// `design/paints/color.rs`); these only draw its model and send edits.
//
// API
// - `<Swatch paint={PaintView} />` or `<Swatch color={ColorView} />`: a 16×16 swatch (`size`).
// - `<HexField value={hex} label="…" onCommit={(text) => …} />`: a colour's text; what was typed goes
//   to the bridge as it is (it reads names, short hex, `#RRGGBBAA`).
// - `<PickerPopover paint label open onOpenChange load revision ids onEdit onClose image? />`: a
//   swatch button opening the picker beside the design panel.
//   - `load()` resolves to the bridge's `Picker` (a section's lookup act; null closes it). A section
//     with a plain colour builds one in Rust with `paints::color_picker(b, &Paint::solid(c), key)`
//     (`types` off: no paint type or blend rows).
//   - `onEdit(edit: PaintEdit, phase)` sends an edit: `{t: "color", color: ColorEdit, stop?}` for
//     the square, sliders, Hex/CSS fields and swatches (also the only kind a plain colour gets),
//     the rest for paints. `phase` is "live" while a drag goes on and "done" when it ends (or for a
//     click). In Rust: `color::apply(paint, edit, …)` (or `ColorEdit::apply(color)`), then
//     `paints::write_color(b, cmd, params, color, live)`: a drag lands as one undo step. Resolve to
//     `{key}` (the new `ColorView.key`) to keep a hue on a grey.
//   - The number fields (RGB, HSL, HSB, LCH, OKLCH, alpha) are `NumberField`s with keys
//     `${picker.key}.rgb.0` … `.alpha` (`.stop.<n>` first for a gradient stop) on `ids`; the
//     section's `shown`/`command` read and set them with `color::field_value` / `color::with_field`.
//   - `onClose()`: call `act("paints", "close")` (or `paints::finish`) so a held drag lands.
// - `<ColorPicker picker ids onEdit image? />`: the picker's body alone (to put it elsewhere).
// - `<StylesPopover ids fills current revision trigger />`: the colour styles list (Fill, Stroke).

export { ColorPicker, type ColorPickerProps } from "./ColorPicker"
export { HexField } from "./HexField"
export type { ImageActions } from "./PaintControls"
export { PickerPopover, type PickerPopoverProps } from "./PickerPopover"
export { StylesPopover } from "./StylesPopover"
export { checker, Swatch } from "./Swatch"
