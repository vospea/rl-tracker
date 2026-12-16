import { Suspense } from "react";
import Link from "next/link";
import { LiveStatus } from "@/components/live-status";
import { Logo } from "@/components/logo";
import { NavLinks } from "@/components/nav-links";
import { UserMenu } from "@/components/user-menu";

export function Nav() {
  return (
    <header className="sticky top-0 z-40 border-b bg-background/80 backdrop-blur">
      <div className="mx-auto flex h-14 w-full max-w-6xl items-center gap-6 px-4 sm:px-6">
        <Link href="/" className="flex items-center gap-2 font-semibold tracking-tight">
          <Logo className="h-6" />
          RL Tracker
        </Link>
        {/* The active link depends on the URL, which is only known at request time. */}
        <Suspense fallback={<NavLinks />}>
          <NavLinks highlightActive />
        </Suspense>
        <div className="ml-auto flex items-center gap-3">
          <LiveStatus />
          <Suspense fallback={<div className="size-8" />}>
            <UserMenu />
          </Suspense>
        </div>
      </div>
    </header>
  );
}
