import "server-only";
import { db } from "@/lib/db";
import { sha256 } from "@/lib/tokens";

/** Device-link codes expire after this long. */
export const DEVICE_CODE_TTL_MS = 10 * 60_000;
/** Minimum seconds between token polls (RFC 8628 "interval"). */
export const POLL_INTERVAL_S = 5;
export const DEVICE_TOKEN_PREFIX = "rlt";

/**
 * Authenticates a desktop client from `Authorization: Bearer rlt_…`.
 * Returns the device (with its user) or null. Updates lastSeenAt at most once a minute.
 */
export async function authenticateDevice(request: Request) {
  const header = request.headers.get("authorization") ?? "";
  const match = /^Bearer\s+(\S+)$/i.exec(header);
  if (!match || !match[1].startsWith(`${DEVICE_TOKEN_PREFIX}_`)) return null;

  const device = await db.device.findUnique({
    where: { tokenHash: sha256(match[1]) },
    include: { user: true },
  });
  if (!device || device.revokedAt) return null;

  const now = new Date();
  if (!device.lastSeenAt || now.getTime() - device.lastSeenAt.getTime() > 60_000) {
    await db.device.update({ where: { id: device.id }, data: { lastSeenAt: now } });
  }
  return device;
}

export function jsonError(status: number, error: string, description?: string) {
  return Response.json({ error, ...(description ? { error_description: description } : {}) }, { status });
}

// Simple in-memory rate limit per key (fine for one server process).
const buckets = new Map<string, { count: number; resetAt: number }>();
export function rateLimited(key: string, limit: number, windowMs: number) {
  const now = Date.now();
  const b = buckets.get(key);
  if (!b || b.resetAt <= now) {
    buckets.set(key, { count: 1, resetAt: now + windowMs });
    if (buckets.size > 10_000) {
      for (const [k, v] of buckets) if (v.resetAt <= now) buckets.delete(k);
    }
    return false;
  }
  b.count++;
  return b.count > limit;
}
