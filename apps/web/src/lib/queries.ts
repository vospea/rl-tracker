import "server-only";
import { db } from "@/lib/db";
import { getFriendIds } from "@/lib/friends";
import { isPlaylistKey, isQueueKey, PLAYLIST_KEYS, type PlaylistKey } from "@/lib/playlists";
import type { PlayerLine, StatMatch } from "@/lib/stats";

export type QueueFilter = "ALL" | "RANKED" | "CASUAL" | "TOURNAMENT" | "PRIVATE";

export function parseQueueFilter(v: string | string[] | undefined): QueueFilter {
  const s = (Array.isArray(v) ? v[0] : v)?.toUpperCase() ?? "ALL";
  return isQueueKey(s) ? s : "ALL";
}

type Filter = { queue?: QueueFilter; playlist?: PlaylistKey };

function where(userId: string, f: Filter) {
  return {
    userId,
    ...(f.queue && f.queue !== "ALL" ? { queue: f.queue } : {}),
    ...(f.playlist ? { playlist: f.playlist } : {}),
  };
}

type ParticipantStats = {
  score: number | null;
  goals: number | null;
  assists: number | null;
  saves: number | null;
  shots: number | null;
  demos: number | null;
};

/** Your stats line, or null when the client didn't know which player you were. */
function myLine(p: ParticipantStats): PlayerLine | null {
  if (p.goals === null) return null;
  return {
    score: p.score ?? 0,
    goals: p.goals ?? 0,
    assists: p.assists ?? 0,
    saves: p.saves ?? 0,
    shots: p.shots ?? 0,
    demos: p.demos ?? 0,
  };
}

/** A user's matches oldest -> newest, shaped for the stat functions. */
export async function getStatMatches(userId: string, f: Filter = {}) {
  const rows = await db.matchParticipant.findMany({
    where: where(userId, f),
    orderBy: { endedAt: "asc" },
    include: { match: { select: { overtime: true } } },
  });
  return rows.map(
    (r): StatMatch => ({
      id: r.id,
      playlist: r.playlist,
      queue: r.queue,
      endedAt: r.endedAt,
      won: r.won,
      abandoned: r.abandoned,
      overtime: r.match.overtime,
      me: myLine(r),
      mmr: r.mmr,
      mmrChange: r.mmrChange,
    }),
  );
}

export type MatchRow = {
  /** Participant id (what the edit actions change). */
  id: string;
  playlist: string;
  queue: string;
  arena: string | null;
  endedAt: Date;
  won: boolean | null;
  abandoned: boolean;
  overtime: boolean;
  team: number | null;
  blueScore: number;
  orangeScore: number;
  me: PlayerLine | null;
  mmr: number | null;
  mmrChange: number | null;
  /** Friends of the viewer (or the viewer) who uploaded the same match. */
  together: Mate[];
};

/** Someone else in one of the listed matches, as far as the viewer may know. */
export type Mate = {
  id: string;
  name: string;
  image: string | null;
  /** The viewer themselves (on a friend's profile). */
  you: boolean;
  /** Same team as the match's owner; null when either side's team is unknown. */
  teammate: boolean | null;
};

/**
 * `userId`'s matches, newest first. `viewerId` is who is looking (default: the
 * same user): each match lists the viewer and their accepted friends who also
 * uploaded it, and nobody else, so it never shows people the viewer can't already see.
 */
export async function getRecentMatches(
  userId: string,
  f: Filter & { take?: number; viewerId?: string } = {},
): Promise<MatchRow[]> {
  const viewerId = f.viewerId ?? userId;
  const [rows, friendIds] = await Promise.all([
    db.matchParticipant.findMany({
      where: where(userId, f),
      orderBy: { endedAt: "desc" },
      take: f.take,
      include: { match: true },
    }),
    getFriendIds(viewerId),
  ]);

  const visible = new Set([viewerId, ...friendIds]);
  visible.delete(userId);
  const others =
    rows.length && visible.size
      ? await db.matchParticipant.findMany({
          where: { matchId: { in: rows.map((r) => r.matchId) }, userId: { in: [...visible] } },
          select: { matchId: true, team: true, user: { select: { id: true, name: true, image: true } } },
          orderBy: { user: { name: "asc" } },
        })
      : [];
  const byMatch = new Map<string, typeof others>();
  for (const o of others) byMatch.set(o.matchId, [...(byMatch.get(o.matchId) ?? []), o]);

  return rows.map((r) => ({
    id: r.id,
    playlist: r.playlist,
    queue: r.queue,
    arena: r.match.arena,
    endedAt: r.endedAt,
    won: r.won,
    abandoned: r.abandoned,
    overtime: r.match.overtime,
    team: r.team,
    blueScore: r.match.blueScore,
    orangeScore: r.match.orangeScore,
    me: myLine(r),
    mmr: r.mmr,
    mmrChange: r.mmrChange,
    together: (byMatch.get(r.matchId) ?? []).map((o) => ({
      ...o.user,
      you: o.user.id === viewerId,
      teammate: r.team === null || o.team === null ? null : r.team === o.team,
    })),
  }));
}

export async function getPlayerAccounts(userId: string) {
  return db.playerAccount.findMany({
    where: { userId },
    orderBy: { lastSeenAt: "desc" },
    include: { _count: { select: { participations: true } } },
  });
}

export async function getDevices(userId: string) {
  return db.device.findMany({
    where: { userId, revokedAt: null },
    orderBy: { createdAt: "desc" },
    include: { _count: { select: { participations: true } } },
  });
}

export function sortPlaylists(keys: string[]) {
  return [...keys].sort(
    (a, b) =>
      (isPlaylistKey(a) ? PLAYLIST_KEYS.indexOf(a) : 99) - (isPlaylistKey(b) ? PLAYLIST_KEYS.indexOf(b) : 99),
  );
}
