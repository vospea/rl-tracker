import { Suspense } from "react";
import Link from "next/link";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { Skeleton } from "@/components/ui/skeleton";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";
import { DOWNLOAD_URL } from "@/lib/downloads";
import { LinkDiscordButton, LinkEpicButton, UnlinkButton } from "@/components/connected-accounts";
import { DiscordIcon, EpicIcon, SteamIcon } from "@/components/login-form";
import { DeleteAccountForm, RemovePlayerAccountButton, RevokeDeviceButton, SessionGapForm } from "@/components/settings-forms";
import { discordEnabled, epicEnabled } from "@/lib/auth";
import { db } from "@/lib/db";
import { relativeTime } from "@/lib/format";
import { getDevices, getPlayerAccounts } from "@/lib/queries";
import { requireUser } from "@/lib/session";
import { getSettings } from "@/lib/settings";

export default function SettingsPage(props: PageProps<"/settings">) {
  return (
    <div className="grid gap-6">
      <div>
        <h1 className="text-2xl font-semibold tracking-tight">Settings</h1>
        <p className="text-sm text-muted-foreground">Desktop client, in-game accounts and sessions.</p>
      </div>
      <Suspense fallback={<Skeleton className="h-96 w-full" />}>
        <SettingsContent {...props} />
      </Suspense>
    </div>
  );
}


const STEAM_LINK_URL = `/api/auth/steam/sign-in?link=1&callbackURL=${encodeURIComponent("/settings")}`;

const SETTINGS_ERRORS: Record<string, string> = {
  steam_in_use: "That Steam account is already linked to another RL Tracker account.",
  account_already_linked_to_different_user:
    "That account already belongs to another RL Tracker account. Sign in with it and delete or unlink it there first.",
};

