import { Suspense } from "react";
import { redirect } from "next/navigation";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { Skeleton } from "@/components/ui/skeleton";
import { DevPasswordForm, SteamIcon } from "@/components/login-form";
import { Logo } from "@/components/logo";
import { passwordLoginEnabled } from "@/lib/auth";
import { getCurrentUser } from "@/lib/session";

export default function LoginPage(props: PageProps<"/login">) {
  return (
    <div className="mx-auto grid w-full max-w-sm gap-6 pt-10">
      <Suspense fallback={<Skeleton className="h-64 w-full" />}>
        <Login {...props} />
      </Suspense>
    </div>
  );
}

const ERRORS: Record<string, string> = {
  steam_cancelled: "Steam sign-in was cancelled.",
  steam_state: "Your sign-in attempt expired. Please try again.",
  steam_invalid: "Steam couldn't confirm the sign-in. Please try again.",
};

/** Only allow same-site relative redirects. */
function safeNext(v: string | string[] | undefined) {
  const s = Array.isArray(v) ? v[0] : v;
  return s && s.startsWith("/") && !s.startsWith("//") ? s : "/";
}

async function Login({ searchParams }: PageProps<"/login">) {
  const params = await searchParams;
  const next = safeNext(params.next);
  if (await getCurrentUser()) redirect(next);
  const error = typeof params.error === "string" ? (ERRORS[params.error] ?? "Sign-in failed. Please try again.") : null;

  return (
    <Card>
      <CardHeader>
        <Logo className="mb-2 h-10" />
        <CardTitle className="text-xl">Sign in to RL Tracker</CardTitle>
        <CardDescription>
          Sign in with the account you play Rocket League on. It proves which in-game player is you.
        </CardDescription>
      </CardHeader>
      <CardContent className="grid gap-6">
        {error && <p className="rounded-lg border border-destructive/40 bg-destructive/10 p-3 text-sm">{error}</p>}
        <div className="grid gap-2">
          <Button asChild size="lg" className="w-full bg-[#171a21] text-white hover:bg-[#2a475e]">
            {/* A plain link: the endpoint redirects to Steam. */}
            <a href={`/api/auth/steam/sign-in?callbackURL=${encodeURIComponent(next)}`}>
              <SteamIcon />
              Sign in with Steam
            </a>
          </Button>
          <Button size="lg" variant="outline" className="w-full" disabled>
            Sign in with Epic Games (coming soon)
          </Button>
        </div>
        {passwordLoginEnabled && <DevPasswordForm next={next} />}
      </CardContent>
    </Card>
  );
}
