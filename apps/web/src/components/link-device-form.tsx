"use client";

import { useState, useTransition } from "react";
import Link from "next/link";
import { CheckCircle2Icon, MonitorIcon, XCircleIcon } from "lucide-react";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";

type Done = { approved: boolean; deviceName: string };

export function LinkDeviceForm({ initialCode, deviceName }: { initialCode: string; deviceName: string | null }) {
  const [code, setCode] = useState(initialCode);
  const [error, setError] = useState<string | null>(null);
  const [done, setDone] = useState<Done | null>(null);
  const [pending, start] = useTransition();

  const send = (approve: boolean) =>
    start(async () => {
      setError(null);
      const res = await fetch("/api/device/approve", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ userCode: code, approve }),
      });
      const body = await res.json().catch(() => ({}));
      if (!res.ok) {
        setError(body.error_description ?? "Something went wrong. Try again.");
        return;
      }
      setDone({ approved: approve, deviceName: body.deviceName });
    });

  if (done) {
    return done.approved ? (
      <div className="grid gap-3 text-sm">
        <p className="flex items-center gap-2 font-medium">
          <CheckCircle2Icon className="size-5 text-win" aria-hidden /> {done.deviceName} is linked
        </p>
        <p className="text-muted-foreground">
          You can close this tab. The client finishes linking within a few seconds and uploads every match from now on.
        </p>
        <Button asChild variant="outline" className="justify-self-start">
          <Link href="/dashboard">Go to dashboard</Link>
        </Button>
      </div>
    ) : (
      <p className="flex items-center gap-2 text-sm">
        <XCircleIcon className="size-5 text-loss" aria-hidden /> Denied. The client was not linked.
      </p>
    );
  }

  return (
    <form
      className="grid gap-4"
      onSubmit={(e) => {
        e.preventDefault();
        send(true);
      }}
    >
      {deviceName && (
        <p className="flex items-center gap-2 rounded-lg border bg-muted/40 p-3 text-sm">
          <MonitorIcon className="size-4 text-muted-foreground" aria-hidden />
          <span>
            <strong>{deviceName}</strong> wants to upload matches to your account.
          </span>
        </p>
      )}
      <div className="grid gap-1.5">
        <Label htmlFor="code">Code shown in the client</Label>
        <Input
          id="code"
          value={code}
          onChange={(e) => setCode(e.target.value)}
          placeholder="ABCD-EFGH"
          className="h-12 text-center font-mono text-xl tracking-[0.3em] uppercase"
          autoComplete="off"
          required
        />
        <p className="text-xs text-muted-foreground">Only approve a code you started yourself, on your own PC.</p>
      </div>
      {error && <p className="text-sm text-destructive">{error}</p>}
      <div className="grid grid-cols-2 gap-2">
        <Button type="submit" disabled={pending}>
          Approve
        </Button>
        <Button type="button" variant="outline" disabled={pending} onClick={() => send(false)}>
          Deny
        </Button>
      </div>
    </form>
  );
}
