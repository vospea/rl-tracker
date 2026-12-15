"use client";

import { useTransition } from "react";
import { MoreHorizontalIcon } from "lucide-react";
import { toast } from "sonner";
import { deleteMatch, updateMatch } from "@/app/actions";
import { Button } from "@/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuSeparator,
  DropdownMenuSub,
  DropdownMenuSubContent,
  DropdownMenuSubTrigger,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { PLAYLIST_KEYS, PLAYLISTS, QUEUE_KEYS, QUEUES } from "@/lib/playlists";

/** Fix a match the tracker guessed wrong (playlist/queue), or remove it. */
export function MatchActions({ id, playlist, queue }: { id: string; playlist: string; queue: string }) {
  const [pending, start] = useTransition();
  const run = (fn: () => Promise<void>, msg: string) =>
    start(async () => {
      try {
        await fn();
        toast.success(msg);
      } catch (e) {
        toast.error(e instanceof Error ? e.message : "Something went wrong");
      }
    });

  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <Button variant="ghost" size="icon-sm" disabled={pending} aria-label="Edit match">
          <MoreHorizontalIcon />
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end">
        <DropdownMenuLabel>Edit match</DropdownMenuLabel>
        <DropdownMenuSub>
          <DropdownMenuSubTrigger>Playlist</DropdownMenuSubTrigger>
          <DropdownMenuSubContent>
            <DropdownMenuRadioGroup
              value={playlist}
              onValueChange={(v) => run(() => updateMatch(id, { playlist: v }), `Moved to ${PLAYLISTS[v as keyof typeof PLAYLISTS]?.label ?? v}`)}
            >
              {PLAYLIST_KEYS.map((k) => (
                <DropdownMenuRadioItem key={k} value={k}>
                  {PLAYLISTS[k].label}
                </DropdownMenuRadioItem>
              ))}
            </DropdownMenuRadioGroup>
          </DropdownMenuSubContent>
        </DropdownMenuSub>
        <DropdownMenuSub>
          <DropdownMenuSubTrigger>Queue</DropdownMenuSubTrigger>
          <DropdownMenuSubContent>
            <DropdownMenuRadioGroup
              value={queue}
              onValueChange={(v) => run(() => updateMatch(id, { queue: v }), `Marked as ${QUEUES[v as keyof typeof QUEUES] ?? v}`)}
            >
              {QUEUE_KEYS.map((k) => (
                <DropdownMenuRadioItem key={k} value={k}>
                  {QUEUES[k]}
                </DropdownMenuRadioItem>
              ))}
            </DropdownMenuRadioGroup>
          </DropdownMenuSubContent>
        </DropdownMenuSub>
        <DropdownMenuSeparator />
        <DropdownMenuItem variant="destructive" onSelect={() => run(() => deleteMatch(id), "Match deleted")}>
          Delete match
        </DropdownMenuItem>
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
