import { Suspense } from "react";
import Link from "next/link";
import { notFound } from "next/navigation";
import { ArrowLeftIcon } from "lucide-react";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { Skeleton } from "@/components/ui/skeleton";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";
import { MatchTable } from "@/components/match-table";
import { NetChart } from "@/components/net-chart";
import { QueueTabs } from "@/components/queue-tabs";
import { formatPct, MmrChange, NetValue, ResultChips, StreakBadge } from "@/components/results";
import { StatTile } from "@/components/stat-tile";
import { duration, fixed1 } from "@/lib/format";
import { PLAYLISTS, playlistFromSlug } from "@/lib/playlists";
import { getRecentMatches, getStatMatches, parseQueueFilter } from "@/lib/queries";
import { getSettings } from "@/lib/settings";
import { requireUser } from "@/lib/session";
import { netSeries, splitSessions, summarize } from "@/lib/stats";

export default function PlaylistPage(props: PageProps<"/playlists/[playlist]">) {
  return (
    <Suspense fallback={<Skeleton className="h-96 w-full" />}>
      <PlaylistDetail {...props} />
    </Suspense>
  );
}

async function PlaylistDetail({ params, searchParams }: PageProps<"/playlists/[playlist]">) {
  const { playlist: slug } = await params;
  const key = playlistFromSlug(slug);
  if (!key) notFound();
  const queue = parseQueueFilter((await searchParams).queue);
  const user = await requireUser(`/playlists/${slug}`);
  const info = PLAYLISTS[key];

  const [settings, allMatches, recent] = await Promise.all([
    getSettings(user.id),
    getStatMatches(user.id, { queue }),
    getRecentMatches(user.id, { playlist: key, queue, take: 50 }),
  ]);
  const matches = allMatches.filter((m) => m.playlist === key);
  const s = summarize(matches);

  // Sessions use every match (so breaks are judged across playlists).
  const sessions = splitSessions(allMatches, settings.sessionGapMinutes, settings.sessionResetAt)
    .map((sess) => ({ ...sess, matches: sess.matches.filter((m) => m.playlist === key) }))
    .filter((sess) => sess.matches.length > 0)
    .reverse()
    .slice(0, 15);

  return (
    <div className="grid gap-8">
      <div className="flex flex-wrap items-center justify-between gap-4">
        <div className="grid gap-1">
          <Link href="/dashboard" className="inline-flex items-center gap-1 text-sm text-muted-foreground hover:text-foreground">
            <ArrowLeftIcon className="size-3.5" /> Dashboard
          </Link>
          <h1 className="text-2xl font-semibold tracking-tight">
            {info.label} <span className="text-muted-foreground">{info.short}</span>
          </h1>
          {s.mmr !== null && (
            <p className="text-sm text-muted-foreground">
              <span className="font-medium text-foreground tabular-nums">{s.mmr} MMR</span>
              {s.mmrChange !== null && (
                <>
                  {" "}· <MmrChange change={s.mmrChange} /> over the tracked games
                </>
              )}
            </p>
          )}
        </div>
        <QueueTabs />
      </div>

      <div className="grid grid-cols-2 gap-3 md:grid-cols-4">
        <StatTile label="Record" value={`${s.wins}–${s.losses}`} hint={`${formatPct(s.winRate)} win rate`} />
        <StatTile label="Current streak" value={<StreakBadge streak={s.currentStreak} />} hint={<ResultChips results={s.lastResults} />} />
        <StatTile label="Best win streak" value={s.bestWinStreak} hint={`Longest loss streak: ${s.worstLossStreak}`} />
        <StatTile label="Net wins (all time)" value={<NetValue net={s.net} />} hint={`${s.games} games`} />
        <StatTile label="Goals / game" value={fixed1(s.averages?.goals)} hint={`${s.totals.goals} total`} />
        <StatTile label="Assists / game" value={fixed1(s.averages?.assists)} hint={`${s.totals.assists} total`} />
        <StatTile label="Saves / game" value={fixed1(s.averages?.saves)} hint={`${s.totals.saves} total`} />
        <StatTile label="Shooting" value={formatPct(s.shootingPct)} hint={`${s.totals.goals} of ${s.totals.shots} shots`} />
      </div>

      <Card>
        <CardHeader>
          <CardTitle>Net wins over time</CardTitle>
          <CardDescription>Wins minus losses after each game. Above the dashed line means you&apos;re up overall.</CardDescription>
        </CardHeader>
        <CardContent>
          <NetChart data={netSeries(matches)} />
        </CardContent>
      </Card>

      <section className="grid gap-4">
        <h2 className="text-lg font-semibold">Sessions</h2>
        {sessions.length === 0 ? (
          <p className="text-sm text-muted-foreground">No sessions yet.</p>
        ) : (
          <div className="overflow-hidden rounded-xl border">
            <Table>
              <TableHeader>
                <TableRow>
                  <TableHead>Date</TableHead>
                  <TableHead>Length</TableHead>
                  <TableHead>Record</TableHead>
                  <TableHead>Gain</TableHead>
                  <TableHead>MMR</TableHead>
                  <TableHead>Best streak</TableHead>
                  <TableHead className="text-right">Goals</TableHead>
                  <TableHead className="text-right">Saves</TableHead>
                </TableRow>
              </TableHeader>
              <TableBody>
                {sessions.map((sess) => {
                  const ss = summarize(sess.matches);
                  return (
                    <TableRow key={sess.index}>
                      <TableCell className="whitespace-nowrap">
                        {sess.start.toLocaleString(undefined, { weekday: "short", month: "short", day: "numeric", hour: "2-digit", minute: "2-digit" })}
                      </TableCell>
                      <TableCell className="text-muted-foreground">{duration(sess.start, sess.end)}</TableCell>
                      <TableCell className="tabular-nums">
                        {ss.wins}–{ss.losses}
                      </TableCell>
                      <TableCell>
                        <NetValue net={ss.net} />
                      </TableCell>
                      <TableCell>
                        {ss.mmrChange === null ? (
                          <span className="text-muted-foreground">—</span>
                        ) : (
                          <MmrChange change={ss.mmrChange} />
                        )}
                      </TableCell>
                      <TableCell className="tabular-nums">{ss.bestWinStreak}W</TableCell>
                      <TableCell className="text-right tabular-nums">{ss.totals.goals}</TableCell>
                      <TableCell className="text-right tabular-nums">{ss.totals.saves}</TableCell>
                    </TableRow>
                  );
                })}
              </TableBody>
            </Table>
          </div>
        )}
      </section>

      <section className="grid gap-4">
        <h2 className="text-lg font-semibold">Matches</h2>
        <MatchTable matches={recent} showPlaylist={false} editable />
      </section>
    </div>
  );
}
