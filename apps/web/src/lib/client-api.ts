import "server-only";
import { authenticateDevice, jsonError } from "@/lib/devices";
import { findFriendship, gamesTogether, getFriendships, getProfileUser, searchUsers, type FriendUser } from "@/lib/friends";
import { isPlaylistKey, PLAYLIST_KEYS, PLAYLISTS, playlistLabel, QUEUE_KEYS, QUEUES, type PlaylistKey } from "@/lib/playlists";
import {
  getDevices,
  getPlayerAccounts,
  getRecentMatches,
  getStatMatches,
  parseQueueFilter,
  sortPlaylists,
  type MatchRow,
  type QueueFilter,
} from "@/lib/queries";
import { getSettings } from "@/lib/settings";
import {
  currentSession,
  groupByPlaylist,
  netSeries,
  splitSessions,
  summarize,
  type Session,
  type StatMatch,
} from "@/lib/stats";
import { db } from "@/lib/db";

/**
 * Views for the desktop dashboard (the "big client"). They mirror the website's
 * pages and are computed with the same functions, so both always agree. The
 * client signs in with its device token (the one the tray app linked), so
 * these only ever show that user's data and their accepted friends'.
 * Dates are sent as ISO strings.
 */

type Handler = (userId: string, deviceId: string, url: URL) => Promise<unknown>;

/** Runs a view for the device's user, as JSON (401 when the token is no good). */
export async function clientView(request: Request, handler: Handler) {
  const device = await authenticateDevice(request);
  if (!device) return jsonError(401, "invalid_token", "Link this client again");
  try {
    const body = await handler(device.userId, device.id, new URL(request.url));
    if (body === null) return jsonError(404, "not_found", "Not found");
    return Response.json(body);
  } catch (e) {
    return jsonError(400, "bad_request", e instanceof Error ? e.message : "Something went wrong");
  }
}

const label = (key: string) => ({
  playlist: key,
  label: playlistLabel(key),
  short: isPlaylistKey(key) ? PLAYLISTS[key].short : "",
});

/** Playlists and queues the client offers in its menus. */
export const META = {
  queues: QUEUE_KEYS.map((key) => ({ key, label: QUEUES[key] })),
  playlists: PLAYLIST_KEYS.map((key) => ({ key, label: PLAYLISTS[key].label, short: PLAYLISTS[key].short })),
};

const matchRow = (m: MatchRow) => ({ ...m, playlistLabel: playlistLabel(m.playlist) });

const series = (matches: StatMatch[]) =>
  netSeries(matches).map((p) => ({ game: p.game, net: p.net, won: p.won, playlist: p.playlist }));

function sessionView(session: Session | null, active: boolean, inQueue: (m: StatMatch) => boolean) {
  if (!session) return null;
  const matches = session.matches.filter(inQueue);
  return {
    active,
    start: session.start,
    end: session.end,
    summary: summarize(matches),
    byPlaylist: sortPlaylists([...groupByPlaylist(matches).keys()]).map((p) => ({
      ...label(p),
      summary: summarize(groupByPlaylist(matches).get(p)!),
    })),
    series: series(matches),
  };
}

const queueFrom = (url: URL): QueueFilter => parseQueueFilter(url.searchParams.get("queue") ?? undefined);
const inQueueOf = (queue: QueueFilter) => (m: { queue: string }) => queue === "ALL" || m.queue === queue;

// ---------------------------------------------------------------- views

export const dashboardView: Handler = async (userId, _deviceId, url) => {
  const queue = queueFrom(url);
  const inQueue = inQueueOf(queue);
  const [settings, allMatches, recent] = await Promise.all([
    getSettings(userId),
    getStatMatches(userId),
    getRecentMatches(userId, { take: 8, queue }),
  ]);
  const sessions = splitSessions(allMatches, settings.sessionGapMinutes, settings.sessionResetAt);
  const { session, active } = currentSession(sessions, settings.sessionGapMinutes, settings.sessionResetAt);
  const sessionMatches = (session?.matches ?? []).filter(inQueue);
  const sessionByPlaylist = groupByPlaylist(sessionMatches);

  const matches = allMatches.filter(inQueue);
  const byPlaylist = groupByPlaylist(matches);
  return {
    meta: META,
    queue,
    settings,
    matchCount: matches.length,
    session: sessionView(session, active, inQueue),
    playlists: sortPlaylists([...byPlaylist.keys()]).map((p) => {
      const sm = sessionByPlaylist.get(p);
      const ss = sm ? summarize(sm) : null;
      return {
        ...label(p),
        summary: summarize(byPlaylist.get(p)!),
        sessionNet: ss?.net ?? null,
        sessionMmr: ss?.mmrChange ?? null,
      };
    }),
    recent: recent.map(matchRow),
  };
};

