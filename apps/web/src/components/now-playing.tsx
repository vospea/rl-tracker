"use client";

import { useTransition } from "react";
import { RotateCcwIcon } from "lucide-react";
import { toast } from "sonner";
import { setPlaylistOverride, setQueue, setTrackingPaused, startNewSession } from "@/app/actions";
import { Button } from "@/components/ui/button";
import { Label } from "@/components/ui/label";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select";
import { Switch } from "@/components/ui/switch";
import { PLAYLIST_KEYS, PLAYLISTS, QUEUE_KEYS, QUEUES } from "@/lib/playlists";

/**
 * The Stats API can't tell ranked from casual (or Rumble from Standard),
 * so you tell the tracker what you're queueing for. Applied to new matches.
 */
export function NowPlaying({
  queue,
  playlistOverride,
  trackingPaused,
}: {
  queue: string;
  playlistOverride: string;
  trackingPaused: boolean;
}) {
  const [pending, start] = useTransition();
  const run = (fn: () => Promise<void>, msg?: string) =>
    start(async () => {
      try {
        await fn();
        if (msg) toast.success(msg);
      } catch (e) {
        toast.error(e instanceof Error ? e.message : "Something went wrong");
      }
    });

  return (
    <div className="flex flex-wrap items-end gap-4 rounded-xl border bg-card p-4">
      <div className="grid gap-1.5">
        <Label htmlFor="np-queue" className="text-xs text-muted-foreground">
          Queueing for
        </Label>
        <Select value={queue} onValueChange={(v) => run(() => setQueue(v))} disabled={pending}>
          <SelectTrigger id="np-queue" className="w-36">
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            {QUEUE_KEYS.map((k) => (
              <SelectItem key={k} value={k}>
                {QUEUES[k]}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
      </div>

      <div className="grid gap-1.5">
        <Label htmlFor="np-playlist" className="text-xs text-muted-foreground">
          Playlist
        </Label>
        <Select value={playlistOverride} onValueChange={(v) => run(() => setPlaylistOverride(v))} disabled={pending}>
          <SelectTrigger id="np-playlist" className="w-48">
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value="AUTO">Auto-detect (team size)</SelectItem>
            {PLAYLIST_KEYS.filter((k) => k !== "OTHER").map((k) => (
              <SelectItem key={k} value={k}>
                {PLAYLISTS[k].label} ({PLAYLISTS[k].short})
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
      </div>

      <div className="flex h-8 items-center gap-2">
        <Switch
          id="np-paused"
          checked={!trackingPaused}
          onCheckedChange={(on) => run(() => setTrackingPaused(!on))}
          disabled={pending}
        />
        <Label htmlFor="np-paused" className="text-sm">
          {trackingPaused ? "Tracking paused" : "Tracking on"}
        </Label>
      </div>

      <Button
        variant="outline"
        className="ml-auto"
        disabled={pending}
        onClick={() => run(startNewSession, "New session started")}
      >
        <RotateCcwIcon />
        New session
      </Button>
    </div>
  );
}
