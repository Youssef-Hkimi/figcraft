// Style (prototype v4's, with real data): the open file's colour, text, effect and grid styles and
// its variables as cards (the bridge's `library.rs`), and "Export style description", a Markdown
// file an agent or a person can read. Styles are changed in the Design panel.

import { useEffect, useState, type ReactNode } from "react"
import { Copy, Download, Palette } from "@/components/icons"
import { toast } from "sonner"

import type { StyleCard, VariableCard } from "@/bridge"
import { PageMotion } from "@/components/page-motion"
import { Button } from "@/components/ui/button"
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty"
import { copyText } from "@/app/agents"
import { getState, useApp } from "@/app/store"

function useStyles() {
  const revision = useApp((s) => s.revision)
  const uid = useApp((s) => s.file?.uid ?? null)
  const [styles, setStyles] = useState<{ styles: StyleCard[]; variables: VariableCard[] } | null>(null)
  useEffect(() => {
    let live = true
    if (uid === null) return
    void getState()
      .engine?.styles()
      .then((s) => live && setStyles(s))
      .catch(() => live && setStyles(null))
    return () => {
      live = false
    }
  }, [revision, uid])
  return styles
}

function Group({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section className="flex flex-col gap-3">
      <h2 className="text-sm font-semibold">{title}</h2>
      <ul className="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-3">{children}</ul>
    </section>
  )
}

function Tile({ name, sub, title, children }: { name: string; sub: string; title?: string; children: ReactNode }) {
  return (
    <li className="flex items-center gap-3 rounded-2xl border bg-card p-3" title={title}>
      {children}
      <div className="min-w-0 flex-1">
        <p className="truncate text-sm font-medium">{name}</p>
        <p className="truncate text-xs text-muted-foreground">{sub}</p>
      </div>
    </li>
  )
}

function Swatch({ css }: { css: string | undefined }) {
  return <span className="size-10 shrink-0 rounded-xl border" style={{ background: css ?? "transparent" }} />
}

export function StylePage() {
  const file = useApp((s) => s.file)
  const s = useStyles()
  if (!file) {
    return (
      <PageMotion className="grid flex-1 place-items-center p-6">
        <Empty className="max-w-md rounded-3xl border border-dashed">
          <EmptyHeader>
            <EmptyMedia variant="icon">
              <Palette />
            </EmptyMedia>
            <EmptyTitle>No file open</EmptyTitle>
            <EmptyDescription>Open a design file to see its styles here.</EmptyDescription>
          </EmptyHeader>
        </Empty>
      </PageMotion>
    )
  }
  const of = (k: StyleCard["kind"]) => s?.styles.filter((c) => c.kind === k) ?? []
  const save = async () => {
    try {
      const where = await getState().engine?.styleSave()
      if (where) toast(`Saved ${where.replace(/^.*[\\/]/, "")}`)
    } catch (e) {
      toast.error(String(e))
    }
  }
  const copy = async () => {
    const text = await getState().engine?.styleDescription()
    if (text) await copyText(text, "Style description copied for your agent")
  }
  const empty = s !== null && s.styles.length === 0 && s.variables.length === 0
  return (
    <PageMotion className="mx-auto w-full max-w-6xl flex flex-col gap-8 px-6 pt-8 pb-12">
      <header className="flex flex-wrap items-end justify-between gap-4">
        <div>
          <h1 className="text-2xl font-semibold tracking-tight">Style</h1>
          <p className="mt-1 text-sm text-muted-foreground">The colours, text styles, effects and variables in {file.name}. Change them in the Design panel.</p>
        </div>
        <div className="flex flex-wrap gap-2">
          <Button variant="outline" onClick={() => void copy()} disabled={!s}>
            <Copy data-icon="inline-start" />
            Copy for my agent
          </Button>
          <Button onClick={() => void save()} disabled={!s}>
            <Download data-icon="inline-start" />
            Export style description…
          </Button>
        </div>
      </header>
      {empty && (
        <p className="rounded-2xl border border-dashed px-4 py-12 text-center text-sm text-muted-foreground">
          This file has no styles or variables yet. Make one from a layer in the Design panel (the style button beside Fill, Text or Effects).
        </p>
      )}
      {of("paint").length > 0 && (
        <Group title="Colours">
          {of("paint").map((c) => (
            <Tile key={c.id} name={c.name} sub={c.summary} title={c.description || undefined}>
              <Swatch css={c.swatches[c.swatches.length - 1]} />
            </Tile>
          ))}
        </Group>
      )}
      {of("text").length > 0 && (
        <Group title="Text styles">
          {of("text").map((c) => (
            <Tile key={c.id} name={c.name} sub={c.summary} title={c.description || undefined}>
              <span
                className="grid size-10 shrink-0 place-items-center overflow-hidden rounded-xl border text-lg"
                style={{ fontFamily: c.font ? `"${c.font.family}", var(--font-sans)` : undefined, fontWeight: /bold|black|heavy/i.test(c.font?.style ?? "") ? 700 : undefined }}
              >
                Ag
              </span>
            </Tile>
          ))}
        </Group>
      )}
      {of("effect").length > 0 && (
        <Group title="Effects">
          {of("effect").map((c) => (
            <Tile key={c.id} name={c.name} sub={c.summary} title={c.description || undefined}>
              <span className="size-10 shrink-0 rounded-xl border bg-background shadow-md" />
            </Tile>
          ))}
        </Group>
      )}
      {of("grid").length > 0 && (
        <Group title="Layout grids">
          {of("grid").map((c) => (
            <Tile key={c.id} name={c.name} sub={c.summary}>
              <span className="size-10 shrink-0 rounded-xl border bg-[repeating-linear-gradient(90deg,var(--muted)_0_6px,transparent_6px_10px)]" />
            </Tile>
          ))}
        </Group>
      )}
      {s && s.variables.length > 0 && (
        <Group title="Variables">
          {s.variables.map((v) => (
            <Tile key={v.id} name={v.name} sub={`${v.collection ? `${v.collection} · ` : ""}${v.kind}: ${v.value}`}>
              {v.kind === "color" ? (
                <Swatch css={v.value} />
              ) : (
                <span className="grid size-10 shrink-0 place-items-center rounded-xl border text-xs text-muted-foreground">{v.kind.slice(0, 3)}</span>
              )}
            </Tile>
          ))}
        </Group>
      )}
    </PageMotion>
  )
}
