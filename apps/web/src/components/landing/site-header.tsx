"use client";

import Link from "next/link";
import { usePathname } from "next/navigation";
import { ArrowRightIcon } from "lucide-react";
import { Logo } from "@/components/logo";
import { cn } from "@/lib/utils";

export const RELEASES_URL = "https://github.com/vospea/rl-tracker/releases/latest";
/** The newest tray app itself: GitHub redirects this to the file in the latest release (the workflow always names it rl-tracker-app.exe). */
export const DOWNLOAD_URL = `${RELEASES_URL}/download/rl-tracker-app.exe`;

const NAV = [
  { href: "/#features", label: "Features" },
  { href: "/#how-it-works", label: "How it works" },
  { href: "/#download", label: "Download" },
  { href: "/privacy", label: "Privacy" },
];

/** The public site's top bar: brand, section links, and sign in (left out on the login page itself). */
export function SiteHeader() {
  const pathname = usePathname();
  return (
    <header className="sticky top-0 z-40 border-b border-white/[0.06] bg-[#0a0a0b]/75 backdrop-blur-xl">
      <div className="mx-auto flex h-16 w-full max-w-6xl items-center gap-8 px-4 sm:px-6">
        <Link href="/" className="group flex items-center gap-2.5" aria-label="RL Tracker home">
          <span className="flex size-8 items-center justify-center rounded-md bg-black ring-1 ring-white/10 transition group-hover:ring-brand/40">
            <Logo className="h-5 text-white" />
          </span>
          <span className="font-display text-xl font-bold tracking-wide uppercase italic">
            RL <span className="text-brand">Tracker</span>
          </span>
        </Link>
        <nav className="hidden items-center gap-1 md:flex" aria-label="Main">
          {NAV.map((item) => (
            <a
              key={item.label}
              href={item.href}
              className={cn(
                "relative rounded-md px-3 py-2 text-sm text-muted-foreground transition-colors hover:text-foreground",
                "after:absolute after:inset-x-3 after:bottom-1 after:h-px after:origin-left after:scale-x-0 after:bg-brand after:transition-transform hover:after:scale-x-100",
                pathname === item.href && "text-foreground",
              )}
            >
              {item.label}
            </a>
          ))}
        </nav>
        {pathname !== "/login" && (
          <Link
            href="/login"
            className="group ml-auto inline-flex h-9 items-center gap-1.5 rounded-md bg-brand px-4 text-sm font-semibold text-black transition hover:bg-brand-hover hover:shadow-[0_0_24px_-6px_var(--brand)]"
          >
            Sign in
            <ArrowRightIcon className="size-4 transition-transform group-hover:translate-x-0.5" aria-hidden />
          </Link>
        )}
      </div>
    </header>
  );
}
