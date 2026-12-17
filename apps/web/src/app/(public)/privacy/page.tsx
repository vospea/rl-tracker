import type { Metadata } from "next";

export const metadata: Metadata = { title: "Privacy policy · RL Tracker" };

export default function PrivacyPage() {
  return (
    <article className="mx-auto grid w-full max-w-2xl gap-6 px-4 py-12 text-sm leading-relaxed [&_h2]:mt-2 [&_h2]:text-base [&_h2]:font-semibold [&_li]:ml-5 [&_li]:list-disc [&_p]:text-muted-foreground [&_li]:text-muted-foreground">
      <header className="grid gap-1">
        <h1 className="text-2xl font-semibold tracking-tight">Privacy policy</h1>
        <p>Last updated December 17, 2026</p>
      </header>

      <p>
        RL Tracker is a small, non-commercial site where friends track their Rocket League matches. This page says what it
        stores and why.
      </p>

      <h2>What we store</h2>
      <ul className="grid gap-1.5">
        <li>
          <strong className="text-foreground">Your sign-in account</strong>: when you sign in with Steam or Epic Games, your
          account ID, display name and profile picture. If you link Discord, its account ID and name. We never see your
          passwords.
        </li>
        <li>
          <strong className="text-foreground">Your matches</strong>: for each match you play: playlist, arena, score, result,
          and your own in-game name, ID and stats (goals, assists, saves, shots, score).
        </li>
        <li>
          <strong className="text-foreground">MMR</strong>: when you press the screenshot key, the client reads MMR from the
          scoreboard on your PC. Only the numbers are uploaded; the screenshots stay on your computer.
        </li>
        <li>
          <strong className="text-foreground">Your devices</strong>: the name of each PC you link and when it last checked in.
        </li>
        <li>
          <strong className="text-foreground">Settings</strong> you choose on the site, and a session cookie that keeps you
          signed in.
        </li>
      </ul>

      <h2>How it is used</h2>
      <p>
        Only to run the site: to show your stats, streaks and MMR to you and to the friends you accept. Data is stored on
        the operator&apos;s own server in the Netherlands.
        There are no ads or analytics, and nothing is sold or shared with anyone.
      </p>

      <h2>Friends</h2>
      <p>
        Other users can find you by your display name and send you a friend request. Once you accept, you both see each
        other&apos;s profile: overall stats, streaks, playlists, MMR and match history, and whether your desktop client is
        running. If you and a friend both uploaded the same match, you each see that the other was in it (as a teammate or an
        opponent). Removing a friend stops all of this right away.
      </p>

      <h2>Other players</h2>
      <p>
        The desktop client sends the whole scoreboard, including the names, in-game IDs and stats of the other players.
        The server keeps only your own line and discards the rest straight away: nothing about other players is stored or
        logged. If you were in a match with an RL Tracker user but don&apos;t use it yourself, we hold no data about you.
      </p>

      <h2>Why we may use it</h2>
      <p>
        You sign up and install the client to have your matches tracked, so your data is processed to provide that service
        to you (GDPR article 6(1)(b)).
      </p>

      <h2>How long it is kept</h2>
      <p>
        Until you delete it. You can delete single matches on the Matches page, and your whole account in Settings; that
        removes all of your data right away. Unlinked PCs are removed right away too.
      </p>

      <h2>Your rights</h2>
      <p>
        You can ask to see, correct, export or delete your data at any time. You can delete matches, unlink PCs and delete your
        whole account yourself on the site; for anything else, email us and it will be handled within 30 days. If you are unhappy with how your data is handled,
        you can complain to the Dutch data protection authority, the{" "}
        <a className="underline underline-offset-4" href="https://autoriteitpersoonsgegevens.nl">
          Autoriteit Persoonsgegevens
        </a>
        .
      </p>

      <h2>Contact</h2>
      <p>
        RL Tracker is run by Lex Wuestenenk, who publishes it as vospea.{" "}
        <a className="underline underline-offset-4" href="mailto:lex.wuestenenk@hotmail.com">
          lex.wuestenenk@hotmail.com
        </a>
      </p>
    </article>
  );
}
