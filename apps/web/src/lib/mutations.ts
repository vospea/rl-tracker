import "server-only";
import { db } from "@/lib/db";
import { findFriendship } from "@/lib/friends";
import { isPlaylistKey, isQueueKey } from "@/lib/playlists";
import { saveSettings } from "@/lib/settings";

/**
 * Everything a signed-in user can change, shared by the website's server
 * actions and the desktop dashboard's API. Each takes the acting user's id and
 * only touches that user's own data. Errors are user-facing messages.
 */

export async function setQueue(userId: string, queue: string) {
  if (!isQueueKey(queue)) throw new Error("Unknown queue");
  await saveSettings(userId, { queue });
}

export async function setPlaylistOverride(userId: string, value: string) {
  if (value !== "AUTO" && !isPlaylistKey(value)) throw new Error("Unknown playlist");
  await saveSettings(userId, { playlistOverride: value });
}

export async function startNewSession(userId: string) {
  await saveSettings(userId, { sessionResetAt: new Date() });
}

export async function setTrackingPaused(userId: string, paused: boolean) {
  await saveSettings(userId, { trackingPaused: !!paused });
}

export async function setSessionGap(userId: string, minutes: number) {
  if (!Number.isFinite(minutes) || minutes < 5 || minutes > 24 * 60) {
    throw new Error("Session gap must be between 5 minutes and 24 hours");
  }
  await saveSettings(userId, { sessionGapMinutes: Math.round(minutes) });
}

/** Fix the playlist/queue of one of your matches. */
export async function updateMatch(userId: string, participantId: string, patch: { playlist?: string; queue?: string }) {
  const data: { playlist?: string; queue?: string } = {};
  if (patch.playlist !== undefined) {
    if (!isPlaylistKey(patch.playlist)) throw new Error("Unknown playlist");
    data.playlist = patch.playlist;
  }
  if (patch.queue !== undefined) {
    if (!isQueueKey(patch.queue)) throw new Error("Unknown queue");
    data.queue = patch.queue;
  }
  const res = await db.matchParticipant.updateMany({ where: { id: participantId, userId }, data });
  if (res.count === 0) throw new Error("Match not found");
}

/** Removes a match from your history (and the match itself once nobody has it). */
export async function deleteMatch(userId: string, participantId: string) {
  await db.$transaction(async (tx) => {
    const p = await tx.matchParticipant.findFirst({ where: { id: participantId, userId } });
    if (!p) throw new Error("Match not found");
    await tx.matchParticipant.delete({ where: { id: p.id } });
    const left = await tx.matchParticipant.count({ where: { matchId: p.matchId } });
    if (left === 0) await tx.match.delete({ where: { id: p.matchId } });
  });
}

/** Unlinks an in-game ID from your account (e.g. one claimed by mistake). */
export async function removePlayerAccount(userId: string, id: string) {
  const res = await db.playerAccount.deleteMany({ where: { id, userId } });
  if (res.count === 0) throw new Error("Not found");
}

/** Revokes a desktop client's token. It has to be linked again to upload. */
export async function revokeDevice(userId: string, id: string) {
  const res = await db.device.updateMany({
    where: { id, userId, revokedAt: null },
    data: { revokedAt: new Date() },
  });
  if (res.count === 0) throw new Error("Not found");
}

/**
 * Sends a friend request. If they already sent you one, this accepts it.
 * Returns what happened, for the message.
 */
export async function sendFriendRequest(userId: string, targetId: string): Promise<"sent" | "accepted" | "already"> {
  if (targetId === userId) throw new Error("That's you");
  const target = await db.user.findUnique({ where: { id: targetId }, select: { id: true } });
  if (!target) throw new Error("User not found");
  const existing = await findFriendship(userId, targetId);
  if (!existing) {
    await db.friendship.create({ data: { requesterId: userId, addresseeId: targetId } });
    return "sent";
  }
  if (existing.status === "PENDING" && existing.addresseeId === userId) {
    await db.friendship.update({ where: { id: existing.id }, data: { status: "ACCEPTED", acceptedAt: new Date() } });
    return "accepted";
  }
  return "already";
}

/** Accepts a request someone sent you. */
export async function acceptFriendRequest(userId: string, id: string) {
  const res = await db.friendship.updateMany({
    where: { id, addresseeId: userId, status: "PENDING" },
    data: { status: "ACCEPTED", acceptedAt: new Date() },
  });
  if (res.count === 0) throw new Error("Request not found");
}

/** Declines a request to you, or cancels one you sent. */
export async function dismissFriendRequest(userId: string, id: string) {
  const res = await db.friendship.deleteMany({
    where: { id, status: "PENDING", OR: [{ requesterId: userId }, { addresseeId: userId }] },
  });
  if (res.count === 0) throw new Error("Request not found");
}

/** Ends a friendship; neither of you sees the other's stats any more. */
export async function removeFriend(userId: string, otherUserId: string) {
  await db.friendship.deleteMany({
    where: {
      status: "ACCEPTED",
      OR: [
        { requesterId: userId, addresseeId: otherUserId },
        { requesterId: otherUserId, addresseeId: userId },
      ],
    },
  });
}
