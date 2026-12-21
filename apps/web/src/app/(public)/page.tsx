import Link from "next/link";
import type { Metadata } from "next";
import {
  ArrowRightIcon,
  CheckIcon,
  DownloadIcon,
  FeatherIcon,
  FlameIcon,
  HardDriveIcon,
  LayoutDashboardIcon,
  MonitorIcon,
  ShieldCheckIcon,
  UploadIcon,
  XIcon,
} from "lucide-react";
import { Logo } from "@/components/logo";
import { SteamIcon } from "@/components/login-form";
import { AppPreview } from "@/components/landing/app-preview";
import {
  Brackets,
  Chips,
  CodeTile,
  Eyebrow,
  FRIENDS,
  Keycap,
  LineChart,
  LOSSES,
  MMR_GAIN,
  MMR_NOW,
  MMR_SERIES,
  MockAvatar,
  NET,
  PLAYLISTS,
  RECENT,
  SESSION,
  Signed,
  STREAK,
  UploadToast,
  WINS,
} from "@/components/landing/mock";
import { RevealOnScroll } from "@/components/landing/reveal-on-scroll";
import { FULL_DOWNLOAD_URL, SMALL_DOWNLOAD_URL } from "@/lib/downloads";
import { cn } from "@/lib/utils";

export const metadata: Metadata = {
  title: "RL Tracker · Rocket League win streaks, session gains and MMR",
  description:
    "RL Tracker is a free tracker for Rocket League: win streaks, session gains, stats and MMR per playlist, shared with your friends. Made by Lex Wuestenenk.",
};

const EMAIL = "lex.wuestenenk@hotmail.com";

/** Delay for the `rise` / `data-reveal` entrance animations. */
const delay = (ms: number) => ({ "--d": `${ms}ms` }) as React.CSSProperties;

const primaryCta =
  "group inline-flex h-12 items-center gap-2 rounded-md bg-brand px-6 text-[15px] font-semibold text-black shadow-[0_10px_40px_-12px_var(--brand)] transition hover:-translate-y-0.5 hover:bg-brand-hover hover:shadow-[0_16px_50px_-12px_var(--brand)]";
const secondaryCta =
  "group inline-flex h-12 items-center gap-2 rounded-md border border-white/12 bg-white/[0.03] px-5 text-[15px] font-medium transition hover:-translate-y-0.5 hover:border-white/25 hover:bg-white/[0.06]";
const sectionTitle = "font-display text-5xl leading-[0.9] font-bold uppercase italic sm:text-6xl";
const hudLabel = "font-mono text-[10px] tracking-[0.18em] text-muted-foreground uppercase";

/** The public home page: what RL Tracker is and who makes it. Signed-in visitors go to /dashboard (see proxy.ts). */
export default function HomePage() {
  return (
    <div className="relative overflow-x-clip">
      <RevealOnScroll />
      <Hero />
      <Showcase />
      <Features />
      <HowItWorks />
      <Closing />
    </div>
  );
}

/** `download` adds a button that scrolls to the download choice (left out inside it). */
function Ctas({ className, download = true }: { className?: string; download?: boolean }) {
  return (
    <div className={cn("flex flex-wrap gap-3", className)}>
      <Link href="/login" className={primaryCta}>
        Start tracking
        <ArrowRightIcon className="size-4 transition-transform group-hover:translate-x-1" aria-hidden />
      </Link>
      {download && (
        <a href="#download" className={secondaryCta}>
          <DownloadIcon
            className="size-4 text-muted-foreground transition-colors group-hover:text-foreground"
            aria-hidden
          />
          Download for Windows
        </a>
      )}
    </div>
  );
}

const CLIENTS = [
  {
    href: FULL_DOWNLOAD_URL,
    file: "rl-tracker-full.exe",
    icon: LayoutDashboardIcon,
    name: "Full client",
    text: "Uploads your matches and has the whole site in its window: dashboard, matches, friends and settings.",
    recommended: true,
  },
  {
    href: SMALL_DOWNLOAD_URL,
    file: "rl-tracker-app.exe",
    icon: FeatherIcon,
    name: "Small client",
    text: "Only uploads your matches, from a tiny tray window. Your stats are on this website.",
    recommended: false,
  },
];

