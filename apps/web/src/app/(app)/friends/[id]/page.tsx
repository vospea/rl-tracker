import { Suspense } from "react";
import Link from "next/link";
import { notFound } from "next/navigation";
import { ArrowLeftIcon, ChevronRightIcon } from "lucide-react";
import { Badge } from "@/components/ui/badge";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Skeleton } from "@/components/ui/skeleton";
import { RemoveFriendButton } from "@/components/friends";
import { MatchTable } from "@/components/match-table";
import { NetChart } from "@/components/net-chart";
import { QueueTabs } from "@/components/queue-tabs";
import { formatPct, MmrChange, NetValue, ResultChips, StreakBadge } from "@/components/results";
import { UserAvatar } from "@/components/user-avatar";
import { duration, fixed1, relativeTime } from "@/lib/format";
import { findFriendship, gamesTogether, getProfileUser } from "@/lib/friends";
import { isPlaylistKey, playlistCode, playlistLabel, PLAYLISTS } from "@/lib/playlists";
import { getRecentMatches, getStatMatches, parseQueueFilter, sortPlaylists } from "@/lib/queries";
import { requireUser } from "@/lib/session";
import { getSettings } from "@/lib/settings";
import { currentSession, groupByPlaylist, netSeries, splitSessions, summarize, type Summary } from "@/lib/stats";
import { cn } from "@/lib/utils";

export default function ProfilePage(props: PageProps<"/friends/[id]">) {
  return (
    <Suspense fallback={<ProfileSkeleton />}>
      <Profile {...props} />
    </Suspense>
  );
}

