// Pure stat computations. Matches are always passed oldest -> newest.

export type StatMatch = {
  id: string;
  playlist: string;
  queue: string;
  endedAt: Date;
  won: boolean | null;
  abandoned: boolean;
  overtime: boolean;
  me: PlayerLine | null;
  /** Your MMR after the match, read from a scoreboard screenshot. */
  mmr: number | null;
  mmrChange: number | null;
};

export type PlayerLine = {
  score: number;
  goals: number;
  assists: number;
  saves: number;
  shots: number;
  demos: number;
};

export type Streak = { type: "W" | "L"; count: number } | null;

export type Summary = {
  games: number;
  wins: number;
  losses: number;
  net: number;
  winRate: number | null;
  currentStreak: Streak;
  bestWinStreak: number;
  worstLossStreak: number;
  totals: PlayerLine;
  /** Per-game averages over matches where you were identified. */
  averages: PlayerLine | null;
  shootingPct: number | null;
  lastResults: ("W" | "L")[];
  /** MMR after the latest match that has one. */
  mmr: number | null;
  /** Sum of the MMR changes that were read; null when none were. */
  mmrChange: number | null;
};

const ZERO: PlayerLine = { score: 0, goals: 0, assists: 0, saves: 0, shots: 0, demos: 0 };

export function summarize(matches: StatMatch[]): Summary {
  const decided = matches.filter((m) => m.won !== null);
  const wins = decided.filter((m) => m.won).length;
  const losses = decided.length - wins;

  let bestWin = 0;
  let worstLoss = 0;
  let run: Streak = null;
  for (const m of decided) {
    const t = m.won ? "W" : "L";
    run = run && run.type === t ? { type: t, count: run.count + 1 } : { type: t, count: 1 };
    if (t === "W") bestWin = Math.max(bestWin, run.count);
    else worstLoss = Math.max(worstLoss, run.count);
  }

  const totals = { ...ZERO };
  let withMe = 0;
  for (const m of matches) {
    if (!m.me) continue;
    withMe++;
    for (const k of Object.keys(totals) as (keyof PlayerLine)[]) totals[k] += m.me[k];
  }
  const averages = withMe
    ? (Object.fromEntries(
        Object.entries(totals).map(([k, v]) => [k, v / withMe]),
      ) as PlayerLine)
    : null;

  return {
    games: decided.length,
    wins,
    losses,
    net: wins - losses,
    winRate: decided.length ? wins / decided.length : null,
    currentStreak: run,
    bestWinStreak: bestWin,
    worstLossStreak: worstLoss,
    totals,
    averages,
    shootingPct: totals.shots ? totals.goals / totals.shots : null,
    lastResults: decided.slice(-10).map((m) => (m.won ? "W" : "L")),
    mmr: matches.findLast((m) => m.mmr !== null)?.mmr ?? null,
    mmrChange: matches.some((m) => m.mmrChange !== null)
      ? matches.reduce((sum, m) => sum + (m.mmrChange ?? 0), 0)
      : null,
  };
}

/** Cumulative wins minus losses after each decided match. */
export function netSeries(matches: StatMatch[]) {
  let net = 0;
  return matches
    .filter((m) => m.won !== null)
    .map((m, i) => {
      net += m.won ? 1 : -1;
      return { game: i + 1, net, won: !!m.won, endedAt: m.endedAt.toISOString(), playlist: m.playlist };
    });
}

export type Session = {
  index: number;
  start: Date;
  end: Date;
  matches: StatMatch[];
};

/**
 * Splits matches into play sessions: a gap longer than `gapMinutes` between
 * two matches, or a manual "new session" reset, starts a new session.
 */
export function splitSessions(matches: StatMatch[], gapMinutes: number, resetAt: Date | null): Session[] {
  const gapMs = gapMinutes * 60_000;
  const sessions: Session[] = [];
  let cur: Session | null = null;
  for (const m of matches) {
    const crossesReset =
      !!resetAt && !!cur && cur.end.getTime() <= resetAt.getTime() && m.endedAt.getTime() > resetAt.getTime();
    if (!cur || m.endedAt.getTime() - cur.end.getTime() > gapMs || crossesReset) {
      cur = { index: sessions.length + 1, start: m.endedAt, end: m.endedAt, matches: [] };
      sessions.push(cur);
    }
    cur.matches.push(m);
    cur.end = m.endedAt;
  }
  return sessions;
}

/**
 * The session you're in now: the latest one, unless it ended longer ago than
 * the gap or you started a new session since. Returns null for "no games yet".
 */
export function currentSession(sessions: Session[], gapMinutes: number, resetAt: Date | null, now = new Date()) {
  const last = sessions.at(-1);
  if (!last) return { session: null, active: false };
  if (resetAt && last.end.getTime() <= resetAt.getTime()) return { session: null, active: true };
  const active = now.getTime() - last.end.getTime() <= gapMinutes * 60_000;
  return { session: last, active };
}

export function groupByPlaylist(matches: StatMatch[]) {
  const map = new Map<string, StatMatch[]>();
  for (const m of matches) {
    const list = map.get(m.playlist) ?? [];
    list.push(m);
    map.set(m.playlist, list);
  }
  return map;
}
