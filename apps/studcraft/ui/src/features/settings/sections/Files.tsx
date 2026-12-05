// Files and storage: where exports go, the agents' folder, autosave, storage used and Clear cache.

import { useCallback, useEffect, useState } from "react"
import { FolderOpen, RotateCcw, Trash2 } from "@/components/icons"
import { toast } from "sonner"

import { getState } from "@/app/store"
import { setSettings, useSettings } from "@/app/settings"
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
  AlertDialogTrigger,
} from "@/components/ui/alert-dialog"
import { Spinner } from "@/components/ui/spinner"
import { Button } from "@/components/ui/button"
import { Skeleton } from "@/components/ui/skeleton"
import { Switch } from "@/components/ui/switch"
import { bytes, Group, PathText, Row, SectionTitle } from "../parts"

async function choose(title: string, start: string | null | undefined, key: "exportFolder" | "agentsFolder") {
  const engine = getState().engine
  if (!engine) return
  try {
    const dir = await engine.pickFolder(title, start)
    if (dir) await setSettings({ [key]: dir })
  } catch (e) {
    toast.error("Couldn't open the folder picker", { description: String(e) })
  }
}

/** The agents' folder in use (the default one when none was chosen). */
function useAgentsFolder(chosen: string | null | undefined) {
  const [folder, setFolder] = useState<string | null>(null)
  useEffect(() => {
    getState()
      .engine?.agentsStatus()
      .then((s) => setFolder(s.folder ?? null))
      .catch(() => setFolder(null))
  }, [chosen])
  return folder
}

function useStorage() {
  const [sizes, setSizes] = useState<{ settings: number; cache: number } | null>(null)
  const [failed, setFailed] = useState(false)
  const refresh = useCallback(() => {
    getState()
      .engine?.storage()
      .then((s) => {
        setSizes(s)
        setFailed(false)
      })
      .catch(() => setFailed(true))
  }, [])
  useEffect(refresh, [refresh])
  return { sizes, failed, refresh }
}

export function Files() {
  const exportFolder = useSettings((s) => s.exportFolder)
  const agentsFolder = useSettings((s) => s.agentsFolder)
  const autosave = useSettings((s) => s.autosave)
  const agentsInUse = useAgentsFolder(agentsFolder)
  const { sizes, failed, refresh } = useStorage()
  const [clearing, setClearing] = useState(false)

  async function clearCache() {
    setClearing(true)
    try {
      const freed = (await getState().engine?.clearCache()) ?? 0
      toast.success(freed > 0 ? `Cache cleared: ${bytes(freed)} freed` : "The cache was already empty")
    } catch (e) {
      toast.error("The cache wasn't fully cleared", { description: String(e) })
    } finally {
      setClearing(false)
      refresh()
    }
  }

  return (
    <div className="flex flex-col gap-8">
      <SectionTitle title="Files and storage" text="Where your files go and what StudCraft keeps on this computer." />

      <Group title="Folders">
        <Row title="Default export folder" text={<PathText path={exportFolder} empty="Not set: you pick a place each time you export." />}>
          {exportFolder && (
            <Button variant="ghost" size="sm" onClick={() => void setSettings({ exportFolder: null })}>
              <RotateCcw data-icon="inline-start" />
              Reset
            </Button>
          )}
          <Button variant="outline" size="sm" onClick={() => void choose("Default export folder", exportFolder, "exportFolder")}>
            <FolderOpen data-icon="inline-start" />
            Choose…
          </Button>
        </Row>
        <Row title="Agents' folder" text={<PathText path={agentsInUse} empty="Documents\StudCraft\Agents" />}>
          {agentsFolder && (
            <Button variant="ghost" size="sm" onClick={() => void setSettings({ agentsFolder: null })}>
              <RotateCcw data-icon="inline-start" />
              Use default
            </Button>
          )}
          <Button variant="outline" size="sm" onClick={() => void choose("Agents' folder", agentsInUse, "agentsFolder")}>
            <FolderOpen data-icon="inline-start" />
            Choose…
          </Button>
        </Row>
      </Group>

      <Group title="Saving">
        <Row htmlFor="autosave" title="Autosave" text="Save files that are already on your computer a few seconds after each change. New files still ask where to go.">
          <Switch id="autosave" checked={autosave ?? false} disabled={autosave === null} onCheckedChange={(on) => void setSettings({ autosave: on })} />
        </Row>
      </Group>

      <Group title="Storage">
        <Row title="Storage used" text="Settings, recent files and StudCraft's cache of pictures.">
          {sizes ? (
            <span className="text-sm font-medium tabular-nums">{bytes(sizes.settings + sizes.cache)}</span>
          ) : failed ? (
            <span className="text-sm text-muted-foreground">Couldn't measure</span>
          ) : (
            <Skeleton className="h-5 w-16" />
          )}
        </Row>
        <Row title="Cache" text={sizes ? `${bytes(sizes.cache)} of pictures StudCraft can make again.` : "Pictures StudCraft can make again."}>
          <AlertDialog>
            <AlertDialogTrigger render={<Button variant="outline" size="sm" disabled={clearing} />}>
              {clearing ? <Spinner /> : <Trash2 />}
              Clear cache
            </AlertDialogTrigger>
            <AlertDialogContent>
              <AlertDialogHeader>
                <AlertDialogTitle>Clear the cache?</AlertDialogTitle>
                <AlertDialogDescription>
                  StudCraft deletes the pictures it saved to load faster. Your files and settings stay. Pictures are made again when needed.
                </AlertDialogDescription>
              </AlertDialogHeader>
              <AlertDialogFooter>
                <AlertDialogCancel>Cancel</AlertDialogCancel>
                <AlertDialogAction onClick={() => void clearCache()}>Clear cache</AlertDialogAction>
              </AlertDialogFooter>
            </AlertDialogContent>
          </AlertDialog>
        </Row>
      </Group>
    </div>
  )
}
