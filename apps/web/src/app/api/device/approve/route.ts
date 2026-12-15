import { z } from "zod";
import { auth } from "@/lib/auth";
import { db } from "@/lib/db";
import { jsonError } from "@/lib/devices";
import { normalizeUserCode } from "@/lib/tokens";

const Body = z.object({ userCode: z.string().max(20), approve: z.boolean() });

/** The signed-in user approves or denies a device-link code (from /link). */
export async function POST(request: Request) {
  // Cookie-authenticated: only accept requests from this site.
  const origin = request.headers.get("origin");
  if (origin && origin !== new URL(request.url).origin && origin !== process.env.BETTER_AUTH_URL) {
    return jsonError(403, "forbidden");
  }
  const session = await auth.api.getSession({ headers: request.headers });
  if (!session) return jsonError(401, "unauthorized", "Sign in first");

  const parsed = Body.safeParse(await request.json().catch(() => null));
  const userCode = parsed.success ? normalizeUserCode(parsed.data.userCode) : null;
  if (!parsed.success || !userCode) return jsonError(400, "invalid_request", "Enter the 8-character code");

  const code = await db.deviceCode.findUnique({ where: { userCode } });
  if (!code || code.expiresAt <= new Date()) {
    return jsonError(404, "invalid_code", "That code doesn't exist or has expired. Start linking again in the client.");
  }
  if (code.status !== "PENDING") return jsonError(409, "already_used", "That code was already used");

  await db.deviceCode.update({
    where: { id: code.id },
    data: parsed.data.approve
      ? { status: "APPROVED", userId: session.user.id }
      : { status: "DENIED" },
  });
  return Response.json({ ok: true, deviceName: code.deviceName, approved: parsed.data.approve });
}
