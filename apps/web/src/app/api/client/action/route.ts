import { authenticateDevice, jsonError, rateLimited } from "@/lib/devices";
import * as m from "@/lib/mutations";

/**
 * Changes from the desktop dashboard: the same actions as the website's
 * buttons, done as the device's user. Body: { "type": "...", ...fields }.
 * Signing in with another platform and deleting the account stay on the
 * website (the dashboard opens it for those).
 */
export async function POST(request: Request) {
  const device = await authenticateDevice(request);
  if (!device) return jsonError(401, "invalid_token", "Link this client again");
  if (rateLimited(`client-action:${device.id}`, 60, 60_000)) {
    return jsonError(429, "slow_down", "Too many changes at once. Try again in a minute.");
  }
  const body = (await request.json().catch(() => null)) as Record<string, unknown> | null;
  if (!body || typeof body.type !== "string") return jsonError(400, "bad_request", "Missing type");
  const uid = device.userId;
  const str = (k: string) => {
    const v = body[k];
    if (typeof v !== "string" || !v) throw new Error(`Missing ${k}`);
    return v;
  };

  try {
    let result: unknown = null;
    switch (body.type) {
      case "setQueue":
        await m.setQueue(uid, str("queue"));
        break;
      case "setPlaylistOverride":
        await m.setPlaylistOverride(uid, str("playlist"));
        break;
      case "startNewSession":
        await m.startNewSession(uid);
        break;
      case "setTrackingPaused":
        await m.setTrackingPaused(uid, body.paused === true);
        break;
      case "setSessionGap":
        await m.setSessionGap(uid, Number(body.minutes));
        break;
      case "updateMatch":
        await m.updateMatch(uid, str("id"), {
          playlist: typeof body.playlist === "string" ? body.playlist : undefined,
          queue: typeof body.queue === "string" ? body.queue : undefined,
        });
        break;
      case "deleteMatch":
        await m.deleteMatch(uid, str("id"));
        break;
      case "removePlayerAccount":
        await m.removePlayerAccount(uid, str("id"));
        break;
      case "revokeDevice":
        await m.revokeDevice(uid, str("id"));
        break;
      case "sendFriendRequest":
        result = await m.sendFriendRequest(uid, str("id"));
        break;
      case "acceptFriendRequest":
        await m.acceptFriendRequest(uid, str("id"));
        break;
      case "dismissFriendRequest":
        await m.dismissFriendRequest(uid, str("id"));
        break;
      case "removeFriend":
        await m.removeFriend(uid, str("id"));
        break;
      default:
        return jsonError(400, "bad_request", "Unknown action");
    }
    return Response.json({ ok: true, result });
  } catch (e) {
    return jsonError(400, "failed", e instanceof Error ? e.message : "Something went wrong");
  }
}
