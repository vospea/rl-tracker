"use client";

import { useState, useTransition } from "react";
import { useRouter } from "next/navigation";
import { toast } from "sonner";
import { deleteAccount, removePlayerAccount, revokeDevice, setSessionGap } from "@/app/actions";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";

function useAction() {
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
  return [pending, run] as const;
}

export function SessionGapForm({ minutes }: { minutes: number }) {
  const [pending, run] = useAction();
  const [value, setValue] = useState(String(minutes));
  return (
    <form
      className="flex items-end gap-3"
      onSubmit={(e) => {
        e.preventDefault();
        run(() => setSessionGap(Number(value)), "Session gap saved");
      }}
    >
      <div className="grid gap-1.5">
        <Label htmlFor="gap">New session after a break of (minutes)</Label>
        <Input id="gap" type="number" min={5} max={1440} value={value} onChange={(e) => setValue(e.target.value)} className="w-32" />
      </div>
      <Button type="submit" variant="outline" disabled={pending}>
        Save
      </Button>
    </form>
  );
}

export function RevokeDeviceButton({ id, name }: { id: string; name: string }) {
  const [pending, run] = useAction();
  return (
    <Button
      variant="ghost"
      size="sm"
      disabled={pending}
      onClick={() => {
        if (confirm(`Unlink "${name}"? It stops uploading until you link it again.`)) {
          run(() => revokeDevice(id), `${name} unlinked`);
        }
      }}
    >
      Unlink
    </Button>
  );
}

export function RemovePlayerAccountButton({ id, name }: { id: string; name: string }) {
  const [pending, run] = useAction();
  return (
    <Button
      variant="ghost"
      size="sm"
      disabled={pending}
      onClick={() => {
        if (confirm(`Remove ${name} from your account? Past matches stay; it can be claimed again by the next upload.`)) {
          run(() => removePlayerAccount(id), `${name} removed`);
        }
      }}
    >
      Remove
    </Button>
  );
}

/** Deletes your account after you type DELETE; then back to the home page. */
export function DeleteAccountForm() {
  const router = useRouter();
  const [open, setOpen] = useState(false);
  const [value, setValue] = useState("");
  const [pending, start] = useTransition();

  if (!open) {
    return (
      <Button variant="destructive" className="justify-self-start" onClick={() => setOpen(true)}>
        Delete account…
      </Button>
    );
  }
  return (
    <form
      className="grid gap-3"
      onSubmit={(e) => {
        e.preventDefault();
        start(async () => {
          try {
            await deleteAccount(value);
            toast.success("Your account and all its data were deleted.");
            router.replace("/");
            router.refresh();
          } catch (err) {
            toast.error(err instanceof Error ? err.message : "Something went wrong");
          }
        });
      }}
    >
      <div className="grid gap-1.5">
        <Label htmlFor="delete-confirm">
          Type <span className="font-mono font-semibold">DELETE</span> to confirm. This can&apos;t be undone.
        </Label>
        <Input
          id="delete-confirm"
          autoComplete="off"
          autoFocus
          value={value}
          onChange={(e) => setValue(e.target.value)}
          className="max-w-60"
        />
      </div>
      <div className="flex gap-2">
        <Button type="submit" variant="destructive" disabled={pending || value.trim().toUpperCase() !== "DELETE"}>
          {pending ? "Deleting…" : "Delete my account"}
        </Button>
        <Button
          type="button"
          variant="ghost"
          disabled={pending}
          onClick={() => {
            setOpen(false);
            setValue("");
          }}
        >
          Cancel
        </Button>
      </div>
    </form>
  );
}
