import { Suspense } from "react";
import Link from "next/link";
import { redirect } from "next/navigation";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { Skeleton } from "@/components/ui/skeleton";
import { DevPasswordForm, EpicSignInButton, SteamIcon } from "@/components/login-form";
import { Logo } from "@/components/logo";
import { epicEnabled, passwordLoginEnabled } from "@/lib/auth";
import { getCurrentUser } from "@/lib/session";

export default function LoginPage(props: PageProps<"/login">) {
  return (
    // Fills the space between header and footer, with the card in the middle.
    <div className="relative flex flex-1 items-center justify-center overflow-x-clip px-4 py-12">
      {/* A soft accent glow behind the card. */}
      <div
        aria-hidden
        className="pointer-events-none absolute top-1/2 left-1/2 size-[32rem] -translate-x-1/2 -translate-y-1/2 rounded-full bg-brand/10 blur-3xl"
      />
      <div className="relative w-full max-w-sm">
        <Suspense fallback={<Skeleton className="h-80 w-full rounded-xl" />}>
          <Login {...props} />
        </Suspense>
      </div>
    </div>
  );
}

const ERRORS: Record<string, string> = {
  steam_cancelled: "Steam sign-in was cancelled.",
  steam_state: "Your sign-in attempt expired. Please try again.",
  steam_invalid: "Steam couldn't confirm the sign-in. Please try again.",
  access_denied: "Epic sign-in was cancelled.",
};

/** Only allow same-site relative redirects. */
function safeNext(v: string | string[] | undefined) {
  const s = Array.isArray(v) ? v[0] : v;
  return s && s.startsWith("/") && !s.startsWith("//") ? s : "/dashboard";
}

async function Login({ searchParams }: PageProps<"/login">) {
  const params = await searchParams;
  const next = safeNext(params.next);
  if (await getCurrentUser()) redirect(next);
  const error = typeof params.error === "string" ? (ERRORS[params.error] ?? "Sign-in failed. Please try again.") : null;

  return (
    <Card className="shadow-2xl shadow-black/40">
      <CardHeader className="justify-items-center gap-2 pt-2 text-center">
        <span className="mb-2 flex size-14 items-center justify-center rounded-2xl bg-black ring-1 ring-foreground/10">
          <Logo className="h-8 text-white" />
        </span>
        <CardTitle className="text-xl">Welcome to RL Tracker</CardTitle>
        <CardDescription className="text-balance">
          Sign in with the account you play Rocket League on. It proves which in-game player is you.
        </CardDescription>
      </CardHeader>
      <CardContent className="grid gap-5">
        {error && (
          <p role="alert" className="rounded-lg border border-destructive/40 bg-destructive/10 p-3 text-sm">
            {error}
          </p>
        )}
        <div className="grid gap-2">
          <Button asChild size="lg" className="h-10 w-full bg-[#171a21] text-white hover:bg-[#2a475e]">
            {/* A plain link: the endpoint redirects to Steam. */}
            <a href={`/api/auth/steam/sign-in?callbackURL=${encodeURIComponent(next)}`}>
              <SteamIcon />
              Continue with Steam
            </a>
          </Button>
          {epicEnabled ? (
            <EpicSignInButton next={next} />
          ) : (
            <Button size="lg" variant="outline" className="h-10 w-full" disabled>
              Epic Games
              <span className="text-xs font-normal text-muted-foreground">coming soon</span>
            </Button>
          )}
        </div>
        {passwordLoginEnabled && <DevPasswordForm next={next} />}
        <p className="text-center text-xs text-balance text-muted-foreground">
          We only receive your account ID, name and picture, never your password. See the{" "}
          <Link href="/privacy" className="underline underline-offset-4 hover:text-foreground">
            privacy policy
          </Link>
          .
        </p>
      </CardContent>
    </Card>
  );
}
