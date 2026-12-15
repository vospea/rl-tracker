"use client";

import { useEffect, useRef, useState } from "react";
import Link from "next/link";
import { useRouter } from "next/navigation";
import { toast } from "sonner";
import { Badge } from "@/components/ui/badge";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import { playlistLabel } from "@/lib/playlists";

const POLL_MS = 5000;
/** The client checks in at least this often while it's running (step 3). */
const ONLINE_WINDOW_MS = 3 * 60_000;

type Live = {
  signedIn: boolean;
  latest?: { key: string; playlist: string; won: boolean | null; abandoned: boolean } | null;
  device?: { name: string; lastSeenAt: string | null } | null;
};

/** Polls for new uploads; refreshes the page as soon as a match arrives. */
export function LiveStatus() {
  const router = useRouter();
  const [live, setLive] = useState<Live | null>(null);
  const lastKey = useRef<string | null | undefined>(undefined);

  useEffect(() => {
    let alive = true;
    async function poll() {
      try {
        const res = await fetch("/api/live", { cache: "no-store" });
        const data = (await res.json()) as Live;
        if (!alive) return;
        setLive(data);
        const key = data.latest?.key ?? null;
        if (lastKey.current !== undefined && key && key !== lastKey.current && data.latest) {
          const r = data.latest;
          const label = playlistLabel(r.playlist);
          if (r.won === true) toast.success(`Win uploaded: ${label}`);
          else if (r.won === false) toast.error(`Loss uploaded: ${label}${r.abandoned ? " (left early)" : ""}`);
          else toast.info(`Match uploaded: ${label}`);
          router.refresh();
        }
        lastKey.current = key;
      } catch {
        // offline: keep the last state
      }
    }
    poll();
    const t = setInterval(poll, POLL_MS);
    return () => {
      alive = false;
      clearInterval(t);
    };
  }, [router]);

  if (!live?.signedIn) return null;

  if (!live.device) {
    return (
      <Badge asChild variant="outline">
        <Link href="/settings#client">Link the desktop client</Link>
      </Badge>
    );
  }

  const seen = live.device.lastSeenAt ? new Date(live.device.lastSeenAt) : null;
  // eslint-disable-next-line react-hooks/purity -- refreshed by the poll above
  const online = !!seen && Date.now() - seen.getTime() < ONLINE_WINDOW_MS;
  return (
    <Tooltip>
      <TooltipTrigger asChild>
        <Badge variant="outline" className="gap-2">
          <span className={online ? "size-2 rounded-full bg-win" : "size-2 rounded-full bg-muted-foreground"} aria-hidden />
          {online ? "Client online" : "Client offline"}
        </Badge>
      </TooltipTrigger>
      <TooltipContent>
        {live.device.name}: {seen ? `last upload or check-in ${seen.toLocaleString()}` : "linked, nothing uploaded yet"}
      </TooltipContent>
    </Tooltip>
  );
}
