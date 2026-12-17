import Link from "next/link";
import { ChevronRightIcon } from "lucide-react";
import { Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { formatPct, MmrChange, NetValue, ResultChips, StreakBadge } from "@/components/results";
import { isPlaylistKey, PLAYLISTS } from "@/lib/playlists";
import type { Summary } from "@/lib/stats";

export function PlaylistCard({
  playlist,
  summary,
  sessionNet,
  sessionMmr = null,
  href,
}: {
  playlist: string;
  summary: Summary;
  sessionNet: number | null;
  /** MMR gained this session, when screenshots were read. */
  sessionMmr?: number | null;
  /** Where the card links to; none on a friend's profile. */
  href?: string;
}) {
  const info = isPlaylistKey(playlist) ? PLAYLISTS[playlist] : null;
  return (
    <Card className={href ? "relative transition-colors hover:ring-foreground/25" : undefined}>
      <CardHeader>
        <CardTitle>
          {href ? (
            <Link href={href} className="after:absolute after:inset-0">
              {info?.label ?? playlist}
            </Link>
          ) : (
            (info?.label ?? playlist)
          )}
        </CardTitle>
        <CardDescription>
          {info?.short} · {summary.games} games · {formatPct(summary.winRate)} win rate
        </CardDescription>
        <CardAction className="flex items-center gap-2">
          {summary.mmr !== null && (
            <span className="text-sm font-medium tabular-nums">
              {summary.mmr} <span className="text-xs font-normal text-muted-foreground">MMR</span>
            </span>
          )}
          {href && <ChevronRightIcon className="size-4 text-muted-foreground" />}
        </CardAction>
      </CardHeader>
      <CardContent className="grid gap-4">
        <div className="grid grid-cols-3 gap-2 text-sm">
          <div className="grid gap-0.5">
            <span className="text-xs text-muted-foreground">Record</span>
            <span className="font-medium tabular-nums">
              {summary.wins}–{summary.losses}
            </span>
          </div>
          <div className="grid gap-0.5">
            <span className="text-xs text-muted-foreground">Streak</span>
            <StreakBadge streak={summary.currentStreak} />
          </div>
          <div className="grid gap-0.5">
            <span className="text-xs text-muted-foreground">This session</span>
            {sessionNet === null ? (
              <span className="text-muted-foreground">—</span>
            ) : (
              <span className="flex items-baseline gap-2">
                <NetValue net={sessionNet} className="font-medium" />
                {sessionMmr !== null && (
                  <span className="text-xs">
                    <MmrChange change={sessionMmr} /> <span className="text-muted-foreground">MMR</span>
                  </span>
                )}
              </span>
            )}
          </div>
        </div>
        <div className="flex items-center justify-between gap-2">
          <ResultChips results={summary.lastResults} />
          <span className="text-xs text-muted-foreground whitespace-nowrap">
            Best {summary.bestWinStreak}W
          </span>
        </div>
      </CardContent>
    </Card>
  );
}
