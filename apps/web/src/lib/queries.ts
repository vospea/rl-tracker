import "server-only";
import { db } from "@/lib/db";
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
};

export async function getRecentMatches(userId: string, f: Filter & { take?: number } = {}): Promise<MatchRow[]> {
  const rows = await db.matchParticipant.findMany({
    where: where(userId, f),
    orderBy: { endedAt: "desc" },
    take: f.take,
    include: { match: true },
  });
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
