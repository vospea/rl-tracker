import "server-only";
import { db } from "@/lib/db";
import { isPlaylistKey, isQueueKey, type PlaylistKey, type QueueKey } from "@/lib/playlists";

export type Settings = {
  /** Queue assigned to newly uploaded matches. */
  queue: QueueKey;
  /** Force a playlist for new matches, or "AUTO" to use the detected one. */
  playlistOverride: PlaylistKey | "AUTO";
  /** A gap longer than this between matches starts a new session. */
  sessionGapMinutes: number;
  /** Matches that end after this time belong to a fresh session. */
  sessionResetAt: Date | null;
  trackingPaused: boolean;
};

export async function getSettings(userId: string): Promise<Settings> {
  const row = await db.userSettings.findUnique({ where: { userId } });
  return {
    queue: row && isQueueKey(row.queue) ? row.queue : "RANKED",
    playlistOverride:
      row && (row.playlistOverride === "AUTO" || isPlaylistKey(row.playlistOverride))
        ? (row.playlistOverride as PlaylistKey | "AUTO")
        : "AUTO",
    sessionGapMinutes: row?.sessionGapMinutes ?? 30,
    sessionResetAt: row?.sessionResetAt ?? null,
    trackingPaused: row?.trackingPaused ?? false,
  };
}

export async function saveSettings(userId: string, patch: Partial<Settings>) {
  await db.userSettings.upsert({
    where: { userId },
    create: { userId, ...patch },
    update: patch,
  });
}
