import { Logo } from "@/components/logo";
import { cn } from "@/lib/utils";

/*
 * Made-up sample data for the landing page previews. Everything is derived from
 * one session so the numbers agree with each other across the page.
 */

type Result = "W" | "L";

/** One Doubles session, oldest first. */
export const SESSION: Result[] = ["W", "L", "W", "W", "L", "W", "W", "L", "W", "W", "W", "W", "W"];
const SCORES = ["3–1", "1–2", "4–2", "2–0", "0–3", "3–2", "5–1", "2–4", "1–0", "3–1", "4–3", "2–1", "3–1"];
const GOALS = [2, 0, 1, 2, 0, 1, 3, 1, 1, 2, 2, 1, 2];
const SAVES = [1, 3, 2, 1, 2, 4, 0, 2, 3, 1, 2, 3, 1];
const AGO = ["2 min", "11 min", "19 min", "27 min", "36 min", "44 min"];

export const MMR_DELTAS = SESSION.map((r, i) => (r === "W" ? 8 + (i % 3) : -(9 + (i % 2))));
export const MMR_START = 1113;
export const MMR_SERIES = MMR_DELTAS.reduce<number[]>((acc, d) => [...acc, acc[acc.length - 1] + d], [MMR_START]);
export const MMR_NOW = MMR_SERIES[MMR_SERIES.length - 1];
export const MMR_GAIN = MMR_NOW - MMR_START;

export const WINS = SESSION.filter((r) => r === "W").length;
export const LOSSES = SESSION.length - WINS;
export const NET = WINS - LOSSES;
export const NET_SERIES = SESSION.reduce<number[]>((acc, r) => [...acc, acc[acc.length - 1] + (r === "W" ? 1 : -1)], [0]);
export const STREAK = (() => {
  let n = 0;
  for (let i = SESSION.length - 1; i >= 0 && SESSION[i] === SESSION[SESSION.length - 1]; i--) n++;
  return n;
})();
export const WIN_RATE = Math.round((WINS / SESSION.length) * 100);

/** The newest matches first. */
export const RECENT = SESSION.map((result, i) => ({
  result,
  score: SCORES[i],
  goals: GOALS[i],
  saves: SAVES[i],
  mmr: MMR_DELTAS[i],
}))
  .reverse()
  .slice(0, 6)
  .map((m, i) => ({ ...m, ago: AGO[i] }));

export const PLAYLISTS = [
  { code: "1", name: "Duel", mmr: 912, record: "4–6", streak: { type: "L" as Result, count: 2 } },
  { code: "2", name: "Doubles", mmr: MMR_NOW, record: `${WINS}–${LOSSES}`, streak: { type: "W" as Result, count: STREAK } },
  { code: "3", name: "Standard", mmr: 1046, record: "7–5", streak: { type: "W" as Result, count: 1 } },
  { code: "H", name: "Hoops", mmr: 803, record: "2–1", streak: { type: "W" as Result, count: 2 } },
];

export const FRIENDS = [
  { name: "Kestrel", initials: "KE", tint: "from-sky-500 to-indigo-600", net: 9, streak: 3, goals: 41, online: true },
  { name: "You", initials: "YO", tint: "from-brand to-brand-deep", net: NET, streak: STREAK, goals: 34, you: true, online: true },
  { name: "Nova", initials: "NO", tint: "from-fuchsia-500 to-violet-600", net: 3, streak: 1, goals: 28, online: true },
  { name: "Driftwood", initials: "DR", tint: "from-emerald-500 to-teal-700", net: -2, streak: 0, goals: 19, online: false },
];

/* ---------- small pieces ---------- */

export function MockAvatar({
  initials,
  tint,
  online,
  className,
}: {
  initials: string;
  tint: string;
  online?: boolean;
  className?: string;
}) {
  return (
    <span className={cn("relative inline-flex size-7 shrink-0", className)}>
      <span
        className={cn(
          "flex size-full items-center justify-center rounded-full bg-gradient-to-br text-[10px] font-semibold text-white",
          tint,
        )}
      >
        {initials}
      </span>
      {online && <span className="absolute -right-0.5 -bottom-0.5 size-2.5 rounded-full bg-win ring-2 ring-[#0d0e10]" />}
    </span>
  );
}

export function CodeTile({ code, active }: { code: string; active?: boolean }) {
  return (
    <span
      className={cn(
        "flex size-6 shrink-0 items-center justify-center rounded-[5px] font-mono text-[11px] font-semibold",
        active ? "bg-brand text-black" : "bg-white/[0.07] text-muted-foreground",
      )}
    >
      {code}
    </span>
  );
}

export function Chip({ result, className }: { result: Result; className?: string }) {
  return (
    <span
      className={cn(
        "inline-flex size-5 items-center justify-center rounded-[4px] text-[10px] font-bold text-white",
        result === "W" ? "bg-win/85" : "bg-loss/85",
        className,
      )}
    >
      {result}
    </span>
  );
}

