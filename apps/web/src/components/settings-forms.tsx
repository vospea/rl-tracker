"use client";

import { useState, useTransition } from "react";
import { toast } from "sonner";
import { removePlayerAccount, revokeDevice, setSessionGap } from "@/app/actions";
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
