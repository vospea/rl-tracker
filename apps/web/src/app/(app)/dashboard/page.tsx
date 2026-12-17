import { Suspense } from "react";
import Link from "next/link";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { Skeleton } from "@/components/ui/skeleton";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";
import { ClientAlert } from "@/components/client-alert";
import { MatchTable } from "@/components/match-table";
import { NetChart } from "@/components/net-chart";
import { NowPlaying } from "@/components/now-playing";
import { PlaylistCard } from "@/components/playlist-card";
import { QueueTabs } from "@/components/queue-tabs";
import { formatPct, NetValue, StreakBadge } from "@/components/results";
import { StatTile } from "@/components/stat-tile";
import { duration, fixed1, relativeTime } from "@/lib/format";
import { isPlaylistKey, PLAYLISTS, playlistLabel } from "@/lib/playlists";
import { getDevices, getRecentMatches, getStatMatches, parseQueueFilter, sortPlaylists } from "@/lib/queries";
import { requireUser } from "@/lib/session";
import { getSettings } from "@/lib/settings";
import { currentSession, groupByPlaylist, netSeries, splitSessions, summarize } from "@/lib/stats";

export default function DashboardPage({ searchParams }: PageProps<"/dashboard">) {
  return (
    <Suspense fallback={<DashboardSkeleton />}>
      <Dashboard searchParams={searchParams} />
    </Suspense>
  );
}

