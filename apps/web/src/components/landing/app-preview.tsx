import { FlameIcon, LayoutDashboardIcon, ListIcon, SnowflakeIcon, UsersIcon } from "lucide-react";
import { Logo } from "@/components/logo";
import { cn } from "@/lib/utils";
import {
  Chip,
  Chips,
  CodeTile,
  FRIENDS,
  LineChart,
  LOSSES,
  MMR_GAIN,
  MMR_NOW,
  MockAvatar,
  NET,
  NET_SERIES,
  PLAYLISTS,
  RECENT,
  SESSION,
  Signed,
  STREAK,
  WIN_RATE,
  WINS,
} from "./mock";

const panel = "rounded-lg border border-white/[0.07] bg-white/[0.02]";
const label = "font-mono text-[10px] tracking-[0.16em] text-muted-foreground/80 uppercase";

/** An illustrative copy of the dashboard, with sample data. Decorative: screen readers get a summary instead. */
export function AppPreview() {
  return (
    <div
      role="img"
      aria-label={`Example dashboard: a ${STREAK}-game win streak in Doubles, ${WINS} wins and ${LOSSES} losses this session, MMR ${MMR_NOW} (+${MMR_GAIN}), with recent matches and a friends leaderboard.`}
      className="relative overflow-hidden rounded-xl border border-white/10 bg-[#0d0e10] text-left shadow-[0_50px_140px_-40px_rgba(0,0,0,0.95)]"
    >
      <div aria-hidden className="absolute inset-x-0 top-0 h-px bg-gradient-to-r from-transparent via-white/25 to-transparent" />
      {/* Window bar */}
      <div className="flex h-10 items-center gap-3 border-b border-white/[0.06] bg-[#0b0c0e] px-4">
        <span className="flex gap-1.5" aria-hidden>
          <span className="size-2.5 rounded-full bg-white/15" />
          <span className="size-2.5 rounded-full bg-white/15" />
          <span className="size-2.5 rounded-full bg-white/15" />
        </span>
        <span className="mx-auto hidden truncate rounded-md bg-white/[0.04] px-3 py-1 font-mono text-[11px] text-muted-foreground sm:block">
          rl-tracker.lexwuestenenk.nl/dashboard
        </span>
        <span className="ml-auto flex items-center gap-1.5 text-[11px] text-muted-foreground sm:ml-0">
          <span className="size-1.5 rounded-full bg-win" /> Client connected
        </span>
      </div>

      <div className="grid md:grid-cols-[190px_1fr]">
        <Sidebar />
        <div className="grid min-w-0 gap-3 p-3 sm:p-5">
          {/* Page header */}
          <div className="flex flex-wrap items-end justify-between gap-2">
            <div>
              <div className="text-base font-semibold sm:text-lg">Dashboard</div>
              <div className="text-xs text-muted-foreground">Session started 21:04 · {SESSION.length} games</div>
            </div>
            <span className="inline-flex items-center gap-2 rounded-full border border-win/30 bg-win/10 px-2.5 py-1 text-[11px] font-medium text-win">
              <span className="size-1.5 rounded-full bg-win" /> In match · Doubles
            </span>
          </div>

          {/* Stat tiles */}
          <div className="grid grid-cols-2 gap-3 lg:grid-cols-4">
            <Tile title="Win streak">
              <span className="flex items-center gap-1.5">
                {STREAK}
                <FlameIcon className="size-5 text-brand" aria-hidden />
              </span>
              <Sub>Best this season 9</Sub>
            </Tile>
            <Tile title="Session">
              <Signed value={NET} />
              <Sub>
                {WINS}W · {LOSSES}L
              </Sub>
            </Tile>
            <Tile title="MMR · Doubles">
              {MMR_NOW.toLocaleString("en-US")}
              <Sub>
                <Signed value={MMR_GAIN} className="font-medium" /> this session
              </Sub>
            </Tile>
            <Tile title="Win rate">
              {WIN_RATE}%
              <Sub>Last {SESSION.length} games</Sub>
            </Tile>
          </div>

          {/* Chart + playlists */}
          <div className="grid gap-3 lg:grid-cols-3">
            <div className={cn(panel, "grid gap-3 p-4 lg:col-span-2")}>
              <div className="flex items-center justify-between">
                <span className={label}>Net wins this session</span>
                <Chips results={SESSION.slice(-8)} chipClassName="size-4 text-[9px]" className="hidden sm:flex" />
              </div>
              <LineChart id="preview-net" values={NET_SERIES} color="var(--series-1)" zero className="h-28 sm:h-36" />
              <div className="flex justify-between font-mono text-[10px] text-muted-foreground/60">
                <span>21:04</span>
                <span>21:52</span>
                <span>22:41</span>
              </div>
            </div>
            <div className={cn(panel, "grid content-start gap-1 p-2")}>
              <span className={cn(label, "px-2 pt-2 pb-1")}>Playlists</span>
              {PLAYLISTS.map((p) => (
                <div
                  key={p.code}
                  className={cn(
                    "flex items-center gap-2.5 rounded-md px-2 py-1.5",
                    p.name === "Doubles" && "bg-white/[0.04]",
                  )}
                >
                  <CodeTile code={p.code} active={p.name === "Doubles"} />
                  <div className="min-w-0 flex-1">
                    <div className="text-xs font-medium">{p.name}</div>
                    <div className="text-[10px] text-muted-foreground">{p.record}</div>
                  </div>
                  <div className="text-right">
                    <div className="text-xs font-semibold tabular-nums">{p.mmr.toLocaleString("en-US")}</div>
                    <div className="flex items-center justify-end gap-0.5 text-[10px] text-muted-foreground">
                      {p.streak.type === "W" ? (
                        <FlameIcon className="size-3 text-win" aria-hidden />
                      ) : (
                        <SnowflakeIcon className="size-3 text-loss" aria-hidden />
                      )}
                      {p.streak.count}
                      {p.streak.type}
                    </div>
                  </div>
                </div>
              ))}
            </div>
          </div>

          {/* Matches + leaderboard */}
          <div className="grid gap-3 lg:grid-cols-3">
            <div className={cn(panel, "overflow-hidden lg:col-span-2")}>
              <div className={cn(label, "px-4 pt-3 pb-2")}>Recent matches</div>
              <table className="w-full text-xs">
                <thead>
                  <tr className="border-y border-white/[0.05] text-left text-[10px] text-muted-foreground/70">
                    <th className="py-1.5 pl-4 font-normal">Result</th>
                    <th className="py-1.5 font-normal">Score</th>
                    <th className="hidden py-1.5 font-normal sm:table-cell">Goals</th>
                    <th className="hidden py-1.5 font-normal sm:table-cell">Saves</th>
                    <th className="py-1.5 font-normal">MMR</th>
                    <th className="py-1.5 pr-4 text-right font-normal">When</th>
                  </tr>
                </thead>
                <tbody>
                  {RECENT.slice(0, 5).map((m, i) => (
                    <tr key={i} className="border-b border-white/[0.04] last:border-0">
                      <td className="py-2 pl-4">
                        <span className="flex items-center gap-2">
                          <Chip result={m.result} />
                          <span className="hidden text-muted-foreground sm:inline">Doubles</span>
                        </span>
                      </td>
                      <td className="py-2 font-medium tabular-nums">{m.score}</td>
                      <td className="hidden py-2 tabular-nums sm:table-cell">{m.goals}</td>
                      <td className="hidden py-2 tabular-nums sm:table-cell">{m.saves}</td>
                      <td className="py-2">
                        <Signed value={m.mmr} />
                      </td>
                      <td className="py-2 pr-4 text-right text-muted-foreground">{m.ago}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
            <div className={cn(panel, "grid content-start gap-1 p-2")}>
              <span className={cn(label, "px-2 pt-2 pb-1")}>Friends · this week</span>
              {[...FRIENDS]
                .sort((a, b) => b.net - a.net)
                .map((f, i) => (
                  <div
                    key={f.name}
                    className={cn(
                      "flex items-center gap-2.5 rounded-md px-2 py-1.5",
                      f.you && "bg-brand/10 ring-1 ring-brand/25",
                    )}
                  >
                    <span className="w-3 font-mono text-[10px] text-muted-foreground">{i + 1}</span>
                    <MockAvatar initials={f.initials} tint={f.tint} className="size-6" />
                    <span className="flex-1 truncate text-xs font-medium">{f.name}</span>
                    <Signed value={f.net} className="text-xs font-semibold" />
                  </div>
                ))}
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}

function Sidebar() {
  const item = "flex items-center gap-2.5 rounded-md px-2 py-1.5 text-xs";
  return (
    <aside className="hidden border-r border-white/[0.06] bg-[#0b0c0e] p-3 md:grid md:content-start md:gap-5">
      <div className="flex items-center gap-2 px-1">
        <span className="flex size-7 items-center justify-center rounded-md bg-black ring-1 ring-white/10">
          <Logo className="h-4 text-white" />
        </span>
        <span className="text-sm font-semibold">RL Tracker</span>
      </div>
      <div className="grid gap-0.5">
        <span className={cn(item, "bg-white/[0.06] font-medium text-foreground")}>
          <LayoutDashboardIcon className="size-3.5" aria-hidden /> Dashboard
        </span>
        <span className={cn(item, "text-muted-foreground")}>
          <ListIcon className="size-3.5" aria-hidden /> Matches
        </span>
        <span className={cn(item, "text-muted-foreground")}>
          <UsersIcon className="size-3.5" aria-hidden /> Friends
          <span className="ml-auto rounded-full bg-brand px-1.5 text-[10px] font-semibold text-black">2</span>
        </span>
      </div>
      <div className="grid gap-0.5">
        <span className={cn(label, "px-2 pb-1")}>Playlists</span>
        {PLAYLISTS.map((p) => (
          <span key={p.code} className={cn(item, "text-muted-foreground")}>
            <CodeTile code={p.code} active={p.name === "Doubles"} />
            {p.name}
          </span>
        ))}
      </div>
      <div className="grid gap-0.5">
        <span className={cn(label, "px-2 pb-1")}>Friends</span>
        {FRIENDS.filter((f) => !f.you).map((f) => (
          <span key={f.name} className={cn(item, "text-muted-foreground")}>
            <MockAvatar initials={f.initials} tint={f.tint} online={f.online} className="size-6" />
            {f.name}
          </span>
        ))}
      </div>
    </aside>
  );
}

function Tile({ title, children }: { title: string; children: React.ReactNode }) {
  return (
    <div className={cn(panel, "grid gap-1 p-3 sm:p-4")}>
      <span className={label}>{title}</span>
      <div className="grid gap-0.5 text-2xl font-semibold tracking-tight tabular-nums sm:text-[28px]">{children}</div>
    </div>
  );
}

function Sub({ children }: { children: React.ReactNode }) {
  return <span className="text-[11px] font-normal tracking-normal text-muted-foreground">{children}</span>;
}
