"use server";

import { refresh } from "next/cache";
import { redirect } from "next/navigation";
import { headers } from "next/headers";
import { auth } from "@/lib/auth";
import { db } from "@/lib/db";
import { isPlaylistKey, isQueueKey } from "@/lib/playlists";
import { findFriendship, searchUsers } from "@/lib/friends";
import { saveSettings } from "@/lib/settings";

async function userId() {
  const session = await auth.api.getSession({ headers: await headers() });
  if (!session) throw new Error("You're signed out. Reload the page and sign in.");
  return session.user.id;
}

export async function setQueue(queue: string) {
  if (!isQueueKey(queue)) throw new Error("Unknown queue");
  await saveSettings(await userId(), { queue });
  refresh();
}

export async function setPlaylistOverride(value: string) {
  if (value !== "AUTO" && !isPlaylistKey(value)) throw new Error("Unknown playlist");
  await saveSettings(await userId(), { playlistOverride: value });
  refresh();
}

export async function startNewSession() {
  await saveSettings(await userId(), { sessionResetAt: new Date() });
  refresh();
}

export async function setTrackingPaused(paused: boolean) {
  await saveSettings(await userId(), { trackingPaused: paused });
  refresh();
}

export async function setSessionGap(minutes: number) {
  if (!Number.isFinite(minutes) || minutes < 5 || minutes > 24 * 60) {
    throw new Error("Session gap must be between 5 minutes and 24 hours");
  }
  await saveSettings(await userId(), { sessionGapMinutes: Math.round(minutes) });
  refresh();
}

/** Fix the playlist/queue of one of your matches. */
export async function updateMatch(participantId: string, patch: { playlist?: string; queue?: string }) {
  const data: { playlist?: string; queue?: string } = {};
  if (patch.playlist !== undefined) {
    if (!isPlaylistKey(patch.playlist)) throw new Error("Unknown playlist");
    data.playlist = patch.playlist;
  }
  if (patch.queue !== undefined) {
    if (!isQueueKey(patch.queue)) throw new Error("Unknown queue");
    data.queue = patch.queue;
  }
  const res = await db.matchParticipant.updateMany({ where: { id: participantId, userId: await userId() }, data });
  if (res.count === 0) throw new Error("Match not found");
  refresh();
}

/** Removes a match from your history (and the match itself once nobody has it). */
export async function deleteMatch(participantId: string) {
  const uid = await userId();
  await db.$transaction(async (tx) => {
    const p = await tx.matchParticipant.findFirst({ where: { id: participantId, userId: uid } });
    if (!p) throw new Error("Match not found");
    await tx.matchParticipant.delete({ where: { id: p.id } });
    const left = await tx.matchParticipant.count({ where: { matchId: p.matchId } });
    if (left === 0) await tx.match.delete({ where: { id: p.matchId } });
  });
  refresh();
}

/** Unlinks an in-game ID from your account (e.g. one claimed by mistake). */
export async function removePlayerAccount(id: string) {
  const res = await db.playerAccount.deleteMany({ where: { id, userId: await userId() } });
  if (res.count === 0) throw new Error("Not found");
  refresh();
}

/** Revokes a desktop client's token. It has to be linked again to upload. */
export async function revokeDevice(id: string) {
  const res = await db.device.updateMany({
    where: { id, userId: await userId(), revokedAt: null },
    data: { revokedAt: new Date() },
  });
  if (res.count === 0) throw new Error("Not found");
  refresh();
}

// ---------------------------------------------------------------- friends

/** People to add, by name (at least 2 letters). */
export async function findPeople(query: string) {
  return searchUsers(await userId(), String(query).slice(0, 64));
}

/**
 * Sends a friend request. If they already sent you one, this accepts it.
 * Returns what happened, for the message.
 */
export async function sendFriendRequest(targetId: string): Promise<"sent" | "accepted" | "already"> {
  const uid = await userId();
  if (targetId === uid) throw new Error("That's you");
  const target = await db.user.findUnique({ where: { id: targetId }, select: { id: true } });
  if (!target) throw new Error("User not found");
  const existing = await findFriendship(uid, targetId);
  let result: "sent" | "accepted" | "already" = "already";
  if (!existing) {
    await db.friendship.create({ data: { requesterId: uid, addresseeId: targetId } });
    result = "sent";
  } else if (existing.status === "PENDING" && existing.addresseeId === uid) {
    await db.friendship.update({ where: { id: existing.id }, data: { status: "ACCEPTED", acceptedAt: new Date() } });
    result = "accepted";
  }
  refresh();
  return result;
}

/** Accepts a request someone sent you. */
export async function acceptFriendRequest(id: string) {
  const res = await db.friendship.updateMany({
    where: { id, addresseeId: await userId(), status: "PENDING" },
    data: { status: "ACCEPTED", acceptedAt: new Date() },
  });
  if (res.count === 0) throw new Error("Request not found");
  refresh();
}

/** Declines a request to you, or cancels one you sent. */
export async function dismissFriendRequest(id: string) {
  const uid = await userId();
  const res = await db.friendship.deleteMany({
    where: { id, status: "PENDING", OR: [{ requesterId: uid }, { addresseeId: uid }] },
  });
  if (res.count === 0) throw new Error("Request not found");
  refresh();
}

/** Ends a friendship; neither of you sees the other's stats any more. */
export async function removeFriend(otherUserId: string) {
  const uid = await userId();
  await db.friendship.deleteMany({
    where: {
      status: "ACCEPTED",
      OR: [
        { requesterId: uid, addresseeId: otherUserId },
        { requesterId: otherUserId, addresseeId: uid },
      ],
    },
  });
  refresh();
}

export async function signOut() {
  await auth.api.signOut({ headers: await headers() });
  redirect("/login");
}

/** What the user types to confirm deleting their account. */
const DELETE_CONFIRMATION = "DELETE";

/**
 * Deletes the signed-in user and everything stored about them: sign-ins, PCs,
 * in-game IDs, matches, settings and friendships (all cascade from the user).
 * Shared match rows that nobody else uploaded go too. Signs out first, so the
 * session cookie is cleared in the same response.
 */
export async function deleteAccount(confirmation: string) {
  if (confirmation.trim().toUpperCase() !== DELETE_CONFIRMATION) {
    throw new Error(`Type ${DELETE_CONFIRMATION} to confirm.`);
  }
  const h = await headers();
  const session = await auth.api.getSession({ headers: h });
  if (!session) throw new Error("You're signed out. Reload the page and sign in.");
  const id = session.user.id;

  await auth.api.signOut({ headers: h });
  await db.$transaction(async (tx) => {
    const mine = await tx.matchParticipant.findMany({ where: { userId: id }, select: { matchId: true } });
    await tx.user.delete({ where: { id } });
    await tx.match.deleteMany({
      where: { id: { in: mine.map((m) => m.matchId) }, participants: { none: {} } },
    });
  });
}
