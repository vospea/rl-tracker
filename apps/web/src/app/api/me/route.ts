import { db } from "@/lib/db";
import { authenticateDevice, jsonError } from "@/lib/devices";
import { playlistLabel } from "@/lib/playlists";
import { getRecentMatches, getStatMatches } from "@/lib/queries";
import { getSettings } from "@/lib/settings";
import { currentSession, splitSessions, summarize } from "@/lib/stats";

/**
 * For the desktop client: checks its token and returns who it uploads for,
 * plus the current session and last match for its window. Older clients
 * ignore the extra fields.
 */
export async function GET(request: Request) {
  const device = await authenticateDevice(request);
  if (!device) return jsonError(401, "invalid_token", "Link this client again");
  const userId = device.userId;

  const [accounts, settings, matches, [last]] = await Promise.all([
    db.playerAccount.findMany({
      where: { userId },
      select: { primaryId: true, name: true, platform: true, verified: true },
      orderBy: { lastSeenAt: "desc" },
    }),
    getSettings(userId),
    getStatMatches(userId),
    getRecentMatches(userId, { take: 1 }),
  ]);

  // Same session as the dashboard: all queues, split with the user's own settings.
  const sessions = splitSessions(matches, settings.sessionGapMinutes, settings.sessionResetAt);
  const { session, active } = currentSession(sessions, settings.sessionGapMinutes, settings.sessionResetAt);
  const s = session ? summarize(session.matches) : null;

  return Response.json({
    user: { name: device.user.name },
    device: { id: device.id, name: device.name },
    playerAccounts: accounts,
    session:
      session && s
        ? {
            active,
            startedAt: session.start.toISOString(),
            endedAt: session.end.toISOString(),
            games: s.games,
            wins: s.wins,
            losses: s.losses,
            net: s.net,
            streak: s.currentStreak,
            mmrChange: s.mmrChange,
          }
        : null,
    lastMatch: last
      ? {
          won: last.won,
          abandoned: last.abandoned,
          playlist: playlistLabel(last.playlist),
          myScore: last.team === 1 ? last.orangeScore : last.blueScore,
          theirScore: last.team === 1 ? last.blueScore : last.orangeScore,
          overtime: last.overtime,
          mmr: last.mmr,
          mmrChange: last.mmrChange,
          endedAt: last.endedAt.toISOString(),
        }
      : null,
  });
}