/** The two desktop clients, side by side. */
function DownloadChoice() {
  return (
    <div className="grid w-full max-w-3xl gap-4 text-left sm:grid-cols-2">
      {CLIENTS.map((c) => (
        <a
          key={c.file}
          href={c.href}
          className={cn(
            "group grid gap-3 rounded-lg border bg-[#0f1012]/80 p-6 transition hover:-translate-y-0.5",
            c.recommended ? "border-brand/40 hover:border-brand/70" : "border-white/[0.07] hover:border-white/20",
          )}
        >
          <div className="flex items-center gap-3">
            <span className="flex size-10 items-center justify-center rounded-md bg-white/[0.05] ring-1 ring-white/10">
              <c.icon className={cn("size-5", c.recommended ? "text-brand" : "text-muted-foreground")} aria-hidden />
            </span>
            <span className="text-lg font-semibold">{c.name}</span>
            {c.recommended && (
              <span className="ml-auto rounded-full bg-brand/15 px-2.5 py-0.5 text-xs font-medium text-brand">
                Recommended
              </span>
            )}
          </div>
          <p className="text-sm leading-relaxed text-muted-foreground">{c.text}</p>
          <span className="mt-1 inline-flex items-center gap-2 text-sm font-medium">
            <DownloadIcon className="size-4 text-muted-foreground transition-colors group-hover:text-foreground" aria-hidden />
            Download <span className="font-mono text-xs text-muted-foreground">{c.file}</span>
          </span>
        </a>
      ))}
      <p className="text-center text-xs text-muted-foreground sm:col-span-2">
        Windows only. Run one of the two: they share the same link, so you can switch at any time.
      </p>
    </div>
  );
}

/* ---------------------------------------------------------------- hero */

function Hero() {
  return (
    <section className="relative isolate">
      {/* Atmosphere: a grid, an accent light top right and a blue one bottom left. */}
      <div aria-hidden className="bg-grid absolute inset-0 -z-10" />
      <div
        aria-hidden
        className="absolute -top-40 right-[-10%] -z-10 size-[42rem] rounded-full bg-brand/[0.12] blur-[120px]"
      />
      <div
        aria-hidden
        className="absolute bottom-[-20%] left-[-15%] -z-10 size-[36rem] rounded-full bg-team-blue/[0.08] blur-[120px]"
      />

      <div className="mx-auto grid w-full max-w-6xl items-center gap-16 px-4 pt-14 pb-24 sm:px-6 sm:pt-20 lg:grid-cols-[1.1fr_1fr] lg:gap-10 lg:pt-24 lg:pb-32">
        <div className="grid justify-items-start gap-7">
          <span
            className="rise inline-flex items-center gap-2.5 rounded-full border border-white/10 bg-white/[0.03] py-1 pr-3.5 pl-1 text-xs text-muted-foreground"
            style={delay(0)}
          >
            <span className="flex size-6 items-center justify-center rounded-full bg-black ring-1 ring-white/10">
              <Logo className="h-3.5 text-white" />
            </span>
            <span className="font-medium text-foreground">RL Tracker</span>
            <span className="h-3 w-px bg-white/15" />
            Rocket League companion
          </span>

          <h1
            className="rise font-display text-[clamp(4.6rem,12vw,7.75rem)] leading-[0.84] font-extrabold tracking-[-0.01em] uppercase italic"
            style={delay(80)}
          >
            <span className="block">Keep the</span>
            <span className="block bg-gradient-to-r from-brand-light via-brand to-brand-deep bg-clip-text pr-4 text-transparent">
              streak
            </span>
            <span className="text-outline block pr-4">alive.</span>
          </h1>

          <p className="rise max-w-md text-lg leading-relaxed text-muted-foreground" style={delay(160)}>
            Track your Rocket League win streaks, session gains, stats and MMR for every playlist, and compare them with
            your friends.
          </p>

          <div className="rise grid gap-4" style={delay(240)}>
            <Ctas />
            <p className="text-xs text-muted-foreground">Free and non-commercial. Made by Lex Wuestenenk.</p>
          </div>
        </div>

        <div className="rise relative mx-auto w-full max-w-md lg:max-w-none" style={delay(320)}>
          <SessionHud />
        </div>
      </div>
    </section>
  );
}

