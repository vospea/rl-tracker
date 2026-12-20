"use client";

import { useState, useTransition } from "react";
import { useRouter } from "next/navigation";
import { toast } from "sonner";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { authClient } from "@/lib/auth-client";

/** Email + password, only rendered in development (DEV_PASSWORD_LOGIN). */
export function DevPasswordForm({ next }: { next: string }) {
  const router = useRouter();
  const [pending, start] = useTransition();
  const [name, setName] = useState("");
  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");

  const submit = (mode: "in" | "up") =>
    start(async () => {
      const { error } =
        mode === "in"
          ? await authClient.signIn.email({ email, password })
          : await authClient.signUp.email({ email, password, name: name || email.split("@")[0] });
      if (error) {
        toast.error(error.message ?? "Sign-in failed");
        return;
      }
      router.replace(next);
      router.refresh();
    });

  return (
    <form
      className="grid gap-3 border-t pt-5"
      onSubmit={(e) => {
        e.preventDefault();
        submit("in");
      }}
    >
      <p className="text-xs font-medium uppercase tracking-wide text-muted-foreground">Development login</p>
      <div className="grid gap-1.5">
        <Label htmlFor="name">Name (for new accounts)</Label>
        <Input id="name" value={name} onChange={(e) => setName(e.target.value)} autoComplete="nickname" />
      </div>
      <div className="grid gap-1.5">
        <Label htmlFor="email">Email</Label>
        <Input id="email" type="email" required value={email} onChange={(e) => setEmail(e.target.value)} autoComplete="email" />
      </div>
      <div className="grid gap-1.5">
        <Label htmlFor="password">Password</Label>
        <Input
          id="password"
          type="password"
          required
          minLength={8}
          value={password}
          onChange={(e) => setPassword(e.target.value)}
          autoComplete="current-password"
        />
      </div>
      <div className="grid grid-cols-2 gap-2">
        <Button type="submit" disabled={pending}>
          Sign in
        </Button>
        <Button type="button" variant="outline" disabled={pending} onClick={() => submit("up")}>
          Create account
        </Button>
      </div>
    </form>
  );
}

export function SteamIcon() {
  return (
    <svg viewBox="0 0 24 24" fill="currentColor" aria-hidden className="size-5">
      <path d="M11.979 0C5.678 0 .511 4.86.022 11.037l6.432 2.658a3.387 3.387 0 0 1 1.912-.59c.064 0 .125.004.188.006l2.861-4.142V8.91a4.528 4.528 0 0 1 4.524-4.524c2.494 0 4.524 2.031 4.524 4.527s-2.03 4.525-4.524 4.525h-.105l-4.076 2.911c0 .052.004.105.004.159 0 1.875-1.515 3.396-3.39 3.396-1.635 0-3.016-1.173-3.331-2.727L.436 15.27C1.862 20.307 6.486 24 11.979 24c6.627 0 11.999-5.373 11.999-12S18.605 0 11.979 0ZM7.54 18.21l-1.473-.61c.262.543.714.999 1.314 1.25a2.551 2.551 0 0 0 3.337-3.337 2.547 2.547 0 0 0-1.947-1.564 2.526 2.526 0 0 0-1.231.106l1.522.63a1.876 1.876 0 0 1-1.44 3.464Zm11.415-9.303a3.02 3.02 0 0 0-3.015-3.015 3.015 3.015 0 1 0 3.015 3.015Zm-5.273-.005a2.264 2.264 0 1 1 4.531 0 2.264 2.264 0 0 1-4.531 0Z" />
    </svg>
  );
}

/** Starts Epic sign-in (better-auth sends the browser to Epic and back). */
export function EpicSignInButton({ next }: { next: string }) {
  const [pending, start] = useTransition();
  return (
    <Button
      size="lg"
      className="h-10 w-full bg-[#2a2a2a] text-white hover:bg-[#3a3a3a]"
      disabled={pending}
      onClick={() =>
        start(async () => {
          const { error } = await authClient.signIn.social({
            provider: "epic",
            callbackURL: next,
            errorCallbackURL: "/login",
          });
          if (error) toast.error(error.message ?? "Couldn't start Epic sign-in");
        })
      }
    >
      <EpicIcon />
      Continue with Epic Games
    </Button>
  );
}

/** Simple "E" mark for the Epic button (not Epic's logo). */
export function EpicIcon() {
  return (
    <svg viewBox="0 0 24 24" aria-hidden className="size-4" fill="currentColor">
      <path d="M7 4h10v3h-6.5v3.5H16v3h-5.5V17H17v3H7z" />
    </svg>
  );
}
