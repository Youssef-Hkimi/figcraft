// Home (prototype v4's layout): start a file, open one, and the open, recent and example files.
// Everything opens through FigCraft's engine (`app/files.ts`).

import { useEffect, useState, type ReactNode } from "react"
import { Link } from "react-router-dom"
import { ArrowRight, File, FileX, FolderOpen, Frame, Plus, Sparkles } from "lucide-react"

import { examples, type Example } from "@/bridge"
import { BrandMark } from "@/components/brand-mark"
import { PageMotion } from "@/components/page-motion"
import { Button } from "@/components/ui/button"
import { newFile, openExample, openFile, openRecent, switchTo, useFiles } from "@/app/files"
import { useApp } from "@/app/store"

function SectionHead({ id, title, count, children }: { id: string; title: string; count?: number; children?: ReactNode }) {
  return (
    <div className="flex min-h-7 items-center gap-2">
      <h2 id={id} className="text-sm font-semibold">
        {title}
      </h2>
      {count !== undefined && count > 0 && <span className="rounded-full bg-muted px-1.5 py-px text-xs font-medium text-muted-foreground tabular-nums">{count}</span>}
      {children}
    </div>
  )
}

/** The folder a path is in, for a second line. */
const folderOf = (path: string | null) => (path ? path.replace(/[\\/][^\\/]*$/, "") : "Not saved yet")

function FileTile({ icon: Icon = File }: { icon?: typeof File }) {
  return (
    <span className="grid size-9 shrink-0 place-items-center rounded-xl border bg-background text-muted-foreground">
      <Icon className="size-4" />
    </span>
  )
}

export function HomePage() {
  const file = useApp((s) => s.file)
  const { open, recent } = useFiles()
  const [samples, setSamples] = useState<Example[]>([])
  useEffect(() => {
    examples()
      .then(setSamples)
      .catch(() => setSamples([]))
  }, [])

  return (
    <PageMotion className="mx-auto w-full max-w-6xl space-y-8 px-6 pt-8 pb-12">
      <header className="flex flex-wrap items-end justify-between gap-x-6 gap-y-4">
        <div className="flex min-w-0 items-center gap-4">
          <BrandMark className="size-12" />
          <div className="min-w-0">
            <h1 className="truncate text-2xl font-semibold tracking-tight">StudCraft Beta</h1>
            <p className="mt-1 text-sm text-muted-foreground">Design Roblox interfaces on a real design canvas.</p>
          </div>
        </div>
        <div className="flex flex-wrap gap-2">
          <Button onClick={() => void newFile()}>
            <Plus data-icon="inline-start" />
            New file
          </Button>
          <Button variant="outline" onClick={() => void openFile()}>
            <FolderOpen data-icon="inline-start" />
            Open…
          </Button>
          {file && (
            <Button variant="ghost" render={<Link to="/canvas" />}>
              <Frame data-icon="inline-start" />
              Back to {file.name}
            </Button>
          )}
        </div>
      </header>

      <div className="grid grid-cols-1 gap-x-10 gap-y-8 lg:grid-cols-[minmax(0,1fr)_300px]">
        <div className="min-w-0 space-y-8">
          <section aria-labelledby="home-open" className="space-y-3">
            <SectionHead id="home-open" title="Open files" count={open.length} />
            {open.length === 0 ? (
              <p className="rounded-2xl border border-dashed px-4 py-8 text-center text-sm text-muted-foreground">No file is open. Start a new one or open one.</p>
            ) : (
              <ul className="grid grid-cols-1 gap-3 sm:grid-cols-2">
                {open.map((f) => (
                  <li key={f.id}>
                    <button
                      type="button"
                      onClick={() => void switchTo(f.index)}
                      className="lift flex w-full items-center gap-3 rounded-2xl border bg-card px-4 py-3 text-left outline-none focus-visible:ring-3 focus-visible:ring-ring/30"
                    >
                      <FileTile />
                      <span className="grid min-w-0 flex-1 leading-tight">
                        <span className="truncate text-sm font-medium">{f.name}</span>
                        <span className="truncate text-xs text-muted-foreground">{f.dirty ? "Unsaved changes" : folderOf(f.path)}</span>
                      </span>
                      <ArrowRight className="size-4 shrink-0 text-muted-foreground" />
                    </button>
                  </li>
                ))}
              </ul>
            )}
          </section>

          <section aria-labelledby="home-recent" className="space-y-3">
            <SectionHead id="home-recent" title="Recent files" count={recent.length} />
            {recent.length === 0 ? (
              <p className="rounded-2xl border border-dashed px-4 py-8 text-center text-sm text-muted-foreground">Files you open or save show up here.</p>
            ) : (
              <ul className="divide-y overflow-hidden rounded-xl border bg-card">
                {recent.map((f) => (
                  <li key={f.path}>
                    <button
                      type="button"
                      onClick={() => void openRecent(f.path)}
                      title={f.path}
                      className="flex w-full items-center gap-3 px-3 py-2.5 text-left text-sm outline-none hover:bg-muted/50 focus-visible:bg-muted/50"
                    >
                      <FileTile icon={f.exists ? File : FileX} />
                      <span className="grid min-w-0 flex-1 leading-tight">
                        <span className="truncate font-medium">{f.name}</span>
                        <span className="truncate text-xs text-muted-foreground">{f.exists ? folderOf(f.path) : "File not found"}</span>
                      </span>
                    </button>
                  </li>
                ))}
              </ul>
            )}
          </section>
        </div>

        <aside className="space-y-8">
          <section aria-labelledby="home-examples" className="space-y-3">
            <SectionHead id="home-examples" title="Examples" count={samples.length} />
            <ul className="space-y-2">
              {samples.map((s) => (
                <li key={s.path}>
                  <button
                    type="button"
                    onClick={() => void openExample(s)}
                    className="lift flex w-full items-center gap-3 rounded-2xl border bg-card px-3 py-2.5 text-left text-sm outline-none focus-visible:ring-3 focus-visible:ring-ring/30"
                  >
                    <FileTile icon={Sparkles} />
                    <span className="min-w-0 flex-1 truncate font-medium">{s.name}</span>
                  </button>
                </li>
              ))}
              {samples.length === 0 && <li className="text-sm text-muted-foreground">No example files on this computer.</li>}
            </ul>
          </section>
        </aside>
      </div>
    </PageMotion>
  )
}