/** The hero's "live session" panel, styled like an in-game HUD. Example data. */
function SessionHud() {
  return (
    <div className="relative">
      <div className="hud-cut bg-gradient-to-br from-white/25 via-white/[0.07] to-brand/40 p-px">
        <div className="hud-cut relative grid gap-6 bg-gradient-to-b from-[#16171a] to-[#0e0f11] p-6 sm:p-7">
          <div className="flex items-center justify-between font-mono text-[11px] tracking-[0.18em] uppercase">
            <span className="flex items-center gap-2 text-foreground">
              <span className="pulse-dot size-2 rounded-full bg-win" /> Live session
            </span>
            <span className="text-muted-foreground">Doubles · 2v2</span>
          </div>

          <div className="flex items-end justify-between gap-6">
            <div>
              <div className={hudLabel}>Win streak</div>
              <div className="flex items-start gap-1">
                <span className="font-display text-[7.5rem] leading-[0.8] font-extrabold italic">{STREAK}</span>
                <FlameIcon className="mt-1 size-9 fill-brand/25 text-brand" aria-hidden />
              </div>
            </div>
            <dl className="grid gap-3 text-right">
              <div>
                <dt className={hudLabel}>Session</dt>
                <dd className="font-display text-3xl font-bold italic">
                  <Signed value={NET} />
                </dd>
              </div>
              <div>
                <dt className={hudLabel}>Record</dt>
                <dd className="font-display text-3xl font-bold italic tabular-nums">
                  {WINS}–{LOSSES}
                </dd>
              </div>
            </dl>
          </div>

          <Chips results={SESSION} className="gap-1 sm:gap-1.5" chipClassName="size-5 text-[10px] sm:size-6 sm:text-[11px]" />

          <div className="grid gap-2 border-t border-white/[0.07] pt-5">
            <div className="flex items-baseline justify-between">
              <span className={hudLabel}>MMR</span>
              <span className="text-sm">
                <span className="font-semibold tabular-nums">{MMR_NOW.toLocaleString("en-US")}</span>{" "}
                <Signed value={MMR_GAIN} className="font-medium" />
              </span>
            </div>
            <LineChart id="hud-mmr" values={MMR_SERIES} color="var(--brand)" className="h-16" />
          </div>
        </div>
      </div>

      {/* Floating bits from the desktop client. */}
      <UploadToast className="absolute -bottom-9 -left-4 hidden sm:flex lg:-left-12" />
      <div className="absolute -top-5 -right-3 hidden items-center gap-2 rounded-lg border border-white/10 bg-[#141518]/95 px-3 py-2 text-xs shadow-xl shadow-black/50 backdrop-blur sm:flex lg:-right-6">
        <Keycap>F8</Keycap>
        <span className="text-muted-foreground">
          MMR read:{" "}
          <span className="font-semibold text-foreground tabular-nums">{MMR_NOW.toLocaleString("en-US")}</span>
        </span>
      </div>
    </div>
  );
}

/* ---------------------------------------------------------------- showcase */

function Showcase() {
  return (
    <section className="relative isolate border-t border-white/[0.05] bg-gradient-to-b from-[#0d0e10] to-[#0a0a0b] py-24 sm:py-32">
      <div
        aria-hidden
        className="absolute top-48 left-1/2 -z-10 h-[28rem] w-[60rem] max-w-full -translate-x-1/2 rounded-full bg-team-blue/[0.07] blur-[120px]"
      />
      <div className="mx-auto grid w-full max-w-6xl gap-12 px-4 sm:px-6">
        <div data-reveal className="grid gap-5 md:grid-cols-[1fr_auto] md:items-end">
          <div className="grid justify-items-start gap-4">
            <Eyebrow>Your dashboard</Eyebrow>
            <h2 className={sectionTitle}>
              Every match.
              <br />
              <span className="text-muted-foreground/60">One screen.</span>
            </h2>
          </div>
          <p className="max-w-sm text-muted-foreground md:text-right">
            Streaks, session gains, MMR and recent games for every playlist, right next to how your friends are doing.
          </p>
        </div>
        <div data-reveal style={delay(120)}>
          <AppPreview />
          <p className="mt-4 text-center font-mono text-[11px] tracking-wide text-muted-foreground/50">
            Example data. Your own dashboard fills in as you play.
          </p>
        </div>
      </div>
    </section>
  );
}

