// The open-source projects StudCraft is built with, and their licences (Settings → About →
// Open-source licenses). The only place the interface names the engine's project. The licence texts
// ship in the install's `licenses` folder (LICENSE-MIT, LICENSE-APACHE, NOTICE, and
// THIRD-PARTY-LICENSES.txt for every bundled crate, npm package and font: `npm run licenses`).

export interface Project {
  name: string
  /** What StudCraft uses it for, in a few words. */
  use: string
  license: string
  /** The copyright line its licence asks to keep with it. */
  copyright?: string
}

export const PROJECTS: Project[] = [
  {
    name: "FigCraft",
    use: "The design engine: canvas, layers, files and drawing",
    license: "MIT or Apache-2.0",
    copyright: "Copyright (c) 2026 ArtCraft Team and the FigCraft contributors",
  },
  {
    name: "craft-libs",
    use: "The channel agents connect through",
    license: "MIT or Apache-2.0",
    copyright: "Copyright (c) 2026 ArtCraft Team and the craft-libs contributors",
  },
  { name: "Tauri", use: "The app window", license: "MIT or Apache-2.0" },
  { name: "React", use: "The interface", license: "MIT" },
  { name: "React Router", use: "Moving between pages", license: "MIT" },
  { name: "Base UI", use: "Interface building blocks", license: "MIT" },
  { name: "shadcn/ui", use: "Interface components", license: "MIT" },
  { name: "Tailwind CSS", use: "Styling", license: "MIT" },
  { name: "Lucide", use: "Interface icons", license: "ISC" },
  { name: "Motion", use: "Animations", license: "MIT" },
  { name: "Sonner", use: "Notifications", license: "MIT" },
  { name: "class-variance-authority", use: "Component styles", license: "Apache-2.0" },
  { name: "tw-animate-css", use: "Animations", license: "MIT" },
  { name: "Inter and other fonts", use: "The interface and text fonts", license: "SIL Open Font License 1.1" },
]

/** Everything else, said once. */
export const OTHERS =
  "And the libraries and fonts these use, each under its own open-source license. Every one, with its license text, is listed in THIRD-PARTY-LICENSES.txt among the license files."