async function Profile({ params, searchParams }: PageProps<"/friends/[id]">) {
  const { id } = await params;
  const viewer = await requireUser(`/friends/${id}`);
  const isMe = viewer.id === id;
  const [person, friendship] = await Promise.all([
    getProfileUser(id),
    isMe ? null : findFriendship(viewer.id, id),
  ]);
  // Only you and your friends; anyone else looks like a missing page.
  if (!person || (!isMe && friendship?.status !== "ACCEPTED")) notFound();

  const queue = parseQueueFilter((await searchParams).queue);
  const [settings, allMatches, recent, together] = await Promise.all([
    getSettings(id),
    getStatMatches(id),
    getRecentMatches(id, { take: 25, queue, viewerId: viewer.id }),
    isMe ? null : gamesTogether(viewer.id, id),
  ]);
  const inQueue = (m: { queue: string }) => queue === "ALL" || m.queue === queue;
  const matches = allMatches.filter(inQueue);
  const s = summarize(matches);

  // Their last session, split with their own session settings.
  const sessions = splitSessions(allMatches, settings.sessionGapMinutes, settings.sessionResetAt);
  const { session, active } = currentSession(sessions, settings.sessionGapMinutes, settings.sessionResetAt);
  const sessionMatches = (session?.matches ?? []).filter(inQueue);
  const ss = summarize(sessionMatches);

  const byPlaylist = groupByPlaylist(matches);
  const playlists = sortPlaylists([...byPlaylist.keys()]);
  const qs = queue === "ALL" ? "" : `?queue=${queue.toLowerCase()}`;
  const last = allMatches.at(-1);
  const first = person.name.split(/\s+/)[0];

  return (
    <div className="grid gap-6">
      {/* ---------------- Header ---------------- */}
      <div className="grid gap-5">
        {!isMe && (
          <Link
            href="/friends"
            className="inline-flex w-fit items-center gap-1 text-sm text-muted-foreground hover:text-foreground"
          >
            <ArrowLeftIcon className="size-3.5" /> Friends
          </Link>
        )}
        <div className="flex flex-wrap items-center gap-4">
          <UserAvatar name={person.name} image={person.image} online={person.online} className="size-16 text-lg" />
          <div className="grid flex-1 gap-1">
            <h1 className="flex items-center gap-2 text-2xl font-semibold tracking-tight">
              {person.name}
              {isMe && <Badge variant="secondary">You</Badge>}
            </h1>
            <p className="text-sm text-muted-foreground">
              {person.online ? (
                <span className="font-medium text-win">Playing now</span>
              ) : last ? (
                `Last played ${relativeTime(last.endedAt)}`
              ) : (
                "No matches yet"
              )}
              {friendship?.acceptedAt &&
                ` · Friends since ${friendship.acceptedAt.toLocaleDateString(undefined, { month: "short", day: "numeric", year: "numeric" })}`}
            </p>
          </div>
          {!isMe && <RemoveFriendButton id={person.id} name={person.name} />}
        </div>
        <QueueTabs />
      </div>

      {/* ---------------- The four numbers that matter ---------------- */}
      <Card className="overflow-hidden py-0">
        <div className="grid grid-cols-2 gap-px bg-border md:grid-cols-4">
          <Headline label="Record" value={s.games ? `${s.wins}–${s.losses}` : "—"}>
            {s.games} games · {formatPct(s.winRate)} won
          </Headline>
          <Headline label="Streak" value={
              <span className="[&>span]:text-2xl [&_svg]:size-5">
                <StreakBadge streak={s.currentStreak} />
              </span>
            }>
            Best {s.bestWinStreak}W · worst {s.worstLossStreak}L
          </Headline>
          <Headline label="MMR" value={s.mmr ?? "—"}>
            {s.mmrChange === null ? "No scoreboard read yet" : <><MmrChange change={s.mmrChange} /> overall</>}
          </Headline>
          {together ? (
            <Headline label="With you" value={together.games ? `${together.games} games` : "—"}>
              {together.teammates
                ? `${together.winsTogether}–${together.teammates - together.winsTogether} as teammates`
                : "No shared matches yet"}
            </Headline>
          ) : (
            <Headline label="Net" value={<NetValue net={s.net} />}>
              Wins minus losses
            </Headline>
          )}
        </div>
      </Card>

      <div className="grid gap-6 lg:grid-cols-[minmax(0,1fr)_320px]">
        {/* ---------------- Session ---------------- */}
        <div className="grid min-w-0">
          {sessionMatches.length > 0 && session && (
            <Card className="h-full">
              <CardHeader className="flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1">
                <CardTitle>{active ? "Current session" : "Last session"}</CardTitle>
                <span className="text-sm text-muted-foreground">
                  {active ? `Started ${relativeTime(session.start)}` : `Ended ${relativeTime(session.end)}`} ·{" "}
                  {duration(session.start, session.end)}
                </span>
              </CardHeader>
              <CardContent className="grid flex-1 grid-cols-[minmax(0,1fr)] grid-rows-[auto_1fr] gap-5">
                <dl className="flex flex-wrap gap-x-8 gap-y-3">
                  <Inline label="Net">
                    <NetValue net={ss.net} />
                  </Inline>
                  <Inline label="Record">
                    {ss.wins}–{ss.losses}
                  </Inline>
                  <Inline label="Streak">
                    <StreakBadge streak={ss.currentStreak} />
                  </Inline>
                  {ss.mmrChange !== null && (
                    <Inline label="MMR">
                      <MmrChange change={ss.mmrChange} />
                    </Inline>
                  )}
                  <Inline label="Goals · saves">
                    {ss.totals.goals} · {ss.totals.saves}
                  </Inline>
                </dl>
                <NetChart data={netSeries(sessionMatches)} showPlaylist className="h-full min-h-56" />
              </CardContent>
            </Card>
          )}
          {sessionMatches.length === 0 && (
            <Card>
              <CardContent className="py-6 text-center text-sm text-muted-foreground">
                No session to show{queue === "ALL" ? "" : " in this queue"} yet.
              </CardContent>
            </Card>
          )}
        </div>

        {/* ---------------- Side column ---------------- */}
        <div className="grid content-start gap-6">
          <Card className="gap-0 py-0">
            <CardHeader className="border-b py-4">
              <CardTitle>Playlists</CardTitle>
            </CardHeader>
            {playlists.length === 0 ? (
              <p className="p-4 text-sm text-muted-foreground">
                {isMe ? "You haven't" : `${first} hasn't`} played any matches here yet.
              </p>
            ) : (
              <ul className="divide-y">
                {playlists.map((p) => (
                  <PlaylistRow
                    key={p}
                    playlist={p}
                    summary={summarize(byPlaylist.get(p)!)}
                    href={
                      isMe ? `/playlists/${isPlaylistKey(p) ? PLAYLISTS[p].slug : p.toLowerCase()}${qs}` : undefined
                    }
                  />
                ))}
              </ul>
            )}
          </Card>

          <Card className="gap-0 py-0">
            <CardHeader className="border-b py-4">
              <CardTitle>Career</CardTitle>
            </CardHeader>
            <dl className="divide-y text-sm">
              <StatRow label="Goals" total={s.totals.goals} avg={s.averages?.goals} />
              <StatRow label="Assists" total={s.totals.assists} avg={s.averages?.assists} />
              <StatRow label="Saves" total={s.totals.saves} avg={s.averages?.saves} />
              <StatRow label="Shots" total={s.totals.shots} avg={s.averages?.shots} />
              <StatRow label="Demos" total={s.totals.demos} avg={s.averages?.demos} />
              <StatRow
                label="Points"
                total={s.totals.score}
                avgText={s.averages ? `${Math.round(s.averages.score)} / game` : undefined}
              />
              <div className="flex items-baseline justify-between px-4 py-2.5">
                <dt className="text-muted-foreground">Shot accuracy</dt>
                <dd className="font-medium tabular-nums">{formatPct(s.shootingPct)}</dd>
              </div>
            </dl>
          </Card>
        </div>
      </div>

      <section className="grid gap-3">
        <h2 className="font-semibold">Recent matches</h2>
        <MatchTable matches={recent} />
      </section>
    </div>
  );
}