/* ---------------------------------------------------------------- features */

const card =
  "group relative overflow-hidden rounded-lg border border-white/[0.07] bg-gradient-to-b from-[#141518] to-[#0f1012] transition duration-300 hover:-translate-y-1 hover:border-white/15 hover:shadow-[0_24px_60px_-30px_rgba(0,0,0,0.9)]";
const inset = "rounded-md border border-white/[0.06] bg-black/30";

function Features() {
  return (
    <section id="features" className="relative scroll-mt-16 pt-8 pb-24 sm:pb-32">
      <div className="mx-auto grid w-full max-w-6xl gap-12 px-4 sm:px-6">
        <div data-reveal className="grid max-w-2xl justify-items-start gap-4">
          <Eyebrow>What it does</Eyebrow>
          <h2 className={sectionTitle}>Built for the grind.</h2>
        </div>

        <div className="grid gap-4 lg:grid-cols-6">
          {/* Streaks and session gains: the headline feature, widest card. */}
          <article data-reveal className={cn(card, "lg:col-span-4")}>
            <Brackets />
            <div className="grid h-full gap-8 p-7 sm:grid-cols-[1fr_1.15fr] sm:p-8">
              <div className="grid content-between gap-8">
                <FeatureText
                  icon={<FlameIcon className="size-5" />}
                  title="Streaks and session gains"
                  text="See your current win streak, your best run and how many games you're up or down this session, for every playlist."
                />
                <ul className="flex flex-wrap gap-2" aria-label="Streak per playlist">
                  {PLAYLISTS.map((p) => (
                    <li
                      key={p.code}
                      className="flex items-center gap-2 rounded-md border border-white/[0.06] bg-black/25 py-1 pr-2.5 pl-1 text-xs"
                    >
                      <CodeTile code={p.code} active={p.name === "Doubles"} />
                      <span className="text-muted-foreground">{p.name}</span>
                      <span className={cn("font-semibold", p.streak.type === "W" ? "text-win" : "text-loss")}>
                        {p.streak.type}
                        {p.streak.count}
                      </span>
                    </li>
                  ))}
                </ul>
              </div>
              <div className={cn(inset, "grid content-center gap-5 p-5")}>
                <div className="flex items-end justify-between">
                  <div>
                    <div className={hudLabel}>Current</div>
                    <div className="font-display text-6xl leading-none font-extrabold italic">
                      W<span className="text-brand">{STREAK}</span>
                    </div>
                  </div>
                  <div className="text-right">
                    <div className={hudLabel}>Best</div>
                    <div className="font-display text-3xl leading-none font-bold text-muted-foreground italic">W9</div>
                  </div>
                </div>
                <Chips results={SESSION} chipClassName="size-[18px] text-[9px]" />
                <div className="grid grid-cols-3 border-t border-white/[0.06] pt-4 text-center">
                  {[
                    { k: "Session", v: <Signed value={NET} /> },
                    { k: "Games", v: SESSION.length },
                    { k: "MMR", v: <Signed value={MMR_GAIN} /> },
                  ].map((s) => (
                    <div key={s.k}>
                      <div className="font-display text-2xl font-bold italic">{s.v}</div>
                      <div className="text-[11px] text-muted-foreground">{s.k}</div>
                    </div>
                  ))}
                </div>
              </div>
            </div>
          </article>

          {/* MMR from the scoreboard: a scanned scoreboard. */}
          <article data-reveal style={delay(80)} className={cn(card, "lg:col-span-2")}>
            <Brackets />
            <div className="grid h-full content-between gap-8 p-7 sm:p-8">
              <div className={cn(inset, "relative overflow-hidden p-4")}>
                <div className="grid gap-2 opacity-60">
                  {[
                    { n: "Kestrel", pts: 390 },
                    { n: "You", pts: 482 },
                  ].map((r) => (
                    <div key={r.n} className="flex items-center justify-between font-mono text-[11px]">
                      <span>{r.n}</span>
                      <span className="text-muted-foreground">{r.pts} pts</span>
                    </div>
                  ))}
                </div>
                <div className="mt-3 flex items-center justify-between rounded border border-dashed border-brand/60 bg-brand/[0.06] px-3 py-2">
                  <span className="font-mono text-[11px] text-muted-foreground">MMR</span>
                  <span className="font-mono text-sm font-semibold tabular-nums">
                    {MMR_NOW.toLocaleString("en-US")} <Signed value={RECENT[0].mmr} className="text-xs" />
                  </span>
                </div>
                <div
                  aria-hidden
                  className="scan absolute inset-x-0 top-1/2 h-px bg-gradient-to-r from-transparent via-brand to-transparent shadow-[0_0_12px_var(--brand)]"
                />
              </div>
              <FeatureText
                icon={<Keycap>F8</Keycap>}
                bare
                title="MMR from the scoreboard"
                text="Press a key on the results screen and the desktop client reads your MMR and how much you gained or lost."
              />
            </div>
          </article>

          {/* Friends and a leaderboard */}
          <article data-reveal className={cn(card, "lg:col-span-3")}>
            <Brackets />
            <div className="grid h-full content-between gap-8 p-7 sm:p-8">
              <div className="grid gap-1.5">
                {[...FRIENDS]
                  .sort((a, b) => b.net - a.net)
                  .slice(0, 3)
                  .map((f, i) => (
                    <div
                      key={f.name}
                      className={cn(
                        "flex items-center gap-3 rounded-md border border-white/[0.05] bg-black/25 px-3 py-2",
                        f.you && "border-brand/30 bg-brand/[0.07]",
                      )}
                    >
                      <span className="w-5 font-display text-lg font-bold text-muted-foreground italic">{i + 1}</span>
                      <MockAvatar initials={f.initials} tint={f.tint} online={f.online} />
                      <span className="flex-1 text-sm font-medium">{f.name}</span>
                      <span className="hidden text-xs text-muted-foreground sm:inline">{f.goals} goals</span>
                      <Signed value={f.net} className="w-8 text-right text-sm font-semibold" />
                    </div>
                  ))}
              </div>
              <FeatureText
                icon={<FriendsStack />}
                bare
                title="Friends and a leaderboard"
                text="Add friends to compare goals, saves, points and streaks, and to look at each other's matches."
              />
            </div>
          </article>

          {/* Only what it needs: quieter, flat surface. */}
          <article data-reveal style={delay(80)} className={cn(card, "bg-none bg-[#0c0d0f] lg:col-span-3")}>
            <Brackets />
            <ShieldCheckIcon
              aria-hidden
              strokeWidth={1}
              className="absolute -top-6 -right-6 size-44 text-white/[0.03] transition-colors duration-500 group-hover:text-brand/[0.07]"
            />
            <div className="relative grid h-full content-between gap-8 p-7 sm:p-8">
              <ul className="grid gap-2.5 text-sm">
                <PrivacyRow icon={<UploadIcon />} label="Uploaded" text="Match numbers: score, goals, MMR" />
                <PrivacyRow icon={<HardDriveIcon />} label="On your PC" text="Scoreboard screenshots" />
                <PrivacyRow icon={<XIcon />} never label="Never" text="Ads, analytics, selling your data" />
              </ul>
              <FeatureText
                icon={<ShieldCheckIcon className="size-5" />}
                title="Only what it needs"
                text="No ads, no analytics, nothing sold. Screenshots stay on your PC; only the numbers are uploaded."
              />
            </div>
          </article>
        </div>
      </div>
    </section>
  );
}