async function Dashboard({ searchParams }: { searchParams: PageProps<"/dashboard">["searchParams"] }) {
  const user = await requireUser("/dashboard");
  const queue = parseQueueFilter((await searchParams).queue);
  const [settings, allMatches, devices] = await Promise.all([
    getSettings(user.id),
    getStatMatches(user.id),
    getDevices(user.id),
  ]);

  // Sessions are split on all matches, then filtered by the selected queue.
  const sessions = splitSessions(allMatches, settings.sessionGapMinutes, settings.sessionResetAt);
  const { session, active } = currentSession(sessions, settings.sessionGapMinutes, settings.sessionResetAt);
  const inQueue = (m: { queue: string }) => queue === "ALL" || m.queue === queue;
  const sessionMatches = (session?.matches ?? []).filter(inQueue);
  const sessionSummary = summarize(sessionMatches);
  const sessionByPlaylist = groupByPlaylist(sessionMatches);

  const matches = allMatches.filter(inQueue);
  const byPlaylist = groupByPlaylist(matches);
  const playlists = sortPlaylists([...byPlaylist.keys()]);
  const recent = await getRecentMatches(user.id, { take: 8, queue });
  const qs = queue === "ALL" ? "" : `?queue=${queue.toLowerCase()}`;

  return (
    <div className="grid gap-8">
      <div className="flex flex-wrap items-center justify-between gap-4">
        <div>
          <h1 className="text-2xl font-semibold tracking-tight">Dashboard</h1>
          <p className="text-sm text-muted-foreground">
            {matches.length} matches tracked{queue !== "ALL" ? ` in ${queue.toLowerCase()}` : ""}
          </p>
        </div>
        <QueueTabs />
      </div>

      <NowPlaying
        queue={settings.queue}
        playlistOverride={settings.playlistOverride}
        trackingPaused={settings.trackingPaused}
      />

      {devices.length === 0 && <ClientAlert />}

      {/* ---------------- Session ---------------- */}
      <section className="grid gap-4">
        <div className="flex items-baseline justify-between gap-2">
          <h2 className="text-lg font-semibold">{active || !session ? "Current session" : "Last session"}</h2>
          <span className="text-sm text-muted-foreground">
            {session
              ? `${active ? "Started" : "Ended"} ${relativeTime(active ? session.start : session.end)} · ${duration(session.start, session.end)}`
              : "No games yet. Your next match starts it."}
          </span>
        </div>

        <div className="grid grid-cols-2 gap-3 md:grid-cols-4">
          <StatTile label="Session gain" value={<NetValue net={sessionSummary.net} />} hint="wins minus losses" />
          <StatTile
            label="Record"
            value={`${sessionSummary.wins}–${sessionSummary.losses}`}
            hint={`${formatPct(sessionSummary.winRate)} win rate`}
          />
          <StatTile
            label="Streak"
            value={<StreakBadge streak={sessionSummary.currentStreak} />}
            hint={`Best this session: ${sessionSummary.bestWinStreak}W`}
          />
          <StatTile
            label="Your goals / saves"
            value={`${sessionSummary.totals.goals} / ${sessionSummary.totals.saves}`}
            hint={`${sessionSummary.totals.assists} assists · ${sessionSummary.totals.shots} shots`}
          />
        </div>

        {sessionMatches.length > 0 && (
          <div className="grid gap-4 lg:grid-cols-[1fr_1.2fr]">
            <Card>
              <CardHeader>
                <CardTitle>Session by playlist</CardTitle>
                <CardDescription>Gains in each playlist this session</CardDescription>
              </CardHeader>
              <CardContent className="px-0">
                <Table>
                  <TableHeader>
                    <TableRow>
                      <TableHead className="pl-4">Playlist</TableHead>
                      <TableHead>Record</TableHead>
                      <TableHead>Gain</TableHead>
                      <TableHead className="pr-4">Streak</TableHead>
                    </TableRow>
                  </TableHeader>
                  <TableBody>
                    {sortPlaylists([...sessionByPlaylist.keys()]).map((p) => {
                      const s = summarize(sessionByPlaylist.get(p)!);
                      return (
                        <TableRow key={p}>
                          <TableCell className="pl-4 font-medium">{playlistLabel(p)}</TableCell>
                          <TableCell className="tabular-nums">
                            {s.wins}–{s.losses}
                          </TableCell>
                          <TableCell>
                            <NetValue net={s.net} />
                          </TableCell>
                          <TableCell className="pr-4">
                            <StreakBadge streak={s.currentStreak} />
                          </TableCell>
                        </TableRow>
                      );
                    })}
                  </TableBody>
                </Table>
              </CardContent>
            </Card>
            <Card>
              <CardHeader>
                <CardTitle>Session trend</CardTitle>
                <CardDescription>
                  Net wins after each game · avg {fixed1(sessionSummary.averages?.goals)} goals,{" "}
                  {fixed1(sessionSummary.averages?.saves)} saves per game
                </CardDescription>
              </CardHeader>
              <CardContent>
                <NetChart data={netSeries(sessionMatches)} showPlaylist />
              </CardContent>
            </Card>
          </div>
        )}
      </section>

      {/* ---------------- Playlists ---------------- */}
      <section className="grid gap-4">
        <h2 className="text-lg font-semibold">Playlists</h2>
        {playlists.length === 0 ? (
          <p className="rounded-lg border border-dashed p-6 text-center text-sm text-muted-foreground">
            Nothing here yet. Play an online match and it shows up automatically. Check{" "}
            <Link href="/settings" className="underline underline-offset-4">
              Settings
            </Link>{" "}
            to link the desktop client.
          </p>
        ) : (
          <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
            {playlists.map((p) => {
              const sm = sessionByPlaylist.get(p);
              return (
                <PlaylistCard
                  key={p}
                  playlist={p}
                  summary={summarize(byPlaylist.get(p)!)}
                  sessionNet={sm ? summarize(sm).net : null}
                  sessionMmr={sm ? summarize(sm).mmrChange : null}
                  href={`/playlists/${isPlaylistKey(p) ? PLAYLISTS[p].slug : p.toLowerCase()}${qs}`}
                />
              );
            })}
          </div>
        )}
      </section>

      {/* ---------------- Recent ---------------- */}
      <section className="grid gap-4">
        <div className="flex items-center justify-between">
          <h2 className="text-lg font-semibold">Recent matches</h2>
          <Button asChild variant="ghost" size="sm">
            <Link href="/matches">View all</Link>
          </Button>
        </div>
        <MatchTable matches={recent} />
      </section>
    </div>
  );
}

function DashboardSkeleton() {
  return (
    <div className="grid gap-8">
      <Skeleton className="h-10 w-64" />
      <Skeleton className="h-20 w-full" />
      <div className="grid grid-cols-2 gap-3 md:grid-cols-4">
        {Array.from({ length: 4 }).map((_, i) => (
          <Skeleton key={i} className="h-24" />
        ))}
      </div>
      <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
        {Array.from({ length: 3 }).map((_, i) => (
          <Skeleton key={i} className="h-44" />
        ))}
      </div>
    </div>
  );
}
