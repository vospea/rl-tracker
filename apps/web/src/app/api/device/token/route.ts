import { z } from "zod";
import { db } from "@/lib/db";
import { DEVICE_TOKEN_PREFIX, jsonError, POLL_INTERVAL_S } from "@/lib/devices";
import { newSecret, sha256 } from "@/lib/tokens";

const Body = z.object({ device_code: z.string().min(10).max(200) });

/**
 * Step 2: the client polls with its device_code until the user approves.
 * Errors follow RFC 8628: authorization_pending, slow_down, access_denied,
 * expired_token, invalid_grant. On success the device token is returned once.
 */
export async function POST(request: Request) {
  const parsed = Body.safeParse(await request.json().catch(() => null));
  if (!parsed.success) return jsonError(400, "invalid_request");

  const code = await db.deviceCode.findUnique({ where: { deviceCodeHash: sha256(parsed.data.device_code) } });
  if (!code) return jsonError(400, "invalid_grant");

  const now = new Date();
  if (code.expiresAt <= now) return jsonError(400, "expired_token");
  if (code.status === "DENIED") return jsonError(400, "access_denied");
  if (code.status === "CONSUMED") return jsonError(400, "invalid_grant", "This code was already used");

  const tooFast =
    code.lastPolledAt && now.getTime() - code.lastPolledAt.getTime() < (POLL_INTERVAL_S - 1) * 1000;
  await db.deviceCode.update({ where: { id: code.id }, data: { lastPolledAt: now } });
  if (tooFast) return jsonError(400, "slow_down");
  if (code.status !== "APPROVED" || !code.userId) return jsonError(400, "authorization_pending");

  const token = newSecret(DEVICE_TOKEN_PREFIX);
  const device = await db.$transaction(async (tx) => {
    // Only one poll may turn an approval into a token.
    const claimed = await tx.deviceCode.updateMany({
      where: { id: code.id, status: "APPROVED" },
      data: { status: "CONSUMED" },
    });
    if (claimed.count !== 1) return null;
    return tx.device.create({
      data: { userId: code.userId!, name: code.deviceName, tokenHash: sha256(token), lastSeenAt: now },
      include: { user: { select: { name: true } } },
    });
  });
  if (!device) return jsonError(400, "invalid_grant", "This code was already used");

  return Response.json({
    access_token: token,
    token_type: "Bearer",
    device_id: device.id,
    user: { name: device.user.name },
  });
}