async function SettingsContent({ searchParams }: PageProps<"/settings">) {
  const user = await requireUser("/settings");
  const error = (await searchParams).error;
  const [settings, devices, accounts, logins] = await Promise.all([
    getSettings(user.id),
    getDevices(user.id),
    getPlayerAccounts(user.id),
    db.account.findMany({ where: { userId: user.id }, select: { id: true, providerId: true, accountId: true } }),
  ]);
  const steam = logins.find((a) => a.providerId === "steam");
  const discord = logins.find((a) => a.providerId === "discord");
  const epic = logins.find((a) => a.providerId === "epic");

  return (
    <>
      {typeof error === "string" && (
        <p className="rounded-lg border border-destructive/40 bg-destructive/10 p-3 text-sm">
          {SETTINGS_ERRORS[error] ?? "Something went wrong. Please try again."}
        </p>
      )}

      <Card>
        <CardHeader>
          <CardTitle>Connected accounts</CardTitle>
          <CardDescription>
            Signing in with Steam or Epic Games proves which in-game player is you. Link both if you play on both.
            Discord is optional.
          </CardDescription>
        </CardHeader>
        <CardContent className="grid gap-2 text-sm">
          <div className="flex items-center gap-3 rounded-lg border p-3">
            <SteamIcon />
            <span className="font-medium">Steam</span>
            {steam ? (
              <span className="truncate font-mono text-xs text-muted-foreground">{steam.accountId}</span>
            ) : (
              <span className="text-muted-foreground">Not linked</span>
            )}
            <span className="ml-auto">
              {!steam && (
                <Button asChild size="sm" variant="outline">
                  {/* A plain link, not <Link>: the endpoint redirects off-site to Steam. */}
                  {/* eslint-disable-next-line @next/next/no-html-link-for-pages */}
                  <a href={STEAM_LINK_URL}>Link Steam</a>
                </Button>
              )}
            </span>
          </div>
          <div className="flex items-center gap-3 rounded-lg border p-3">
            <EpicIcon />
            <span className="font-medium">Epic Games</span>
            {epic ? (
              <span className="truncate font-mono text-xs text-muted-foreground">{epic.accountId}</span>
            ) : (
              <span className="text-muted-foreground">{epicEnabled ? "Not linked" : "Not configured on this server"}</span>
            )}
            <span className="ml-auto">
              {epic ? (
                logins.length > 1 && <UnlinkButton accountId={epic.id} label="Epic Games" />
              ) : (
                epicEnabled && <LinkEpicButton />
              )}
            </span>
          </div>
          <div className="flex items-center gap-3 rounded-lg border p-3">
            <DiscordIcon />
            <span className="font-medium">Discord</span>
            <span className="text-muted-foreground">
              {discord ? "Linked" : discordEnabled ? "Not linked" : "Not configured on this server"}
            </span>
            <span className="ml-auto">
              {discord ? (
                logins.length > 1 && <UnlinkButton accountId={discord.id} label="Discord" />
              ) : (
                discordEnabled && <LinkDiscordButton />
              )}
            </span>
          </div>
        </CardContent>
      </Card>

      <Card id="client" className="scroll-mt-20">
        <CardHeader>
          <CardTitle>Desktop client</CardTitle>
          <CardDescription>
            The client runs next to Rocket League, reads the game&apos;s Stats API and uploads each finished match to your
            account.
          </CardDescription>
        </CardHeader>
        <CardContent className="grid gap-5 text-sm">
          {devices.length > 0 ? (
            <div className="overflow-hidden rounded-lg border">
              <Table>
                <TableHeader>
                  <TableRow>
                    <TableHead>Client</TableHead>
                    <TableHead>Linked</TableHead>
                    <TableHead>Last seen</TableHead>
                    <TableHead className="text-right">Matches</TableHead>
                    <TableHead className="w-20" />
                  </TableRow>
                </TableHeader>
                <TableBody>
                  {devices.map((d) => (
                    <TableRow key={d.id}>
                      <TableCell className="font-medium">{d.name}</TableCell>
                      <TableCell className="text-muted-foreground">{relativeTime(d.createdAt)}</TableCell>
                      <TableCell className="text-muted-foreground">{d.lastSeenAt ? relativeTime(d.lastSeenAt) : "—"}</TableCell>
                      <TableCell className="text-right tabular-nums">{d._count.participations}</TableCell>
                      <TableCell className="text-right">
                        <RevokeDeviceButton id={d.id} name={d.name} />
                      </TableCell>
                    </TableRow>
                  ))}
                </TableBody>
              </Table>
            </div>
          ) : (
            <p className="text-muted-foreground">No client linked yet.</p>
          )}

          <ol className="grid list-decimal gap-3 pl-5">
            <li>Download RL Tracker for Windows and run it. It keeps running in the tray.</li>
            <li>
              Click <strong className="font-medium">Link account</strong> in the app and approve the code that opens in
              your browser. Didn&apos;t open? Enter the code on the{" "}
              <Link href="/link" className="underline underline-offset-4">
                link page
              </Link>
              .
            </li>
            <li>
              If the app says the Stats API is off, click <strong className="font-medium">Turn on Stats API</strong>{" "}
              and restart Rocket League.
            </li>
          </ol>
          <p className="text-muted-foreground">
            From then on every online match you finish is uploaded. Matches wait in the app while the site can&apos;t be
            reached.
          </p>
          <div className="flex flex-wrap gap-2">
            <Button asChild>
              <a href={DOWNLOAD_URL}>Download for Windows</a>
            </Button>
            <Button asChild variant="outline">
              <Link href="/link">Enter a code</Link>
            </Button>
          </div>
        </CardContent>
      </Card>

      <Card>
        <CardHeader>
          <CardTitle>In-game accounts</CardTitle>
          <CardDescription>
            Your Rocket League IDs. Steam and Epic IDs are verified by signing in with (or linking) that account; others are claimed by the desktop
            client from the player it identifies as you, and a verified sign-in takes them over. One ID belongs to one
            RL Tracker account.
          </CardDescription>
        </CardHeader>
        <CardContent>
          {accounts.length === 0 ? (
            <p className="text-sm text-muted-foreground">None yet. They appear after your first uploaded match.</p>
          ) : (
            <ul className="grid gap-2">
              {accounts.map((a) => (
                <li key={a.id} className="flex items-center gap-3 rounded-lg border p-3 text-sm">
                  <Badge variant="outline">{a.platform}</Badge>
                  {a.verified ? <Badge>Verified</Badge> : <Badge variant="secondary">Claimed by client</Badge>}
                  <span className="font-medium">{a.name}</span>
                  <span className="truncate font-mono text-xs text-muted-foreground">{a.primaryId}</span>
                  <span className="ml-auto whitespace-nowrap text-xs text-muted-foreground">{a._count.participations} matches</span>
                  <RemovePlayerAccountButton id={a.id} name={a.name} />
                </li>
              ))}
            </ul>
          )}
        </CardContent>
      </Card>

      <Card>
        <CardHeader>
          <CardTitle>Sessions</CardTitle>
          <CardDescription>
            Matches belong to the same session until you take a longer break than this, or press &quot;New session&quot; on
            the dashboard.
          </CardDescription>
        </CardHeader>
        <CardContent>
          <SessionGapForm minutes={settings.sessionGapMinutes} />
        </CardContent>
      </Card>

      <Card id="delete" className="scroll-mt-20 border-destructive/40">
        <CardHeader>
          <CardTitle>Delete account</CardTitle>
          <CardDescription>
            Removes your account and everything stored with it: your matches and stats, MMR, linked PCs and in-game
            accounts, settings and friends. Your desktop client stops uploading. This happens right away and can&apos;t
            be undone.
          </CardDescription>
        </CardHeader>
        <CardContent className="grid">
          <DeleteAccountForm />
        </CardContent>
      </Card>
    </>
  );
}
