import "server-only";
import { Prisma } from "@/generated/prisma/client";
import { db } from "@/lib/db";
import { getSettings } from "@/lib/settings";
import type { MatchSummaryV1 } from "./schema";

export type IdentityStatus =
  /** The reported "me" ID is now linked to your account. */
  | "claimed"
  /** The ID was already yours. */
  | "linked"
  /** Another account owns this ID: your stats weren't attached. */
  | "claimed_by_other"
  /** The client didn't say who you are and no linked ID was in the match. */
  | "unknown";

export type RecordResult = {
  status: "recorded" | "updated" | "duplicate" | "paused";
  matchId?: string;
  won?: boolean | null;
  playlist?: string;
  identity?: { status: IdentityStatus; primaryId?: string };
};

/**
 * Stores one uploaded match for the device's user.
 * - The match row is shared: friends in the same lobby upload the same guid.
 * - Each user gets one participant row; uploads are idempotent, except that a
 *   full result replaces an earlier "left early" one (rejoined match).
 * - Only the uploader's own player line is kept; other players aren't stored.
 */
export async function recordMatch(
  device: { id: string; userId: string },
  m: MatchSummaryV1,
): Promise<RecordResult> {
  const userId = device.userId;
  const settings = await getSettings(userId);
  if (settings.trackingPaused) return { status: "paused" };

  // ----- who are you in this match? ---------------------------------------
  const owned = await db.playerAccount.findMany({ where: { userId }, select: { primaryId: true } });
  const ownedIds = new Set(owned.map((a) => a.primaryId));
  let me = m.players.find((p) => p.isMe) ?? m.players.find((p) => ownedIds.has(p.primaryId));
  let identity: RecordResult["identity"] = { status: "unknown" };
  let playerAccountId: string | null = null;

  if (me) {
    const account = await db.playerAccount.findUnique({ where: { primaryId: me.primaryId } });
    if (!account) {
      const created = await db.playerAccount
        .create({
          data: {
            userId,
            primaryId: me.primaryId,
            platform: me.primaryId.split("|")[0] || "Unknown",
            name: me.name,
          },
        })
        .catch(() => null); // lost a race with another account
      if (created) {
        playerAccountId = created.id;
        identity = { status: "claimed", primaryId: me.primaryId };
      } else {
        identity = { status: "claimed_by_other", primaryId: me.primaryId };
        me = undefined;
      }
    } else if (account.userId === userId) {
      await db.playerAccount.update({
        where: { id: account.id },
        data: { name: me.name, lastSeenAt: new Date() },
      });
      playerAccountId = account.id;
      identity = { status: "linked", primaryId: me.primaryId };
    } else {
      identity = { status: "claimed_by_other", primaryId: me.primaryId };
      me = undefined;
    }
  }

  const team = me?.teamNum ?? m.localTeam;
  const won = m.abandoned ? false : team !== null && m.winnerTeam !== null ? team === m.winnerTeam : null;
  const playlist = settings.playlistOverride === "AUTO" ? m.playlist : settings.playlistOverride;

  // ----- store ------------------------------------------------------------
  const result = await withUniqueRetry(() =>
    db.$transaction(async (tx) => {
      let match = await tx.match.findUnique({ where: { guid: m.guid } });
      if (!match) {
        match = await tx.match.create({
          data: {
            guid: m.guid,
            playlist: m.playlist,
            arena: m.arena,
            teamSize: m.teamSize,
            startedAt: m.startedAt,
            endedAt: m.endedAt,
            overtime: m.overtime,
            winnerTeam: m.winnerTeam,
            blueScore: m.blueScore,
            orangeScore: m.orangeScore,
          },
        });
      } else if (match.winnerTeam === null && m.winnerTeam !== null) {
        // First upload was from someone who left early; this one saw the end.
        match = await tx.match.update({
          where: { id: match.id },
          data: {
            winnerTeam: m.winnerTeam,
            blueScore: m.blueScore,
            orangeScore: m.orangeScore,
            overtime: m.overtime,
            endedAt: m.endedAt,
            teamSize: Math.max(match.teamSize, m.teamSize),
          },
        });
      }

      const prev = await tx.matchParticipant.findUnique({
        where: { matchId_userId: { matchId: match.id, userId } },
      });
      if (prev && (!prev.abandoned || m.abandoned)) {
        // Same match again, now with MMR (a later screenshot): fill it in.
        if (prev.mmr == null && me?.mmr != null) {
          await tx.matchParticipant.update({
            where: { id: prev.id },
            data: { mmr: me.mmr, mmrChange: me.mmrChange ?? null },
          });
          return { status: "updated" as const, matchId: match.id, won: prev.won, playlist: prev.playlist };
        }
        return { status: "duplicate" as const, matchId: match.id, won: prev.won, playlist: prev.playlist };
      }

      const data = {
        deviceId: device.id,
        playerAccountId,
        playlist,
        queue: settings.queue,
        team,
        won,
        abandoned: m.abandoned,
        endedAt: m.endedAt,
        score: me?.score ?? null,
        goals: me?.goals ?? null,
        shots: me?.shots ?? null,
        assists: me?.assists ?? null,
        saves: me?.saves ?? null,
        demos: me?.demos ?? null,
        touches: me?.touches ?? null,
        mmr: me?.mmr ?? null,
        mmrChange: me?.mmrChange ?? null,
      };
      if (prev) {
        // Rejoined a match you'd left: keep your playlist/queue choice.
        await tx.matchParticipant.update({
          where: { id: prev.id },
          data: { ...data, playlist: prev.playlist, queue: prev.queue },
        });
        return { status: "updated" as const, matchId: match.id, won, playlist: prev.playlist };
      }
      await tx.matchParticipant.create({ data: { ...data, matchId: match.id, userId } });
      return { status: "recorded" as const, matchId: match.id, won, playlist };
    }),
  );

  return { ...result, identity };
}

/** Two friends uploading the same new match at once: the loser retries. */
async function withUniqueRetry<T>(fn: () => Promise<T>): Promise<T> {
  try {
    return await fn();
  } catch (e) {
    if (e instanceof Prisma.PrismaClientKnownRequestError && e.code === "P2002") return fn();
    throw e;
  }
}
