import Link from "next/link";
import { Badge } from "@/components/ui/badge";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import { UserAvatar } from "@/components/user-avatar";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";
import { MatchActions } from "@/components/match-actions";
import { MmrChange, ResultChip } from "@/components/results";
import { playlistLabel, QUEUES, isQueueKey } from "@/lib/playlists";
import type { Mate, MatchRow } from "@/lib/queries";
import { cn } from "@/lib/utils";

function arenaName(arena: string | null) {
  if (!arena) return "—";
  return arena.replace(/_P$/i, "").replace(/_/g, " ");
}

function when(d: Date) {
  return d.toLocaleString(undefined, { month: "short", day: "numeric", hour: "2-digit", minute: "2-digit" });
}

/** Friends who were in the match: teammates first, then opponents (red ring). Hover says which. */
function Together({ mates }: { mates: Mate[] }) {
  const sorted = [...mates].sort((a, b) => Number(a.teammate === false) - Number(b.teammate === false));
  return (
    <div className="flex -space-x-1.5">
      {sorted.map((m) => {
        const who = m.you ? "You" : m.name;
        const role = m.teammate === true ? "teammate" : m.teammate === false ? "opponent" : "in this match";
        return (
          <Tooltip key={m.id}>
            <TooltipTrigger asChild>
              <Link href={`/friends/${m.id}`} className="rounded-full transition-transform hover:z-10 hover:scale-110">
                <UserAvatar
                  name={m.name}
                  image={m.image}
                  className={cn(
                    "size-6 rounded-full ring-2",
                    m.teammate === false ? "ring-loss/80" : "ring-background",
                  )}
                />
                <span className="sr-only">
                  {who}, {role}
                </span>
              </Link>
            </TooltipTrigger>
            <TooltipContent>
              {who} · {role}
            </TooltipContent>
          </Tooltip>
        );
      })}
    </div>
  );
}

export function MatchTable({
  matches,
  editable = false,
  showPlaylist = true,
}: {
  matches: MatchRow[];
  editable?: boolean;
  showPlaylist?: boolean;
}) {
  if (matches.length === 0) {
    return (
      <p className="rounded-lg border border-dashed p-6 text-center text-sm text-muted-foreground">
        No matches yet. Run the desktop client next to Rocket League and play an online match.
      </p>
    );
  }

  const anyTogether = matches.some((m) => m.together.length > 0);

  return (
    <div className="overflow-hidden rounded-xl border">
      <Table>
        <TableHeader>
          <TableRow>
            <TableHead className="w-12">Result</TableHead>
            <TableHead>Score</TableHead>
            {showPlaylist && <TableHead>Playlist</TableHead>}
            {anyTogether && <TableHead>With</TableHead>}
            <TableHead className="hidden md:table-cell">Arena</TableHead>
            <TableHead className="text-right">MMR</TableHead>
            <TableHead className="text-right">Goals</TableHead>
            <TableHead className="text-right">Assists</TableHead>
            <TableHead className="text-right">Saves</TableHead>
            <TableHead className="text-right">Shots</TableHead>
            <TableHead className="hidden text-right sm:table-cell">Points</TableHead>
            <TableHead className="text-right">When</TableHead>
            {editable && <TableHead className="w-10" />}
          </TableRow>
        </TableHeader>
        <TableBody>
          {matches.map((m) => {
            const me = m.me;
            const mine = m.team === 1 ? m.orangeScore : m.blueScore;
            const theirs = m.team === 1 ? m.blueScore : m.orangeScore;
            return (
              <TableRow key={m.id}>
                <TableCell>
                  {m.won === null ? (
                    <span className="text-xs text-muted-foreground">?</span>
                  ) : (
                    <ResultChip result={m.won ? "W" : "L"} />
                  )}
                </TableCell>
                <TableCell className="font-mono tabular-nums">
                  {m.team === null ? `${m.blueScore}–${m.orangeScore}` : `${mine}–${theirs}`}
                  {m.overtime && (
                    <abbr title="Overtime" className="ml-1.5 text-xs text-muted-foreground no-underline">
                      OT
                    </abbr>
                  )}
                  {m.abandoned && (
                    <Badge variant="outline" className="ml-2">
                      Left
                    </Badge>
                  )}
                </TableCell>
                {showPlaylist && (
                  <TableCell>
                    {playlistLabel(m.playlist)}
                    <span className="ml-1.5 text-xs text-muted-foreground">
                      {isQueueKey(m.queue) ? QUEUES[m.queue] : m.queue}
                    </span>
                  </TableCell>
                )}
                {anyTogether && (
                  <TableCell>{m.together.length > 0 && <Together mates={m.together} />}</TableCell>
                )}
                <TableCell className="hidden text-muted-foreground md:table-cell">{arenaName(m.arena)}</TableCell>
                <TableCell className="text-right tabular-nums whitespace-nowrap">
                  {m.mmr ?? <span className="text-muted-foreground">—</span>}
                  {m.mmrChange !== null && <MmrChange change={m.mmrChange} className="ml-1.5 text-xs" />}
                </TableCell>
                <TableCell className="text-right tabular-nums">{me?.goals ?? "—"}</TableCell>
                <TableCell className="text-right tabular-nums">{me?.assists ?? "—"}</TableCell>
                <TableCell className="text-right tabular-nums">{me?.saves ?? "—"}</TableCell>
                <TableCell className="text-right tabular-nums">{me?.shots ?? "—"}</TableCell>
                <TableCell className="hidden text-right tabular-nums sm:table-cell">{me?.score ?? "—"}</TableCell>
                <TableCell className="text-right text-muted-foreground whitespace-nowrap">{when(m.endedAt)}</TableCell>
                {editable && (
                  <TableCell>
                    <MatchActions id={m.id} playlist={m.playlist} queue={m.queue} />
                  </TableCell>
                )}
              </TableRow>
            );
          })}
        </TableBody>
      </Table>
    </div>
  );
}
