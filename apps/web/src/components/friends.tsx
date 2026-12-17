"use client";

import { useEffect, useRef, useState, useTransition } from "react";
import Link from "next/link";
import { useRouter } from "next/navigation";
import { CheckIcon, SearchIcon, UserPlusIcon, XIcon } from "lucide-react";
import { toast } from "sonner";
import {
  acceptFriendRequest,
  dismissFriendRequest,
  findPeople,
  removeFriend,
  sendFriendRequest,
} from "@/app/actions";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { UserAvatar } from "@/components/user-avatar";
import type { FriendStatus } from "@/lib/friends";

function message(e: unknown) {
  return e instanceof Error ? e.message : "Something went wrong";
}

type Person = { id: string; name: string; image: string | null; online: boolean; status: FriendStatus };

/** Search people by name and send them a request. Results drop down over the page. */
export function AddFriend() {
  const [query, setQuery] = useState("");
  const [results, setResults] = useState<Person[] | null>(null);
  const [open, setOpen] = useState(false);
  const [searching, startSearch] = useTransition();
  const box = useRef<HTMLDivElement>(null);

  // Close on a click outside the search box and its results.
  useEffect(() => {
    if (!open) return;
    const onDown = (e: PointerEvent) => {
      if (!box.current?.contains(e.target as Node)) setOpen(false);
    };
    document.addEventListener("pointerdown", onDown);
    return () => document.removeEventListener("pointerdown", onDown);
  }, [open]);

  useEffect(() => {
    const q = query.trim();
    const t = setTimeout(
      () => {
        if (q.length < 2) return setResults(null);
        startSearch(async () => {
          try {
            setResults(await findPeople(q));
          } catch (e) {
            toast.error(message(e));
          }
        });
      },
      q.length < 2 ? 0 : 250,
    );
    return () => clearTimeout(t);
  }, [query]);

  const setStatus = (id: string, status: FriendStatus) =>
    setResults((rs) => rs?.map((r) => (r.id === id ? { ...r, status } : r)) ?? null);

  return (
    <div ref={box} className="relative">
      <SearchIcon className="pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2 text-muted-foreground" />
      <Input
        id="add-friend"
        value={query}
        onChange={(e) => {
          setQuery(e.target.value);
          setOpen(true);
        }}
        onFocus={() => setOpen(true)}
        onKeyDown={(e) => {
          if (e.key === "Escape") setOpen(false);
        }}
        placeholder="Search people by name to add them…"
        className="pl-8"
        autoComplete="off"
        role="combobox"
        aria-expanded={open && results !== null}
        aria-controls="add-friend-results"
        aria-label="Search people by name"
      />
      {open && results !== null && (
        <ul
          id="add-friend-results"
          aria-busy={searching}
          className="absolute top-full right-0 left-0 z-50 mt-1.5 grid max-h-80 gap-0.5 overflow-y-auto rounded-lg bg-popover p-1 text-popover-foreground shadow-lg ring-1 ring-foreground/10 duration-100 animate-in fade-in-0 zoom-in-95"
        >
          {results.length === 0 && !searching && (
            <li className="px-2 py-2 text-sm text-muted-foreground">
              Nobody called that yet. They need to sign in to RL Tracker once.
            </li>
          )}
          {results.map((p) => (
            <li key={p.id} className="flex items-center gap-3 rounded-md px-2 py-1.5 hover:bg-accent/50">
              <UserAvatar name={p.name} image={p.image} online={p.online} className="size-7" />
              <span className="flex-1 truncate text-sm font-medium">{p.name}</span>
              <PersonAction person={p} onChange={(s) => setStatus(p.id, s)} />
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}

function PersonAction({ person, onChange }: { person: Person; onChange: (s: FriendStatus) => void }) {
  const [pending, start] = useTransition();
  if (person.status === "friends") {
    return (
      <Button asChild size="sm" variant="ghost">
        <Link href={`/friends/${person.id}`}>View</Link>
      </Button>
    );
  }
  if (person.status === "sent") {
    return (
      <Button size="sm" variant="ghost" disabled>
        Requested
      </Button>
    );
  }
  return (
    <Button
      size="sm"
      variant={person.status === "received" ? "default" : "outline"}
      disabled={pending}
      onClick={() =>
        start(async () => {
          try {
            const r = await sendFriendRequest(person.id);
            if (r === "accepted") {
              toast.success(`You and ${person.name} are now friends`);
              onChange("friends");
            } else {
              toast.success(`Friend request sent to ${person.name}`);
              onChange("sent");
            }
          } catch (e) {
            toast.error(message(e));
          }
        })
      }
    >
      {person.status === "received" ? <CheckIcon /> : <UserPlusIcon />}
      {person.status === "received" ? "Accept" : "Add"}
    </Button>
  );
}

/** Accept / decline for a request to you, cancel for one you sent. */
export function RequestActions({ id, name, incoming }: { id: string; name: string; incoming: boolean }) {
  const [pending, start] = useTransition();
  const run = (fn: () => Promise<void>, ok: string) =>
    start(async () => {
      try {
        await fn();
        toast.success(ok);
      } catch (e) {
        toast.error(message(e));
      }
    });
  if (!incoming) {
    return (
      <Button size="sm" variant="ghost" disabled={pending} onClick={() => run(() => dismissFriendRequest(id), "Request cancelled")}>
        Cancel
      </Button>
    );
  }
  return (
    <div className="flex gap-1">
      <Button size="sm" disabled={pending} onClick={() => run(() => acceptFriendRequest(id), `You and ${name} are now friends`)}>
        <CheckIcon /> Accept
      </Button>
      <Button
        size="icon-sm"
        variant="ghost"
        disabled={pending}
        aria-label={`Decline ${name}'s request`}
        onClick={() => run(() => dismissFriendRequest(id), "Request declined")}
      >
        <XIcon />
      </Button>
    </div>
  );
}

export function RemoveFriendButton({ id, name }: { id: string; name: string }) {
  const router = useRouter();
  const [pending, start] = useTransition();
  return (
    <Button
      variant="outline"
      size="sm"
      disabled={pending}
      onClick={() => {
        if (!confirm(`Remove ${name} as a friend? You stop seeing each other's stats.`)) return;
        start(async () => {
          try {
            await removeFriend(id);
            toast.success(`${name} removed`);
            router.push("/friends");
          } catch (e) {
            toast.error(message(e));
          }
        });
      }}
    >
      Remove friend
    </Button>
  );
}
