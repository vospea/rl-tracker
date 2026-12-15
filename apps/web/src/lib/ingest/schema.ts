import { z } from "zod";
import { PLAYLIST_KEYS } from "@/lib/playlists";

/**
 * Upload format, schema version 1. Mirrors `MatchSummary` in
 * apps/desktop/src/summary.rs: change both together and bump the version.
 */
const Team = z.union([z.literal(0), z.literal(1)]);
const Stat = z.number().int().min(0).max(100_000);

export const PlayerLineV1 = z.object({
  name: z.string().max(64),
  primaryId: z.string().min(1).max(128),
  teamNum: Team,
  score: Stat,
  goals: Stat,
  shots: Stat,
  assists: Stat,
  saves: Stat,
  demos: Stat,
  touches: Stat,
  onLocalTeam: z.boolean(),
  isMe: z.boolean(),
  /** MMR after the match and its change, read by the client from a scoreboard screenshot. */
  mmr: z.number().int().min(0).max(5000).optional(),
  mmrChange: z.number().int().min(-500).max(500).optional(),
});

export const MatchSummaryV1 = z
  .object({
    schemaVersion: z.literal(1),
    guid: z.string().min(1).max(64),
    // Rust only sends detectable playlists, but accept every key we know.
    playlist: z.enum(PLAYLIST_KEYS as [string, ...string[]]),
    arena: z.string().max(64).nullable(),
    teamSize: z.number().int().min(0).max(8),
    startedAt: z.coerce.date(),
    endedAt: z.coerce.date(),
    overtime: z.boolean(),
    abandoned: z.boolean(),
    winnerTeam: Team.nullable(),
    blueScore: Stat,
    orangeScore: Stat,
    localTeam: Team.nullable(),
    myTeam: Team.nullable(),
    won: z.boolean().nullable(),
    players: z.array(PlayerLineV1).max(16),
  })
  .refine((m) => m.endedAt.getTime() <= Date.now() + 5 * 60_000, {
    message: "endedAt is in the future",
    path: ["endedAt"],
  })
  .refine((m) => m.players.filter((p) => p.isMe).length <= 1, {
    message: "At most one player can be isMe",
    path: ["players"],
  });

export type MatchSummaryV1 = z.infer<typeof MatchSummaryV1>;