function FeatureText({ icon, title, text, bare }: { icon: React.ReactNode; title: string; text: string; bare?: boolean }) {
  return (
    <div className="grid content-start gap-3">
      {bare ? (
        <span className="flex h-9 items-center">{icon}</span>
      ) : (
        <span className="flex size-9 items-center justify-center rounded-md border border-brand/25 bg-brand/10 text-brand">
          {icon}
        </span>
      )}
      <h3 className="text-xl font-semibold tracking-tight">{title}</h3>
      <p className="text-sm leading-relaxed text-muted-foreground">{text}</p>
    </div>
  );
}

function FriendsStack() {
  return (
    <span className="flex -space-x-1.5">
      {FRIENDS.filter((f) => !f.you).map((f) => (
        <MockAvatar key={f.name} initials={f.initials} tint={f.tint} className="size-8 rounded-full ring-2 ring-[#121315]" />
      ))}
    </span>
  );
}

function PrivacyRow({ icon, label, text, never }: { icon: React.ReactNode; label: string; text: string; never?: boolean }) {
  return (
    <li className="flex items-center gap-3 border-b border-white/[0.05] pb-2.5 last:border-0 last:pb-0">
      <span
        className={cn(
          "flex size-7 shrink-0 items-center justify-center rounded-md [&_svg]:size-3.5",
          never ? "bg-loss/10 text-loss" : "bg-white/[0.05] text-muted-foreground",
        )}
      >
        {icon}
      </span>
      <span className="w-24 shrink-0 font-mono text-[11px] tracking-wide text-muted-foreground uppercase">{label}</span>
      <span>{text}</span>
    </li>
  );
}

