import "server-only";
import { db } from "@/lib/db";

/** A client that checked in this recently counts as online (it checks in every minute). */
const ONLINE_MS = 3 * 60_000;

export type FriendUser = {
  id: string;
  name: string;
  image: string | null;
  /** Their desktop client checked in within the last few minutes. */
  online: boolean;
};

const USER_SELECT = {
  id: true,
  name: true,
  image: true,
  devices: { where: { revokedAt: null }, select: { lastSeenAt: true } },
} as const;

type UserRow = { id: string; name: string; image: string | null; devices: { lastSeenAt: Date | null }[] };

function toFriendUser(u: UserRow, now = Date.now()): FriendUser {
  return {
    id: u.id,
    name: u.name,
    image: u.image,
    online: u.devices.some((d) => d.lastSeenAt && now - d.lastSeenAt.getTime() < ONLINE_MS),
  };
}

/** Your friends, and the requests waiting on you or on them. */
export async function getFriendships(userId: string) {
  const rows = await db.friendship.findMany({
    where: { OR: [{ requesterId: userId }, { addresseeId: userId }] },
    include: { requester: { select: USER_SELECT }, addressee: { select: USER_SELECT } },
    orderBy: { createdAt: "desc" },
  });
  const friends: (FriendUser & { since: Date })[] = [];
  const incoming: { id: string; user: FriendUser; createdAt: Date }[] = [];
  const outgoing: { id: string; user: FriendUser; createdAt: Date }[] = [];
  for (const r of rows) {
    const mine = r.requesterId === userId;
    const other = toFriendUser(mine ? r.addressee : r.requester);
    if (r.status === "ACCEPTED") friends.push({ ...other, since: r.acceptedAt ?? r.createdAt });
    else (mine ? outgoing : incoming).push({ id: r.id, user: other, createdAt: r.createdAt });
  }
  friends.sort((a, b) => Number(b.online) - Number(a.online) || a.name.localeCompare(b.name));
  return { friends, incoming, outgoing };
}

/** The ids of your accepted friends. */
export async function getFriendIds(userId: string) {
  const rows = await db.friendship.findMany({
    where: { status: "ACCEPTED", OR: [{ requesterId: userId }, { addresseeId: userId }] },
    select: { requesterId: true, addresseeId: true },
  });
  return rows.map((r) => (r.requesterId === userId ? r.addresseeId : r.requesterId));
}

/** How many matches both users uploaded, and how many of those they won as teammates. */
export async function gamesTogether(a: string, b: string) {
  const rows = await db.matchParticipant.findMany({
    where: { userId: a, match: { participants: { some: { userId: b } } } },
    select: { team: true, won: true, match: { select: { participants: { where: { userId: b }, select: { team: true } } } } },
  });
  let teammates = 0;
  let winsTogether = 0;
  for (const r of rows) {
    const theirs = r.match.participants[0]?.team;
    if (r.team !== null && theirs !== null && theirs !== undefined && r.team === theirs) {
      teammates++;
      if (r.won) winsTogether++;
    }
  }
  return { games: rows.length, teammates, winsTogether };
}

export async function countIncomingRequests(userId: string) {
  return db.friendship.count({ where: { addresseeId: userId, status: "PENDING" } });
}

/** The friendship between two users, in either direction. */
export function findFriendship(a: string, b: string) {
  return db.friendship.findFirst({
    where: {
      OR: [
        { requesterId: a, addresseeId: b },
        { requesterId: b, addresseeId: a },
      ],
    },
  });
}

/** Whether `viewerId` may see `userId`'s stats: themselves, or an accepted friend. */
export async function canView(viewerId: string, userId: string) {
  if (viewerId === userId) return true;
  const f = await findFriendship(viewerId, userId);
  return f?.status === "ACCEPTED";
}

export type FriendStatus = "none" | "friends" | "sent" | "received";

/** Users whose name contains `query`, with how they relate to you. */
export async function searchUsers(userId: string, query: string) {
  const q = query.trim();
  if (q.length < 2) return [];
  const users = await db.user.findMany({
    where: { id: { not: userId }, name: { contains: q, mode: "insensitive" } },
    select: {
      ...USER_SELECT,
      friendRequestsSent: { where: { addresseeId: userId }, select: { status: true } },
      friendRequestsReceived: { where: { requesterId: userId }, select: { status: true } },
    },
    orderBy: { name: "asc" },
    take: 10,
  });
  return users.map((u) => {
    const theirs = u.friendRequestsSent[0];
    const mine = u.friendRequestsReceived[0];
    const status: FriendStatus =
      theirs?.status === "ACCEPTED" || mine?.status === "ACCEPTED"
        ? "friends"
        : mine
          ? "sent"
          : theirs
            ? "received"
            : "none";
    return { ...toFriendUser(u), status };
  });
}

/** A user's name and picture, for their profile header. */
export async function getProfileUser(id: string) {
  const u = await db.user.findUnique({ where: { id }, select: USER_SELECT });
  return u ? toFriendUser(u) : null;
}