export const matchesView: Handler = async (userId, _deviceId, url) => {
  const queue = queueFrom(url);
  const p = url.searchParams.get("playlist");
  const playlist = p && isPlaylistKey(p) ? p : undefined;
  const take = Math.min(Math.max(Number(url.searchParams.get("take")) || 200, 1), 500);
  const matches = await getRecentMatches(userId, { queue, playlist, take });
  return { meta: META, queue, matches: matches.map(matchRow) };
};

export const playlistView: Handler = async (userId, _deviceId, url) => {
  const key = url.searchParams.get("playlist") ?? "";
  if (!isPlaylistKey(key)) return null;
  const queue = queueFrom(url);
  const [settings, allMatches, recent] = await Promise.all([
    getSettings(userId),
    getStatMatches(userId, { queue }),
    getRecentMatches(userId, { playlist: key as PlaylistKey, queue, take: 50 }),
  ]);
  const matches = allMatches.filter((m) => m.playlist === key);
  // Sessions use every match (so breaks are judged across playlists).
  const sessions = splitSessions(allMatches, settings.sessionGapMinutes, settings.sessionResetAt)
    .map((s) => ({ ...s, matches: s.matches.filter((m) => m.playlist === key) }))
    .filter((s) => s.matches.length > 0)
    .reverse()
    .slice(0, 15);
  return {
    meta: META,
    queue,
    ...label(key),
    summary: summarize(matches),
    series: series(matches),
    sessions: sessions.map((s) => ({ start: s.start, end: s.end, summary: summarize(s.matches) })),
    matches: recent.map(matchRow),
  };
};

async function overview(user: FriendUser, isMe: boolean, queue: QueueFilter) {
  const matches = await getStatMatches(user.id, { queue });
  return { user, isMe, summary: summarize(matches), lastPlayed: matches.at(-1)?.endedAt ?? null };
}

export const friendsView: Handler = async (userId, _deviceId, url) => {
  const queue = queueFrom(url);
  const [{ friends, incoming, outgoing }, me] = await Promise.all([getFriendships(userId), getProfileUser(userId)]);
  if (!me) return null;
  const [mine, ...theirs] = await Promise.all([
    overview(me, true, queue),
    ...friends.map((f) => overview(f, false, queue)),
  ]);
  return { meta: META, queue, me: mine, friends: theirs, incoming, outgoing };
};

export const profileView: Handler = async (viewerId, _deviceId, url) => {
  const id = url.searchParams.get("id") ?? viewerId;
  const isMe = id === viewerId;
  const [person, friendship] = await Promise.all([getProfileUser(id), isMe ? null : findFriendship(viewerId, id)]);
  // Only you and your friends; anyone else doesn't exist.
  if (!person || (!isMe && friendship?.status !== "ACCEPTED")) return null;

  const queue = queueFrom(url);
  const inQueue = inQueueOf(queue);
  const [settings, allMatches, recent, together] = await Promise.all([
    getSettings(id),
    getStatMatches(id),
    getRecentMatches(id, { take: 25, queue, viewerId }),
    isMe ? null : gamesTogether(viewerId, id),
  ]);
  const matches = allMatches.filter(inQueue);
  const sessions = splitSessions(allMatches, settings.sessionGapMinutes, settings.sessionResetAt);
  const { session, active } = currentSession(sessions, settings.sessionGapMinutes, settings.sessionResetAt);
  const byPlaylist = groupByPlaylist(matches);
  return {
    meta: META,
    queue,
    person,
    isMe,
    friendsSince: friendship?.acceptedAt ?? null,
    lastPlayed: allMatches.at(-1)?.endedAt ?? null,
    summary: summarize(matches),
    together,
    session: sessionView(session, active, inQueue),
    playlists: sortPlaylists([...byPlaylist.keys()]).map((p) => ({ ...label(p), summary: summarize(byPlaylist.get(p)!) })),
    recent: recent.map(matchRow),
  };
};

export const settingsView: Handler = async (userId, deviceId) => {
  const [user, settings, devices, accounts, logins] = await Promise.all([
    db.user.findUnique({ where: { id: userId }, select: { name: true } }),
    getSettings(userId),
    getDevices(userId),
    getPlayerAccounts(userId),
    db.account.findMany({ where: { userId }, select: { providerId: true, accountId: true } }),
  ]);
  return {
    meta: META,
    name: user?.name ?? "",
    settings,
    devices: devices.map((d) => ({
      id: d.id,
      name: d.name,
      createdAt: d.createdAt,
      lastSeenAt: d.lastSeenAt,
      matches: d._count.participations,
      thisPc: d.id === deviceId,
    })),
    playerAccounts: accounts.map((a) => ({
      id: a.id,
      primaryId: a.primaryId,
      platform: a.platform,
      name: a.name,
      verified: a.verified,
      matches: a._count.participations,
    })),
    logins: logins.filter((l) => l.providerId !== "credential"),
  };
};

export const searchView: Handler = async (userId, _deviceId, url) => {
  return { people: await searchUsers(userId, (url.searchParams.get("q") ?? "").slice(0, 64)) };
};
