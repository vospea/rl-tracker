import { z } from "zod";
import { db } from "@/lib/db";
import { DEVICE_CODE_TTL_MS, jsonError, POLL_INTERVAL_S, rateLimited } from "@/lib/devices";
import { newSecret, newUserCode, sha256 } from "@/lib/tokens";

const Body = z.object({ deviceName: z.string().trim().min(1).max(64).optional() });

/**
 * Step 1 of linking a desktop client (RFC 8628 device authorization).
 * The client shows `user_code` and opens `verification_uri_complete`, then
 * polls POST /api/device/token with `device_code`.
 */
export async function POST(request: Request) {
  const ip = request.headers.get("x-forwarded-for")?.split(",")[0]?.trim() || "local";
  if (rateLimited(`device-code:${ip}`, 10, 60_000)) return jsonError(429, "slow_down", "Too many link attempts");

  const parsed = Body.safeParse(await request.json().catch(() => ({})));
  if (!parsed.success) return jsonError(400, "invalid_request", "deviceName must be 1-64 characters");

  const deviceCode = newSecret("rldc");
  // Retry on the (very unlikely) user-code collision.
  for (let attempt = 0; attempt < 5; attempt++) {
    const userCode = newUserCode();
    try {
      await db.deviceCode.create({
        data: {
          deviceCodeHash: sha256(deviceCode),
          userCode,
          deviceName: parsed.data.deviceName ?? "Desktop client",
          expiresAt: new Date(Date.now() + DEVICE_CODE_TTL_MS),
        },
      });
      const base = process.env.BETTER_AUTH_URL ?? new URL(request.url).origin;
      return Response.json({
        device_code: deviceCode,
        user_code: userCode,
        verification_uri: `${base}/link`,
        verification_uri_complete: `${base}/link?code=${userCode}`,
        expires_in: DEVICE_CODE_TTL_MS / 1000,
        interval: POLL_INTERVAL_S,
      });
    } catch (e) {
      if (attempt === 4) throw e;
    }
  }
  return jsonError(500, "server_error");
}
