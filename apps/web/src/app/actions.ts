"use server";

import { refresh } from "next/cache";
import { redirect } from "next/navigation";
import { headers } from "next/headers";
import { auth } from "@/lib/auth";
import { db } from "@/lib/db";
import { isPlaylistKey, isQueueKey } from "@/lib/playlists";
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

export async function signOut() {
  await auth.api.signOut({ headers: await headers() });
  redirect("/login");
}
