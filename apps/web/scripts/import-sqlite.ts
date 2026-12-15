/**
 * Imports matches from the old single-user SQLite database (dev.db) into a
 * user's account in Postgres.
 *
 *   npm run import:sqlite -w apps/web -- --email you@example.com [--file dev.db]
 *
 * The user must exist (sign in once first). Safe to run twice: matches that
 * are already in the account are skipped.
 */
import "dotenv/config";
import { createClient } from "@libsql/client";
import { PrismaPg } from "@prisma/adapter-pg";
import { PrismaClient } from "../src/generated/prisma/client";

const args = process.argv.slice(2);
const arg = (name: string) => {
  const i = args.indexOf(`--${name}`);
  return i >= 0 ? args[i + 1] : undefined;
};
const email = arg("email");
const file = arg("file") ?? "dev.db";
if (!email) {
  console.error("Usage: npm run import:sqlite -- --email you@example.com [--file dev.db]");
  process.exit(1);
}

/** Prisma's SQLite driver stored dates as ms numbers or ISO strings. */
function toDate(v: unknown): Date {
  if (typeof v === "number" || typeof v === "bigint") return new Date(Number(v));
  const s = String(v);
  return /^\d+$/.test(s) ? new Date(Number(s)) : new Date(s);
}
const bool = (v: unknown) => v === 1 || v === BigInt(1) || v === true || v === "1";
const intOrNull = (v: unknown) => (v === null || v === undefined ? null : Number(v));

async function main() {
  const sqlite = createClient({ url: `file:${file}` });
  const db = new PrismaClient({ adapter: new PrismaPg({ connectionString: process.env.DATABASE_URL! }) });

  const user = await db.user.findUnique({ where: { email: email! } });
  if (!user) throw new Error(`No user with email ${email}. Sign in on the website once first.`);

  const matches = (await sqlite.execute("SELECT * FROM Match ORDER BY endedAt")).rows;
  const mePlayers = (await sqlite.execute("SELECT * FROM MatchPlayer WHERE isMe = 1")).rows;
  const meByMatch = new Map(mePlayers.map((p) => [String(p.matchId), p]));

  let imported = 0;
  let skipped = 0;
  for (const m of matches) {
    const guid = String(m.guid);
    const me = meByMatch.get(String(m.id));
    const existing = await db.match.findUnique({
      where: { guid },
      include: { participants: { where: { userId: user.id } } },
    });
    if (existing?.participants.length) {
      skipped++;
      continue;
    }
    const match =
      existing ??
      (await db.match.create({
        data: {
          guid,
          playlist: String(m.playlist),
          arena: m.arena === null ? null : String(m.arena),
          teamSize: Number(m.teamSize),
          startedAt: toDate(m.startedAt),
          endedAt: toDate(m.endedAt),
          overtime: bool(m.overtime),
          winnerTeam: intOrNull(m.winnerTeam),
          blueScore: Number(m.blueScore),
          orangeScore: Number(m.orangeScore),
        },
      }));
    await db.matchParticipant.create({
      data: {
        matchId: match.id,
        userId: user.id,
        playlist: String(m.playlist),
        queue: String(m.queue),
        team: intOrNull(m.myTeam),
        won: m.won === null ? null : bool(m.won),
        abandoned: bool(m.abandoned),
        endedAt: toDate(m.endedAt),
        score: me ? Number(me.score) : null,
        goals: me ? Number(me.goals) : null,
        shots: me ? Number(me.shots) : null,
        assists: me ? Number(me.assists) : null,
        saves: me ? Number(me.saves) : null,
        demos: me ? Number(me.demos) : null,
        touches: me ? Number(me.touches) : null,
      },
    });
    imported++;
  }

  console.log(`Imported ${imported} matches for ${user.name} (${skipped} already there).`);
  await db.$disconnect();
  sqlite.close();
}

main().catch((e) => {
  console.error(e instanceof Error ? e.message : e);
  process.exit(1);
});
