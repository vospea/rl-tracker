"use client";

import { CartesianGrid, Line, LineChart, ReferenceLine, XAxis, YAxis } from "recharts";
import { ChartContainer, ChartTooltip, type ChartConfig } from "@/components/ui/chart";
import { playlistLabel } from "@/lib/playlists";
import { cn } from "@/lib/utils";

export type NetPoint = { game: number; net: number; won: boolean; endedAt: string; playlist: string };

const config = {
  net: { label: "Net wins", color: "var(--series-1)" },
} satisfies ChartConfig;

/** Cumulative wins minus losses, one point per game. Single series: no legend. */
export function NetChart({
  data,
  showPlaylist = false,
  className,
}: {
  data: NetPoint[];
  showPlaylist?: boolean;
  /** Height; defaults to h-56. */
  className?: string;
}) {
  if (data.length < 2) {
    return (
      <div
        className={cn(
          "flex h-56 items-center justify-center rounded-lg border border-dashed text-sm text-muted-foreground",
          className,
        )}
      >
        Play a couple of games to see your trend.
      </div>
    );
  }
  const withStart = [{ game: 0, net: 0, won: false, endedAt: "", playlist: "" }, ...data];

  return (
    <ChartContainer config={config} className={cn("h-56 w-full", className)}>
      <LineChart data={withStart} margin={{ top: 8, right: 12, left: -16, bottom: 0 }}>
        <CartesianGrid vertical={false} strokeOpacity={0.4} />
        <XAxis
          dataKey="game"
          tickLine={false}
          axisLine={false}
          tickMargin={8}
          allowDecimals={false}
          label={{ value: "Game", position: "insideBottomRight", offset: -2, fontSize: 11 }}
        />
        <YAxis tickLine={false} axisLine={false} allowDecimals={false} width={44} />
        <ReferenceLine y={0} stroke="var(--muted-foreground)" strokeDasharray="3 3" strokeOpacity={0.6} />
        <ChartTooltip
          cursor={{ stroke: "var(--muted-foreground)", strokeOpacity: 0.5 }}
          content={({ active, payload }) => {
            const p = payload?.[0]?.payload as NetPoint | undefined;
            if (!active || !p || p.game === 0) return null;
            return (
              <div className="grid gap-1 rounded-lg border bg-background px-3 py-2 text-xs shadow-md">
                <div className="font-medium">
                  Game {p.game}: {p.won ? "Win" : "Loss"}
                  {showPlaylist ? ` · ${playlistLabel(p.playlist)}` : ""}
                </div>
                <div className="text-muted-foreground">
                  Net {p.net > 0 ? `+${p.net}` : p.net} · {new Date(p.endedAt).toLocaleString()}
                </div>
              </div>
            );
          }}
        />
        <Line
          dataKey="net"
          type="linear"
          stroke="var(--color-net)"
          strokeWidth={2}
          dot={false}
          activeDot={{ r: 4, strokeWidth: 2, stroke: "var(--background)" }}
          isAnimationActive={false}
        />
      </LineChart>
    </ChartContainer>
  );
}
