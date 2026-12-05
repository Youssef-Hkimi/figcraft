// FigCraft's toolbar marks (crates/ui-egui/src/icons) as lucide icons, by tool id.

import {
  Brush,
  Circle,
  Code,
  Combine,
  Eraser,
  Frame,
  Hand,
  Lasso,
  MessageCircle,
  MousePointer2,
  MoveUpRight,
  PaintBucket,
  Pencil,
  PenTool,
  Route,
  Scaling,
  Scissors,
  Slash,
  Slice,
  Spline,
  Square,
  SquareDashed,
  Star,
  Timer,
  Triangle,
  Type,
  Workflow,
  type LucideIcon,
} from "@/components/icons"

const TOOLS: Record<string, LucideIcon> = {
  move: MousePointer2,
  hand: Hand,
  scale: Scaling,
  frame: Frame,
  section: SquareDashed,
  slice: Slice,
  rectangle: Square,
  line: Slash,
  arrow: MoveUpRight,
  ellipse: Circle,
  polygon: Triangle,
  star: Star,
  pen: PenTool,
  pencil: Pencil,
  shapeBuilder: Combine,
  text: Type,
  textOnPath: Route,
  comment: MessageCircle,
}

/** Vector edit mode's tools. */
const EDIT: Record<string, LucideIcon> = {
  move: MousePointer2,
  pen: PenTool,
  bend: Spline,
  paint: PaintBucket,
  lasso: Lasso,
  cut: Scissors,
  eraser: Eraser,
  width: Brush,
}

export const toolIcon = (id: string): LucideIcon => TOOLS[id] ?? MousePointer2
export const editIcon = (id: string): LucideIcon => EDIT[id] ?? MousePointer2

/** The mode switcher's marks: Draw, Design, Prototype, Animation, Inspect. */
export const MODES: { id: string; label: string; icon: LucideIcon }[] = [
  { id: "draw", label: "Draw", icon: Pencil },
  { id: "design", label: "Design", icon: Frame },
  { id: "prototype", label: "Prototype", icon: Workflow },
  { id: "animation", label: "Animation", icon: Timer },
  { id: "inspect", label: "Inspect", icon: Code },
]
