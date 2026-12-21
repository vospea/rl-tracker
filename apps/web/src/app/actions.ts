"use server";

import { refresh } from "next/cache";
import { redirect } from "next/navigation";
import { headers } from "next/headers";
import { auth } from "@/lib/auth";
import { db } from "@/lib/db";
import { searchUsers } from "@/lib/friends";
import * as m from "@/lib/mutations";

async function userId() {
  const session = await auth.api.getSession({ headers: await headers() });
  if (!session) throw new Error("You're signed out. Reload the page and sign in.");
  return session.user.id;
}

export async function setQueue(queue: string) {
  await m.setQueue(await userId(), queue);
  refresh();
}

export async function setPlaylistOverride(value: string) {
  await m.setPlaylistOverride(await userId(), value);
  refresh();
}

export async function startNewSession() {
  await m.startNewSession(await userId());
  refresh();
}

export async function setTrackingPaused(paused: boolean) {
  await m.setTrackingPaused(await userId(), paused);
  refresh();
}

export async function setSessionGap(minutes: number) {
  await m.setSessionGap(await userId(), minutes);
  refresh();
}

/** Fix the playlist/queue of one of your matches. */
export async function updateMatch(participantId: string, patch: { playlist?: string; queue?: string }) {
  await m.updateMatch(await userId(), participantId, patch);
  refresh();
}

/** Removes a match from your history (and the match itself once nobody has it). */
export async function deleteMatch(participantId: string) {
  await m.deleteMatch(await userId(), participantId);
  refresh();
}

/** Unlinks an in-game ID from your account (e.g. one claimed by mistake). */
export async function removePlayerAccount(id: string) {
  await m.removePlayerAccount(await userId(), id);
  refresh();
}

/** Revokes a desktop client's token. It has to be linked again to upload. */
export async function revokeDevice(id: string) {
  await m.revokeDevice(await userId(), id);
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
  const result = await m.sendFriendRequest(await userId(), targetId);
  refresh();
  return result;
}

/** Accepts a request someone sent you. */
export async function acceptFriendRequest(id: string) {
  await m.acceptFriendRequest(await userId(), id);
  refresh();
}

/** Declines a request to you, or cancels one you sent. */
export async function dismissFriendRequest(id: string) {
  await m.dismissFriendRequest(await userId(), id);
  refresh();
}

/** Ends a friendship; neither of you sees the other's stats any more. */
export async function removeFriend(otherUserId: string) {
  await m.removeFriend(await userId(), otherUserId);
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