/* ---------------------------------------------------------------- how it works */

const STEPS = [
  {
    title: "Sign in",
    text: "Sign in with the Steam or Epic Games account you play on.",
    visual: (
      <div className="flex h-11 items-center justify-center gap-2 rounded-md border border-white/10 bg-[#171a21] text-sm font-medium text-white">
        <SteamIcon /> Continue with Steam
      </div>
    ),
  },
  {
    title: "Link the desktop client",
    text: "Install the Windows client and link it to your account once.",
    visual: (
      <div className="flex h-11 items-center justify-between gap-3 rounded-md border border-white/10 bg-black/30 pr-2 pl-2">
        <span className="flex gap-1 font-mono text-sm font-semibold">
          {"7KQ2MX".split("").map((c, i) => (
            <span key={i} className="flex h-7 w-5 items-center justify-center rounded-[4px] bg-white/[0.06]">
              {c}
            </span>
          ))}
        </span>
        <span className="flex items-center gap-1 rounded bg-win/15 px-2 py-1 text-xs font-medium text-win">
          <CheckIcon className="size-3" aria-hidden /> Linked
        </span>
      </div>
    ),
  },
  {
    title: "Play",
    text: "Every online match you finish shows up on your dashboard by itself.",
    visual: <UploadToast className="w-full py-2 shadow-none" />,
  },
];

