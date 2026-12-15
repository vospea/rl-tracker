"use client";

import Link from "next/link";
import { usePathname } from "next/navigation";
import { cn } from "@/lib/utils";

const LINKS = [
  { href: "/", label: "Dashboard" },
  { href: "/matches", label: "Matches" },
  { href: "/settings", label: "Settings" },
];

export function NavLinks({ highlightActive = false }: { highlightActive?: boolean }) {
  return (
    <nav className="flex items-center gap-1 text-sm">
      {LINKS.map((l) => (
        <NavLink key={l.href} {...l} highlightActive={highlightActive} />
      ))}
    </nav>
  );
}

function NavLink({ href, label, highlightActive }: { href: string; label: string; highlightActive: boolean }) {
  return highlightActive ? <ActiveAwareLink href={href} label={label} /> : <PlainLink href={href} label={label} active={false} />;
}

function ActiveAwareLink({ href, label }: { href: string; label: string }) {
  const pathname = usePathname();
  const active = href === "/" ? pathname === "/" : pathname.startsWith(href);
  return <PlainLink href={href} label={label} active={active} />;
}

function PlainLink({ href, label, active }: { href: string; label: string; active: boolean }) {
  return (
    <Link
      href={href}
      className={cn(
        "rounded-md px-3 py-1.5 text-muted-foreground transition-colors hover:text-foreground",
        active && "bg-muted text-foreground",
      )}
    >
      {label}
    </Link>
  );
}
