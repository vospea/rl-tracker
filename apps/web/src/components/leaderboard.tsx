"use client";

import { useState } from "react";
import Link from "next/link";
import { ArrowDownIcon } from "lucide-react";
import { Badge } from "@/components/ui/badge";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";
import { formatPct, MmrChange, NetValue, StreakBadge } from "@/components/results";
import { UserAvatar } from "@/components/user-avatar";
import type { Streak } from "@/lib/stats";
import { cn } from "@/lib/utils";

export type LeaderboardRow = {
  id: string;
  name: string;
  image: string | null;
  online: boolean;
  isMe: boolean;
  games: number;
  wins: number;
  losses: number;
  net: number;
  winRate: number | null;
  streak: Streak;
  bestWinStreak: number;
  goals: number;
  assists: number;
  saves: number;
  shots: number;
  /** Total in-game score ("points"). */
  score: number;
  mmrChange: number | null;
};

type Key = "games" | "net" | "winRate" | "streak" | "bestWinStreak" | "goals" | "assists" | "saves" | "score" | "mmrChange";

const COLUMNS: { key: Key; label: string; title: string; className?: string }[] = [
  { key: "games", label: "Games", title: "Games played" },
  { key: "net", label: "Net", title: "Wins minus losses" },
  { key: "winRate", label: "Win %", title: "Win rate" },
  { key: "streak", label: "Streak", title: "Current streak" },
  { key: "bestWinStreak", label: "Best", title: "Longest win streak", className: "hidden md:table-cell" },
  { key: "goals", label: "Goals", title: "Goals scored" },
  { key: "assists", label: "Assists", title: "Assists", className: "hidden lg:table-cell" },
  { key: "saves", label: "Saves", title: "Saves", className: "hidden sm:table-cell" },
  { key: "score", label: "Points", title: "Total in-game score", className: "hidden sm:table-cell" },
  { key: "mmrChange", label: "MMR ±", title: "MMR gained or lost (from screenshots)", className: "hidden lg:table-cell" },
];

function value(r: LeaderboardRow, key: Key): number {
  if (key === "streak") return r.streak ? (r.streak.type === "W" ? r.streak.count : -r.streak.count) : 0;
  return r[key] ?? Number.NEGATIVE_INFINITY;
}

/** You and your friends side by side; click a column to sort by it. */
export function Leaderboard({ rows }: { rows: LeaderboardRow[] }) {
  const [sort, setSort] = useState<Key>("net");
  const sorted = [...rows].sort((a, b) => value(b, sort) - value(a, sort) || a.name.localeCompare(b.name));

  return (
    <div className="overflow-hidden rounded-xl border">
      <Table>
        <TableHeader>
          <TableRow>
            <TableHead className="w-8 pl-4">#</TableHead>
            <TableHead>Player</TableHead>
            {COLUMNS.map((c) => (
              <TableHead key={c.key} className={cn("text-right", c.className)}>
                <button
                  type="button"
                  title={`${c.title}. Sort by this`}
                  onClick={() => setSort(c.key)}
                  aria-pressed={sort === c.key}
                  className={cn(
                    "inline-flex items-center gap-1 hover:text-foreground",
                    sort === c.key ? "text-foreground" : "text-muted-foreground",
                  )}
                >
                  {c.label}
                  {sort === c.key && <ArrowDownIcon className="size-3" aria-hidden />}
                </button>
              </TableHead>
            ))}
          </TableRow>
        </TableHeader>
        <TableBody>
          {sorted.map((r, i) => (
            <TableRow key={r.id} className={cn(r.isMe && "bg-muted/40")}>
              <TableCell className="pl-4 text-muted-foreground tabular-nums">{i + 1}</TableCell>
              <TableCell>
                <Link href={`/friends/${r.id}`} className="flex items-center gap-2.5 font-medium hover:underline">
                  <UserAvatar name={r.name} image={r.image} online={r.online} className="size-7" />
                  <span className="max-w-40 truncate">{r.name}</span>
                  {r.isMe && <Badge variant="secondary">You</Badge>}
                </Link>
              </TableCell>
              <TableCell className="text-right tabular-nums">
                {r.games}
                <span className="ml-1.5 text-xs text-muted-foreground">
                  {r.wins}–{r.losses}
                </span>
              </TableCell>
              <TableCell className="text-right">
                <NetValue net={r.net} className="justify-end" />
              </TableCell>
              <TableCell className="text-right tabular-nums">{formatPct(r.winRate)}</TableCell>
              <TableCell className="text-right">
                <span className="inline-flex justify-end">
                  <StreakBadge streak={r.streak} />
                </span>
              </TableCell>
              <TableCell className="hidden text-right tabular-nums md:table-cell">{r.bestWinStreak}W</TableCell>
              <TableCell className="text-right tabular-nums">{r.goals}</TableCell>
              <TableCell className="hidden text-right tabular-nums lg:table-cell">{r.assists}</TableCell>
              <TableCell className="hidden text-right tabular-nums sm:table-cell">{r.saves}</TableCell>
              <TableCell className="hidden text-right tabular-nums sm:table-cell">{r.score.toLocaleString("en-US")}</TableCell>
              <TableCell className="hidden text-right lg:table-cell">
                {r.mmrChange === null ? <span className="text-muted-foreground">—</span> : <MmrChange change={r.mmrChange} />}
              </TableCell>
            </TableRow>
          ))}
        </TableBody>
      </Table>
    </div>
  );
}
