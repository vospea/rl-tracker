import { auth } from "@/lib/auth";
import { db } from "@/lib/db";

/**
 * Polled by the nav badge: your latest match and when a client last talked
 * to the server, so the page can refresh as soon as a match is uploaded.
 */
export async function GET(request: Request) {
  const session = await auth.api.getSession({ headers: request.headers });
  if (!session) return Response.json({ signedIn: false });

  const [latest, device] = await Promise.all([
    db.matchParticipant.findFirst({
      where: { userId: session.user.id },
      orderBy: { createdAt: "desc" },
      select: { id: true, updatedAt: true, playlist: true, won: true, abandoned: true },
    }),
    db.device.findFirst({
      where: { userId: session.user.id, revokedAt: null },
      orderBy: { lastSeenAt: { sort: "desc", nulls: "last" } },
      select: { name: true, lastSeenAt: true },
    }),
  ]);

  return Response.json(
    {
      signedIn: true,
      latest: latest && { ...latest, key: `${latest.id}:${latest.updatedAt.getTime()}` },
      device: device && { name: device.name, lastSeenAt: device.lastSeenAt?.toISOString() ?? null },
    },
    { headers: { "Cache-Control": "no-store" } },
  );
}
