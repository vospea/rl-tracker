import { Suspense } from "react";
import Link from "next/link";
import type { Metadata } from "next";
import { UserPlusIcon } from "lucide-react";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { Skeleton } from "@/components/ui/skeleton";
import { AddFriend, RequestActions } from "@/components/friends";
import { FriendsTabs } from "@/components/friends-tabs";
import { Leaderboard, type LeaderboardRow } from "@/components/leaderboard";
import { QueueTabs } from "@/components/queue-tabs";
import { formatPct, NetValue, ResultChips, StreakBadge } from "@/components/results";
import { UserAvatar } from "@/components/user-avatar";
import { relativeTime } from "@/lib/format";
import { getFriendships, getProfileUser, type FriendUser } from "@/lib/friends";
import { getStatMatches, parseQueueFilter, type QueueFilter } from "@/lib/queries";
import { requireUser } from "@/lib/session";
import { summarize } from "@/lib/stats";

export const metadata: Metadata = { title: "Friends · RL Tracker" };

export default function FriendsPage(props: PageProps<"/friends">) {
  return (
    <Suspense fallback={<FriendsSkeleton />}>
      <Friends {...props} />
    </Suspense>
  );
}

type Overview = { row: LeaderboardRow; lastResults: ("W" | "L")[]; lastPlayed: Date | null };

async function overview(user: FriendUser, isMe: boolean, queue: QueueFilter): Promise<Overview> {
  const matches = await getStatMatches(user.id, { queue });
  const s = summarize(matches);
  return {
    row: {
      id: user.id,
      name: user.name,
      image: user.image,
      online: user.online,
      isMe,
      games: s.games,
      wins: s.wins,
      losses: s.losses,
      net: s.net,
      winRate: s.winRate,
      streak: s.currentStreak,
      bestWinStreak: s.bestWinStreak,
      goals: s.totals.goals,
      assists: s.totals.assists,
      saves: s.totals.saves,
      shots: s.totals.shots,
      score: s.totals.score,
      mmrChange: s.mmrChange,
    },
    lastResults: s.lastResults.slice(-5),
    lastPlayed: matches.at(-1)?.endedAt ?? null,
  };
}

async function Friends({ searchParams }: PageProps<"/friends">) {
  const user = await requireUser("/friends");
  const queue = parseQueueFilter((await searchParams).queue);
  const [{ friends, incoming, outgoing }, me] = await Promise.all([getFriendships(user.id), getProfileUser(user.id)]);
  const [mine, ...theirs] = await Promise.all([
    overview(me ?? { id: user.id, name: user.name, image: user.image ?? null, online: false }, true, queue),
    ...friends.map((f) => overview(f, false, queue)),
  ]);

  const friendsTab = (
    <div className="grid gap-8">
      {theirs.length === 0 ? (
        <div className="grid justify-items-center gap-3 rounded-xl border border-dashed p-10 text-center">
          <p className="text-sm text-muted-foreground">
            No friends yet. Send a request to compare stats and see each other&apos;s matches.
          </p>
          <Button asChild size="sm">
            <Link href="/friends?tab=requests">
              <UserPlusIcon /> Add a friend
            </Link>
          </Button>
        </div>
      ) : (
        <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
          {theirs.map((o) => (
            <FriendCard key={o.row.id} {...o} />
          ))}
        </div>
      )}

      <section className="grid gap-4">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <h2 className="text-lg font-semibold">Leaderboard</h2>
          <QueueTabs />
        </div>
        <Leaderboard rows={[mine.row, ...theirs.map((o) => o.row)]} />
        <p className="text-xs text-muted-foreground">
          Goals, saves and points count matches where the client knew which player you were. MMR ± only counts
          matches with a scoreboard screenshot.
        </p>
      </section>
    </div>
  );

  const requestsTab = (
    <Card className="overflow-visible">
      <CardHeader>
        <CardTitle>Friend requests</CardTitle>
        <CardDescription>
          Search by name to send a request. Once they accept, you both see each other&apos;s stats and matches.
        </CardDescription>
      </CardHeader>
      <CardContent className="grid gap-6">
        <AddFriend />

        <RequestList title="Received" empty="No requests waiting on you.">
          {incoming.map((r) => (
            <li key={r.id} className="flex items-center gap-3 px-1 py-1.5">
              <UserAvatar name={r.user.name} image={r.user.image} />
              <div className="grid flex-1 leading-tight">
                <span className="truncate font-medium">{r.user.name}</span>
                <span className="text-xs text-muted-foreground">Sent you a request {relativeTime(r.createdAt)}</span>
              </div>
              <RequestActions id={r.id} name={r.user.name} incoming />
            </li>
          ))}
        </RequestList>

        <RequestList title="Sent" empty="No requests waiting on others.">
          {outgoing.map((r) => (
            <li key={r.id} className="flex items-center gap-3 px-1 py-1.5">
              <UserAvatar name={r.user.name} image={r.user.image} />
              <div className="grid flex-1 leading-tight">
                <span className="truncate font-medium">{r.user.name}</span>
                <span className="text-xs text-muted-foreground">Waiting for them to accept · {relativeTime(r.createdAt)}</span>
              </div>
              <RequestActions id={r.id} name={r.user.name} incoming={false} />
            </li>
          ))}
        </RequestList>
      </CardContent>
    </Card>
  );

  return (
    <div className="grid gap-6">
      <div>
        <h1 className="text-2xl font-semibold tracking-tight">Friends</h1>
        <p className="text-sm text-muted-foreground">
          {friends.length === 0
            ? "Add friends to compare stats and see each other's matches."
            : `You and ${friends.length} friend${friends.length === 1 ? "" : "s"}`}
        </p>
      </div>
      <FriendsTabs requests={incoming.length} friends={friendsTab} requestsTab={requestsTab} />
    </div>
  );
}

