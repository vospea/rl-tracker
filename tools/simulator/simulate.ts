/**
 * Fake Rocket League Stats API for testing without the game.
 *
 *   npm run simulate                       # 3 random 2v2 matches
 *   npm run simulate -- --matches 5 --size 3
 *   npm run simulate -- --abandon          # leave the last match early
 *
 * Opens a raw TCP server on RL_STATS_PORT (default 49123), like the game, or a
 * WebSocket server with --ws. Waits for the tracker to connect, plays the
 * matches quickly, then exits. Close Rocket League first, or use another port:
 *   RL_STATS_PORT=49200 npm run simulate   (and run the client with the same port)
 */
import net from "node:net";
import { WebSocketServer } from "ws";

const args = process.argv.slice(2);
const opt = (name: string, def: number) => {
  const i = args.indexOf(`--${name}`);
  return i >= 0 ? Number(args[i + 1]) : def;
};
const MATCHES = opt("matches", 3);
const SIZE = opt("size", 2);
const ABANDON = args.includes("--abandon");
const USE_WS = args.includes("--ws");
const PORT = Number(process.env.RL_STATS_PORT || 49123);
const TICK_MS = 100;
const TICKS_PER_MATCH = 40;

const ARENAS = ["Stadium_P", "EuroStadium_Night_P", "Park_P", "TrainStation_P", "UtopiaStadium_P"];
const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms));
const rand = (n: number) => Math.floor(Math.random() * n);

type P = {
  Name: string;
  PrimaryId: string;
  Shortcut: number;
  TeamNum: number;
  Score: number;
  Goals: number;
  Shots: number;
  Assists: number;
  Saves: number;
  Touches: number;
  CarTouches: number;
  Demos: number;
};

function makePlayers(size: number): P[] {
  const players: P[] = [];
  for (let team = 0; team < 2; team++) {
    for (let i = 0; i < size; i++) {
      const me = team === 0 && i === 0;
      const name = me ? "SimPlayer" : team === 0 ? `Mate${i}` : `Opp${i + 1}`;
      players.push({
        Name: name,
        PrimaryId: me ? "Epic|sim-player-0001|0" : `Steam|${team}${i}${rand(1e6)}|0`,
        Shortcut: players.length + 1,
        TeamNum: team,
        Score: 0, Goals: 0, Shots: 0, Assists: 0, Saves: 0, Touches: 0, CarTouches: 0, Demos: 0,
      });
    }
  }
  return players;
}

type Conn = { write: (text: string) => void };

function send(ws: Conn, Event: string, Data: object) {
  // The game JSON-encodes Data as a string; send some as objects too.
  const payload = Math.random() < 0.8 ? JSON.stringify(Data) : Data;
  ws.write(JSON.stringify({ Event, Data: payload }));
}

async function playMatch(ws: Conn, n: number, abandon: boolean) {
  const guid = `SIM${Date.now()}${n}`;
  const arena = ARENAS[rand(ARENAS.length)];
  const players = makePlayers(SIZE);
  const score = [0, 0];

  send(ws, "MatchCreated", { MatchGuid: guid });
  send(ws, "MatchInitialized", { MatchGuid: guid });
  send(ws, "RoundStarted", { MatchGuid: guid });

  const state = (time: number) => ({
    MatchGuid: guid,
    // Only your team gets live car fields (Boost, bHasCar...), like the real game.
    Players: players.map((p) => (p.TeamNum === 0 ? { ...p, bHasCar: true, Boost: rand(101), Speed: rand(2300) } : p)),
    Game: {
      Teams: [
        { Name: "Blue", TeamNum: 0, Score: score[0], ColorPrimary: "1873FF", ColorSecondary: "E5E5E5" },
        { Name: "Orange", TeamNum: 1, Score: score[1], ColorPrimary: "C26418", ColorSecondary: "E5E5E5" },
      ],
      TimeSeconds: time,
      bOvertime: false,
      bReplay: false,
      bHasWinner: false,
      Winner: "",
      Arena: arena,
      bHasTarget: false,
    },
  });

  const ticks = abandon ? TICKS_PER_MATCH / 2 : TICKS_PER_MATCH;
  for (let t = 0; t < ticks; t++) {
    for (const p of players) {
      if (Math.random() < 0.05) { p.Shots++; p.Score += 20; p.Touches++; }
      if (Math.random() < 0.03) { p.Saves++; p.Score += 50; }
    }
    if (Math.random() < 0.08) {
      const team = rand(2);
      score[team]++;
      const scorer = players.filter((p) => p.TeamNum === team)[rand(SIZE)];
      scorer.Goals++;
      scorer.Shots++;
      scorer.Score += 100;
    }
    send(ws, "UpdateState", state(300 - Math.round((t / TICKS_PER_MATCH) * 300)));
    await sleep(TICK_MS);
  }

  if (abandon) {
    console.log(`match ${n}: left early at ${score[0]}-${score[1]}`);
    send(ws, "MatchDestroyed", { MatchGuid: guid });
    return;
  }

  if (score[0] === score[1]) {
    score[rand(2)]++; // overtime goal
  }
  const winner = score[0] > score[1] ? 0 : 1;
  send(ws, "UpdateState", state(0));
  send(ws, "MatchEnded", { MatchGuid: guid, WinnerTeamNum: winner });
  for (let t = 0; t < 20; t++) {
    send(ws, "UpdateState", state(0));
    await sleep(TICK_MS);
  }
  send(ws, "PodiumStart", { MatchGuid: guid });
  send(ws, "MatchDestroyed", { MatchGuid: guid });
  console.log(`match ${n}: ${score[0]}-${score[1]} -> ${winner === 0 ? "WIN" : "LOSS"} (${arena})`);
}

async function run(conn: Conn, close: () => void) {
  console.log("tracker connected");
  for (let n = 1; n <= MATCHES; n++) {
    await playMatch(conn, n, ABANDON && n === MATCHES);
    await sleep(500);
  }
  await sleep(2500); // let the tracker save the last match
  console.log("done");
  close();
  process.exit(0);
}

const onListenError = (err: Error) => {
  console.error(`Could not open port ${PORT}: ${err.message}. Is Rocket League running? Use RL_STATS_PORT=… for both.`);
  process.exit(1);
};

if (USE_WS) {
  const wss = new WebSocketServer({ port: PORT });
  wss.on("error", onListenError);
  wss.on("connection", (ws) => void run({ write: (t) => ws.send(t) }, () => wss.close()));
} else {
  const server = net.createServer((sock) => {
    // Raw stream, objects back to back with no separator (like the game).
    void run({ write: (t) => sock.write(t) }, () => {
      sock.end();
      server.close();
    });
  });
  server.on("error", onListenError);
  server.listen(PORT, "127.0.0.1");
}
console.log(`Fake Stats API (${USE_WS ? "ws" : "tcp"}) on 127.0.0.1:${PORT}, waiting for the client…`);