export function Chips({ results, className, chipClassName }: { results: Result[]; className?: string; chipClassName?: string }) {
  return (
    <div className={cn("flex flex-wrap gap-1", className)} aria-label={`Results: ${results.join(" ")}`}>
      {results.map((r, i) => (
        <Chip key={i} result={r} className={chipClassName} />
      ))}
    </div>
  );
}

export function Signed({ value, className }: { value: number; className?: string }) {
  return (
    <span className={cn("tabular-nums", value > 0 ? "text-win" : value < 0 ? "text-loss" : "text-muted-foreground", className)}>
      {value > 0 ? "+" : value < 0 ? "−" : "±"}
      {Math.abs(value)}
    </span>
  );
}

/** A line (and soft area) through `values`, scaled to the box. */
export function LineChart({
  values,
  color,
  className,
  zero,
  id,
}: {
  values: number[];
  color: string;
  className?: string;
  zero?: boolean;
  id: string;
}) {
  const W = 300;
  const H = 100;
  const pad = 6;
  const min = Math.min(...values, zero ? 0 : Infinity);
  const max = Math.max(...values, zero ? 0 : -Infinity);
  const x = (i: number) => (i / (values.length - 1)) * W;
  const y = (v: number) => pad + (1 - (v - min) / (max - min || 1)) * (H - pad * 2);
  const line = values.map((v, i) => `${i ? "L" : "M"}${x(i).toFixed(1)} ${y(v).toFixed(1)}`).join(" ");
  const area = `${line} L${W} ${H} L0 ${H} Z`;
  const last = values.length - 1;
  return (
    <div className={cn("relative", className)}>
      <svg viewBox={`0 0 ${W} ${H}`} preserveAspectRatio="none" className="size-full overflow-visible" aria-hidden>
        <defs>
          <linearGradient id={id} x1="0" x2="0" y1="0" y2="1">
            <stop offset="0" stopColor={color} stopOpacity="0.28" />
            <stop offset="1" stopColor={color} stopOpacity="0" />
          </linearGradient>
        </defs>
        {zero && (
          <line
            x1="0"
            x2={W}
            y1={y(0)}
            y2={y(0)}
            stroke="white"
            strokeOpacity="0.15"
            strokeDasharray="3 4"
            vectorEffect="non-scaling-stroke"
          />
        )}
        <path d={area} fill={`url(#${id})`} />
        <path
          d={line}
          fill="none"
          stroke={color}
          strokeWidth="2"
          strokeLinejoin="round"
          strokeLinecap="round"
          vectorEffect="non-scaling-stroke"
        />
      </svg>
      <span
        aria-hidden
        className="absolute size-2.5 -translate-1/2 rounded-full ring-2 ring-[#0d0e10]"
        style={{ left: "100%", top: `${(y(values[last]) / H) * 100}%`, background: color }}
      />
    </div>
  );
}

export function Keycap({ children, className }: { children: React.ReactNode; className?: string }) {
  return (
    <kbd
      className={cn(
        "inline-flex h-7 min-w-7 items-center justify-center rounded-[5px] border border-white/15 border-b-[3px] bg-gradient-to-b from-white/[0.12] to-white/[0.04] px-1.5 font-mono text-xs font-semibold text-foreground",
        className,
      )}
    >
      {children}
    </kbd>
  );
}

/** The desktop client's in-game notification. */
export function UploadToast({ className }: { className?: string }) {
  const last = RECENT[0];
  return (
    <div
      className={cn(
        "flex items-center gap-3 rounded-lg border border-white/10 bg-[#141518]/95 p-3 pr-5 shadow-2xl shadow-black/60 backdrop-blur",
        className,
      )}
    >
      <span className="flex size-9 shrink-0 items-center justify-center rounded-md bg-black ring-1 ring-white/10">
        <Logo className="h-5 text-white" />
      </span>
      <div className="grid gap-0.5">
        <span className="text-[13px] font-semibold">Match uploaded</span>
        <span className="text-xs text-muted-foreground">
          <span className="font-medium text-win">Win</span> {last.score} · Doubles ·{" "}
          <Signed value={last.mmr} className="font-medium" /> MMR
        </span>
      </div>
    </div>
  );
}

/** HUD corner brackets; they light up when the parent `group` is hovered. */
export function Brackets() {
  const corner = "absolute size-3 border-brand/0 transition-colors duration-300 group-hover:border-brand/70";
  return (
    <span aria-hidden className="pointer-events-none absolute inset-0">
      <span className={cn(corner, "top-2 left-2 border-t border-l")} />
      <span className={cn(corner, "top-2 right-2 border-t border-r")} />
      <span className={cn(corner, "bottom-2 left-2 border-b border-l")} />
      <span className={cn(corner, "right-2 bottom-2 border-r border-b")} />
    </span>
  );
}

export function Eyebrow({ children, className }: { children: React.ReactNode; className?: string }) {
  return (
    <span className={cn("inline-flex items-center gap-2 font-mono text-[11px] tracking-[0.22em] text-brand uppercase", className)}>
      <span className="h-px w-6 bg-brand/60" aria-hidden />
      {children}
    </span>
  );
}