/** One of the four headline numbers. */
function Headline({ label, value, children }: { label: string; value: React.ReactNode; children: React.ReactNode }) {
  return (
    <div className="grid content-start gap-1 bg-card p-4 sm:p-5">
      <span className="text-xs font-medium text-muted-foreground">{label}</span>
      <span className="text-2xl font-semibold tracking-tight tabular-nums">{value}</span>
      <span className="text-xs text-muted-foreground">{children}</span>
    </div>
  );
}

function Inline({ label, children }: { label: string; children: React.ReactNode }) {
  return (
    <div className="grid gap-0.5">
      <dt className="text-xs text-muted-foreground">{label}</dt>
      <dd className="text-lg font-semibold tabular-nums">{children}</dd>
    </div>
  );
}

function StatRow({ label, total, avg, avgText }: { label: string; total: number; avg?: number; avgText?: string }) {
  const per = avgText ?? (avg === undefined ? undefined : `${fixed1(avg)} / game`);
  return (
    <div className="flex items-baseline justify-between gap-3 px-4 py-2.5">
      <dt className="text-muted-foreground">{label}</dt>
      <dd className="flex items-baseline gap-2 tabular-nums">
        {per && <span className="text-xs text-muted-foreground">{per}</span>}
        <span className="w-14 text-right font-medium">{total.toLocaleString("en-US")}</span>
      </dd>
    </div>
  );
}

function PlaylistRow({ playlist, summary, href }: { playlist: string; summary: Summary; href?: string }) {
  const short = isPlaylistKey(playlist) ? PLAYLISTS[playlist].short : "";
  const body = (
    <>
      <span className="flex size-8 shrink-0 items-center justify-center rounded-md bg-muted font-mono text-xs font-semibold">
        {playlistCode(playlist)}
      </span>
      <div className="grid min-w-0 flex-1 gap-1">
        <div className="flex items-baseline justify-between gap-2">
          <span className="truncate font-medium">{playlistLabel(playlist)}</span>
          <span className="text-sm font-semibold tabular-nums">
            {summary.mmr ?? "—"}
            {summary.mmr !== null && <span className="ml-1 text-xs font-normal text-muted-foreground">MMR</span>}
          </span>
        </div>
        <div className="flex items-center justify-between gap-2 text-xs text-muted-foreground">
          <span>
            {short && `${short} · `}
            {summary.wins}–{summary.losses}
          </span>
          <ResultChips results={summary.lastResults.slice(-5)} className="gap-0.5 [&>span]:size-4 [&>span]:text-[9px]" />
        </div>
      </div>
      {href && <ChevronRightIcon className="size-4 shrink-0 text-muted-foreground" aria-hidden />}
    </>
  );
  const row = "flex items-center gap-3 px-4 py-3";
  return (
    <li>
      {href ? (
        <Link href={href} className={cn(row, "transition-colors hover:bg-muted/50")}>
          {body}
        </Link>
      ) : (
        <div className={row}>{body}</div>
      )}
    </li>
  );
}

function ProfileSkeleton() {
  return (
    <div className="grid gap-6">
      <div className="flex items-center gap-4">
        <Skeleton className="size-16 rounded-full" />
        <Skeleton className="h-8 w-48" />
      </div>
      <Skeleton className="h-24 w-full" />
      <div className="grid gap-6 lg:grid-cols-[minmax(0,1fr)_320px]">
        <Skeleton className="h-80" />
        <Skeleton className="h-80" />
      </div>
    </div>
  );
}