function HowItWorks() {
  return (
    <section
      id="how-it-works"
      className="relative isolate scroll-mt-16 border-y border-white/[0.05] bg-[#0d0e10] py-24 sm:py-32"
    >
      <div aria-hidden className="bg-grid absolute inset-0 -z-10 rotate-180 opacity-70" />
      <div className="mx-auto grid w-full max-w-6xl gap-14 px-4 sm:px-6">
        <div data-reveal className="grid justify-items-start gap-4 md:justify-items-center md:text-center">
          <Eyebrow>How it works</Eyebrow>
          <h2 className={sectionTitle}>
            Three steps. <span className="text-brand">Then just play.</span>
          </h2>
        </div>

        <ol className="relative grid gap-12 md:grid-cols-3 md:gap-6">
          {/* The connecting line: down the left on phones, across the top on wider screens. */}
          <span
            aria-hidden
            className="absolute top-2 bottom-2 left-[27px] w-px bg-gradient-to-b from-white/5 via-brand/50 to-white/5 md:top-[27px] md:right-[16.6%] md:bottom-auto md:left-[16.6%] md:h-px md:w-auto md:bg-gradient-to-r"
          />
          {STEPS.map((step, i) => (
            <li
              key={step.title}
              data-reveal
              style={delay(i * 120)}
              className="grid grid-cols-[56px_1fr] content-start gap-5 md:grid-cols-1 md:justify-items-center md:text-center"
            >
              <span className="hud-cut relative flex size-14 items-center justify-center bg-gradient-to-br from-brand/70 to-white/10 p-px">
                <span className="hud-cut flex size-full items-center justify-center bg-[#121315] font-display text-2xl font-extrabold italic">
                  0{i + 1}
                </span>
              </span>
              <div className="grid content-start gap-4 md:justify-items-center">
                <div className="grid gap-1.5 md:justify-items-center">
                  <h3 className="text-lg font-semibold">{step.title}</h3>
                  <p className="max-w-xs text-sm text-muted-foreground">{step.text}</p>
                </div>
                <div className="w-full max-w-[17.5rem] text-left">{step.visual}</div>
              </div>
            </li>
          ))}
        </ol>

        <p
          data-reveal
          className="mx-auto flex max-w-2xl items-start gap-3 rounded-md border border-white/[0.06] bg-white/[0.02] px-4 py-3 text-sm text-muted-foreground"
        >
          <MonitorIcon className="mt-0.5 size-4 shrink-0" aria-hidden />
          The client reads Rocket League&apos;s built-in Stats API on your PC. It needs Windows, and the game set to
          windowed or borderless for its notifications.
        </p>
      </div>
    </section>
  );
}

/* ---------------------------------------------------------------- closing */

function Closing() {
  return (
    <section id="download" className="relative isolate scroll-mt-16 overflow-hidden py-24 sm:py-32">
      <div
        aria-hidden
        className="absolute bottom-[-30%] left-1/2 -z-10 h-[30rem] w-[50rem] -translate-x-1/2 rounded-full bg-brand/[0.09] blur-[120px]"
      />
      <div className="mx-auto grid w-full max-w-6xl gap-16 px-4 sm:px-6">
        <div data-reveal className="grid justify-items-center gap-8 text-center">
          <span className="flex size-16 items-center justify-center rounded-xl bg-black shadow-[0_0_60px_-12px_var(--brand)] ring-1 ring-white/10">
            <Logo className="h-9 text-white" />
          </span>
          <h2 className="font-display text-[clamp(3.25rem,9vw,5rem)] leading-[0.88] font-extrabold uppercase italic">
            Next game&apos;s
            <br />
            <span className="text-brand">on the board.</span>
          </h2>
          <Ctas className="justify-center" download={false} />
          <DownloadChoice />
        </div>

        <div
          data-reveal
          className="mx-auto grid w-full max-w-3xl gap-5 rounded-lg border border-white/[0.07] bg-[#0f1012]/80 p-6 sm:grid-cols-[auto_1fr] sm:p-8"
        >
          <span className="flex size-11 items-center justify-center rounded-md bg-gradient-to-br from-brand to-brand-deep font-display text-lg font-extrabold text-black italic">
            LW
          </span>
          <div className="grid gap-2">
            <h2 className="text-lg font-semibold">Who makes it</h2>
            <p className="text-sm leading-relaxed text-muted-foreground">
              RL Tracker is a small, free project by Lex Wuestenenk (vospea), built to track games with friends. Questions or
              requests about your data:{" "}
              <a
                className="text-foreground underline decoration-brand/50 underline-offset-4 transition-colors hover:decoration-brand"
                href={`mailto:${EMAIL}`}
              >
                {EMAIL}
              </a>
              . See the{" "}
              <Link
                className="text-foreground underline decoration-brand/50 underline-offset-4 transition-colors hover:decoration-brand"
                href="/privacy"
              >
                privacy policy
              </Link>{" "}
              for what is stored and how to remove it.
            </p>
          </div>
        </div>
      </div>
    </section>
  );
}