/** One friend at a glance: status, record and form. Links to their profile. */
function FriendCard({ row, lastResults, lastPlayed }: Overview) {
  return (
    <Card className="relative transition-colors hover:ring-foreground/25">
      <CardHeader className="flex items-center gap-3">
        <UserAvatar name={row.name} image={row.image} online={row.online} className="size-10" />
        <div className="grid min-w-0 leading-tight">
          <CardTitle className="truncate">
            <Link href={`/friends/${row.id}`} className="after:absolute after:inset-0">
              {row.name}
            </Link>
          </CardTitle>
          <CardDescription className="text-xs">
            {row.online ? (
              <span className="text-win">Online</span>
            ) : lastPlayed ? (
              `Last played ${relativeTime(lastPlayed)}`
            ) : (
              "No matches yet"
            )}
          </CardDescription>
        </div>
      </CardHeader>
      <CardContent className="grid gap-4">
        <div className="grid grid-cols-3 gap-2 text-sm">
          <div className="grid gap-0.5">
            <span className="text-xs text-muted-foreground">Record</span>
            <span className="font-medium tabular-nums">
              {row.wins}–{row.losses}
              <span className="ml-1.5 text-xs font-normal text-muted-foreground">{formatPct(row.winRate)}</span>
            </span>
          </div>
          <div className="grid gap-0.5">
            <span className="text-xs text-muted-foreground">Net</span>
            <NetValue net={row.net} className="font-medium" />
          </div>
          <div className="grid gap-0.5">
            <span className="text-xs text-muted-foreground">Streak</span>
            <StreakBadge streak={row.streak} />
          </div>
        </div>
        <div className="flex items-center justify-between gap-2">
          <ResultChips results={lastResults} />
          <span className="text-xs whitespace-nowrap text-muted-foreground">
            {row.goals} goals · {row.saves} saves
          </span>
        </div>
      </CardContent>
    </Card>
  );
}

function RequestList({ title, empty, children }: { title: string; empty: string; children: React.ReactNode[] }) {
  return (
    <section className="grid gap-1.5">
      <h3 className="flex items-center gap-2 text-sm font-medium">
        {title}
        <span className="text-xs font-normal text-muted-foreground tabular-nums">{children.length}</span>
      </h3>
      {children.length === 0 ? (
        <p className="rounded-lg border border-dashed px-3 py-4 text-center text-sm text-muted-foreground">{empty}</p>
      ) : (
        <ul className="grid divide-y rounded-lg border px-2">{children}</ul>
      )}
    </section>
  );
}

function FriendsSkeleton() {
  return (
    <div className="grid gap-6">
      <Skeleton className="h-12 w-72" />
      <Skeleton className="h-8 w-48" />
      <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
        {Array.from({ length: 3 }).map((_, i) => (
          <Skeleton key={i} className="h-40" />
        ))}
      </div>
      <Skeleton className="h-64 w-full" />
    </div>
  );
}
