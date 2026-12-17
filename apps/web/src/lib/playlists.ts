export const PLAYLISTS = {
  DUEL: { label: "Duel", short: "1v1", slug: "duel" },
  DOUBLES: { label: "Doubles", short: "2v2", slug: "doubles" },
  STANDARD: { label: "Standard", short: "3v3", slug: "standard" },
  CHAOS: { label: "Chaos", short: "4v4", slug: "chaos" },
  HOOPS: { label: "Hoops", short: "2v2", slug: "hoops" },
  DROPSHOT: { label: "Dropshot", short: "3v3", slug: "dropshot" },
  RUMBLE: { label: "Rumble", short: "3v3", slug: "rumble" },
  SNOWDAY: { label: "Snow Day", short: "3v3", slug: "snowday" },
  HEATSEEKER: { label: "Heatseeker", short: "2v2", slug: "heatseeker" },
  OTHER: { label: "Other", short: "?", slug: "other" },
} as const;

export type PlaylistKey = keyof typeof PLAYLISTS;
export const PLAYLIST_KEYS = Object.keys(PLAYLISTS) as PlaylistKey[];

export const QUEUES = {
  RANKED: "Ranked",
  CASUAL: "Casual",
  TOURNAMENT: "Tournament",
  PRIVATE: "Private",
} as const;
export type QueueKey = keyof typeof QUEUES;
export const QUEUE_KEYS = Object.keys(QUEUES) as QueueKey[];

export function isPlaylistKey(v: string): v is PlaylistKey {
  return v in PLAYLISTS;
}
export function isQueueKey(v: string): v is QueueKey {
  return v in QUEUES;
}

export function playlistLabel(key: string) {
  return isPlaylistKey(key) ? PLAYLISTS[key].label : key;
}

/** One or two characters for a playlist's small icon tile. */
const CODES: Record<string, string> = {
  DUEL: "1",
  DOUBLES: "2",
  STANDARD: "3",
  CHAOS: "4",
  HOOPS: "H",
  DROPSHOT: "D",
  RUMBLE: "R",
  SNOWDAY: "S",
  HEATSEEKER: "HS",
  OTHER: "?",
};

export function playlistCode(key: string) {
  return CODES[key] ?? "?";
}

export function playlistFromSlug(slug: string): PlaylistKey | null {
  const hit = PLAYLIST_KEYS.find((k) => PLAYLISTS[k].slug === slug);
  return hit ?? null;
}

/**
 * The Stats API does not say which playlist a match is in, so it is inferred:
 * special arenas first (Hoops, Dropshot), then the largest team size seen.
 * Modes that use normal arenas (Rumble, Snow Day, Heatseeker) can't be told
 * apart from Standard/Doubles; set a playlist override for those sessions.
 */
export function detectPlaylist(arena: string | null, teamSize: number): PlaylistKey {
  const a = (arena ?? "").toLowerCase();
  if (a.includes("hoops")) return "HOOPS";
  if (a.includes("shattershot")) return "DROPSHOT";
  switch (teamSize) {
    case 1:
      return "DUEL";
    case 2:
      return "DOUBLES";
    case 3:
      return "STANDARD";
    case 4:
      return "CHAOS";
    default:
      return "OTHER";
  }
}
