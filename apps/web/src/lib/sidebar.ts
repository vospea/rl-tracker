import "server-only";
import { db } from "@/lib/db";
import { countIncomingRequests, getFriendships } from "@/lib/friends";
import { isPlaylistKey, playlistCode, PLAYLISTS } from "@/lib/playlists";
import { sortPlaylists } from "@/lib/queries";
import { getCurrentUser } from "@/lib/session";


export type SidebarData = NonNullable<Awaited<ReturnType<typeof getSidebarData>>>;

/** What the sidebar lists for the signed-in user, or null when signed out. */
export async function getSidebarData() {
  const user = await getCurrentUser();
  if (!user) return null;
  const [{ friends }, requests, played] = await Promise.all([
    getFriendships(user.id),
    countIncomingRequests(user.id),
    db.matchParticipant.groupBy({ by: ["playlist"], where: { userId: user.id }, _count: true }),
  ]);
  const playlists = sortPlaylists(played.map((p) => p.playlist))
    .filter(isPlaylistKey)
    .map((key) => ({ key, label: PLAYLISTS[key].label, code: playlistCode(key), slug: PLAYLISTS[key].slug }));
  return {
    user: { id: user.id, name: user.name, image: user.image ?? null },
    friends: friends.map((f) => ({ id: f.id, name: f.name, image: f.image, online: f.online })),
    requests,
    playlists,
  };
}
