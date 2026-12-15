import { FlameIcon, SnowflakeIcon, TrendingDownIcon, TrendingUpIcon, MinusIcon } from "lucide-react";
import { cn } from "@/lib/utils";
import type { Streak } from "@/lib/stats";

/** W/L chips: colour plus the letter, so the result never relies on colour alone. */
export function ResultChips({ results, className }: { results: ("W" | "L")[]; className?: string }) {
  if (results.length === 0) return <span className="text-xs text-muted-foreground">No games yet</span>;
  return (
    <div className={cn("flex gap-1", className)} aria-label={`Last ${results.length} results: ${results.join(" ")}`}>
      {results.map((r, i) => (
        <ResultChip key={i} result={r} />
      ))}
    </div>
  );
}

export function ResultChip({ result }: { result: "W" | "L" }) {
  return (
    <span
      className={cn(
        "inline-flex size-5 items-center justify-center rounded text-[10px] font-semibold text-white",
        result === "W" ? "bg-win/85" : "bg-loss/85",
      )}
    >
      {result}
    </span>
  );
}

export function StreakBadge({ streak }: { streak: Streak }) {
  if (!streak) return <span className="text-sm text-muted-foreground">—</span>;
  const win = streak.type === "W";
  const Icon = win ? FlameIcon : SnowflakeIcon;
  return (
    <span className="inline-flex items-center gap-1.5 text-sm font-medium">
      <Icon className={cn("size-4", win ? "text-win" : "text-loss")} aria-hidden />
      {streak.count} {win ? (streak.count === 1 ? "win" : "wins") : streak.count === 1 ? "loss" : "losses"}
    </span>
  );
}

/** Signed net (wins - losses), e.g. +3 / −2, with a trend icon. */
/** MMR change: "+9", "−17", or nothing when it wasn't read. */
export function MmrChange({ change, className }: { change: number | null; className?: string }) {
  if (change === null) return null;
  return (
    <span
      className={cn(
        "tabular-nums",
        change > 0 ? "text-win" : change < 0 ? "text-loss" : "text-muted-foreground",
        className,
      )}
    >
      {change > 0 ? "+" : change < 0 ? "−" : "±"}
      {Math.abs(change)}
    </span>
  );
}

export function NetValue({ net, className }: { net: number; className?: string }) {
  const Icon = net > 0 ? TrendingUpIcon : net < 0 ? TrendingDownIcon : MinusIcon;
  return (
    <span className={cn("inline-flex items-center gap-1.5 tabular-nums", className)}>
      <Icon
        className={cn("size-[0.9em]", net > 0 ? "text-win" : net < 0 ? "text-loss" : "text-muted-foreground")}
        aria-hidden
      />
      {formatNet(net)}
    </span>
  );
}

export function formatNet(net: number) {
  return net > 0 ? `+${net}` : net < 0 ? `−${Math.abs(net)}` : "±0";
}

export function formatPct(v: number | null) {
  return v === null ? "—" : `${Math.round(v * 100)}%`;
}
