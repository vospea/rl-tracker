import Link from "next/link";
import { Barlow_Condensed } from "next/font/google";
import { Logo } from "@/components/logo";
import { SiteHeader } from "@/components/landing/site-header";
import { DOWNLOAD_URL, RELEASES_URL } from "@/lib/downloads";

/** Condensed, sporty display face for headings on the public pages. */
const barlow = Barlow_Condensed({
  variable: "--font-barlow",
  subsets: ["latin"],
  weight: ["600", "700", "800"],
  style: ["normal", "italic"],
});

const EMAIL = "lex.wuestenenk@hotmail.com";

/** Pages you can see signed out (home, login, privacy): header, full-width main, and a footer with the owner and policy. */
export default function PublicLayout({ children }: { children: React.ReactNode }) {
  return (
    <div className={`${barlow.variable} flex min-h-svh flex-col bg-[#0a0a0b]`}>
      <SiteHeader />
      <main className="flex flex-1 flex-col">{children}</main>
      <SiteFooter />
    </div>
  );
}

function SiteFooter() {
  return (
    <footer className="relative border-t border-white/[0.06] bg-[#08080a]">
      <div
        aria-hidden
        className="absolute inset-x-0 top-0 h-px bg-gradient-to-r from-transparent via-brand/40 to-transparent"
      />
      <div className="mx-auto grid w-full max-w-6xl gap-10 px-4 py-12 sm:px-6 md:grid-cols-[1.6fr_1fr_1fr]">
        <div className="grid content-start gap-3">
          <Link href="/" className="flex items-center gap-2.5">
            <span className="flex size-8 items-center justify-center rounded-md bg-black ring-1 ring-white/10">
              <Logo className="h-5 text-white" />
            </span>
            <span className="font-display text-xl font-bold tracking-wide uppercase italic">
              RL <span className="text-brand">Tracker</span>
            </span>
          </Link>
          <p className="max-w-xs text-sm text-muted-foreground">
            Win streaks, session gains and MMR for every Rocket League playlist. Free and non-commercial.
          </p>
        </div>
        <FooterColumn title="Product">
          <Link href="/login">Sign in</Link>
          <a href={DOWNLOAD_URL}>Download for Windows</a>
          <a href={RELEASES_URL}>Release notes</a>
          <Link href="/#how-it-works">How it works</Link>
        </FooterColumn>
        <FooterColumn title="About">
          <Link href="/privacy">Privacy policy</Link>
          <a href={`mailto:${EMAIL}`}>Contact</a>
          <span className="text-muted-foreground/70">Made by Lex Wuestenenk (vospea)</span>
        </FooterColumn>
      </div>
      <div className="border-t border-white/[0.06]">
        <div className="mx-auto flex w-full max-w-6xl flex-col gap-2 px-4 py-5 text-xs text-muted-foreground/70 sm:flex-row sm:items-center sm:justify-between sm:px-6">
          <span>© 2026 Lex Wuestenenk (vospea) · RL Tracker</span>
          <span>
            Not affiliated with or endorsed by Psyonix or Epic Games. Rocket League is a trademark of Psyonix LLC.
          </span>
        </div>
      </div>
    </footer>
  );
}

function FooterColumn({ title, children }: { title: string; children: React.ReactNode }) {
  return (
    <div className="grid content-start gap-3 text-sm">
      <h2 className="font-mono text-[11px] tracking-[0.2em] text-muted-foreground/60 uppercase">{title}</h2>
      <div className="grid justify-items-start gap-2 text-muted-foreground [&_a]:transition-colors [&_a:hover]:text-foreground">
        {children}
      </div>
    </div>
  );
}
