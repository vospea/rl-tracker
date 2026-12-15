/**
 * Stand-in for the desktop client's server side (until step 3): links via the
 * device flow, then uploads fake matches to POST /api/ingest.
 *
 *   npm run fake-client -w tools/simulator -- --matches 3
 *   npm run fake-client -w tools/simulator -- --token rlt_… --matches 2 --size 3
 *
 * Options: --server (default http://localhost:3000), --name "Fake client",
 *          --me "Epic|fake-me|0", --size 2, --abandon, --token, --guid
 */
const args = process.argv.slice(2);
const opt = (name: string) => {
  const i = args.indexOf(`--${name}`);
  return i >= 0 ? args[i + 1] : undefined;
};
const SERVER = opt("server") ?? "http://localhost:3000";
const MATCHES = Number(opt("matches") ?? 3);
const SIZE = Number(opt("size") ?? 2);
const ME_ID = opt("me") ?? "Epic|fake-me-0001|0";
const ABANDON = args.includes("--abandon");
const FIXED_GUID = opt("guid");

const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms));
const rand = (n: number) => Math.floor(Math.random() * n);

async function post(path: string, body: unknown, token?: string) {
  const res = await fetch(`${SERVER}${path}`, {
    method: "POST",
    headers: { "Content-Type": "application/json", ...(token ? { Authorization: `Bearer ${token}` } : {}) },
    body: JSON.stringify(body),
  });
  return { status: res.status, body: (await res.json().catch(() => ({}))) as Record<string, unknown> };
}

async function link(): Promise<string> {
  const code = await post("/api/device/code", { deviceName: opt("name") ?? "Fake client" });
  if (code.status !== 200) throw new Error(`device/code failed: ${JSON.stringify(code.body)}`);
  const { device_code, user_code, verification_uri_complete, interval } = code.body as Record<string, string & number>;
  console.log(`\n  Code: ${user_code}\n  Approve it at: ${verification_uri_complete}\n`);

  for (;;) {
    await sleep(Number(interval) * 1000);
    const t = await post("/api/device/token", { device_code });
    if (t.status === 200) {
      console.log(`linked to ${(t.body.user as { name: string }).name}. Token (reuse with --token):\n  ${t.body.access_token}\n`);
      return String(t.body.access_token);
    }
    const err = t.body.error;
    if (err === "authorization_pending" || err === "slow_down") continue;
    throw new Error(`linking failed: ${String(err)}`);
  }
}

function fakeMatch(n: number) {
  const blue = rand(5);
  let orange = rand(5);
  if (orange === blue) orange = (orange + 1) % 6;
  const abandoned = ABANDON && n === MATCHES;
  const players = [];
  for (let team = 0; team < 2; team++) {
    for (let i = 0; i < SIZE; i++) {
      const me = team === 0 && i === 0;
      players.push({
        name: me ? "FakeMe" : `${team ? "Opp" : "Mate"}${i}`,
        primaryId: me ? ME_ID : `Steam|${team}${i}${rand(1e6)}|0`,
        teamNum: team,
        score: rand(600),
        goals: me ? blue > 0 ? rand(blue + 1) : 0 : 0,
        shots: rand(6),
        assists: rand(2),
        saves: rand(3),
        demos: rand(2),
        touches: rand(40),
        onLocalTeam: team === 0,
        isMe: me,
      });
    }
  }
  const ended = new Date();
  return {
    schemaVersion: 1,
    guid: FIXED_GUID ?? `FAKE${Date.now()}${n}`,
    playlist: ({ 1: "DUEL", 2: "DOUBLES", 3: "STANDARD", 4: "CHAOS" } as Record<number, string>)[SIZE] ?? "OTHER",
    arena: "Stadium_P",
    teamSize: SIZE,
    startedAt: new Date(ended.getTime() - 6 * 60_000).toISOString(),
    endedAt: ended.toISOString(),
    overtime: false,
    abandoned,
    winnerTeam: abandoned ? null : blue > orange ? 0 : 1,
    blueScore: blue,
    orangeScore: orange,
    localTeam: 0,
    myTeam: 0,
    won: abandoned ? false : blue > orange,
    players,
  };
}

async function main() {
  const token = opt("token") ?? (await link());
  for (let n = 1; n <= MATCHES; n++) {
    const m = fakeMatch(n);
    const r = await post("/api/ingest", m, token);
    console.log(`match ${n}: ${m.blueScore}-${m.orangeScore} -> HTTP ${r.status} ${JSON.stringify(r.body)}`);
    await sleep(300);
  }
}

main().catch((e) => {
  console.error(e instanceof Error ? e.message : e);
  process.exit(1);
});
