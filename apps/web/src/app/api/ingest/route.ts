import { authenticateDevice, jsonError, rateLimited } from "@/lib/devices";
import { recordMatch } from "@/lib/ingest/record";
import { MatchSummaryV1 } from "@/lib/ingest/schema";

const MAX_BODY_BYTES = 256 * 1024;

/**
 * Upload one finished match from a linked desktop client.
 *   Authorization: Bearer rlt_…
 *   Body: MatchSummary (schemaVersion 1), see src/lib/ingest/schema.ts
 * Idempotent per match: re-sending the same match returns "duplicate".
 */
export async function POST(request: Request) {
  const device = await authenticateDevice(request);
  if (!device) return jsonError(401, "invalid_token", "Link this client again");
  if (rateLimited(`ingest:${device.id}`, 60, 60_000)) return jsonError(429, "rate_limited", "Slow down");

  const length = Number(request.headers.get("content-length") ?? 0);
  if (length > MAX_BODY_BYTES) return jsonError(413, "too_large");
  const text = await request.text();
  if (text.length > MAX_BODY_BYTES) return jsonError(413, "too_large");

  let body: unknown;
  try {
    body = JSON.parse(text);
  } catch {
    return jsonError(400, "invalid_json");
  }

  const version = (body as { schemaVersion?: unknown })?.schemaVersion;
  if (version !== 1) {
    return jsonError(400, "unsupported_schema", `schemaVersion ${String(version)} isn't supported; update the client`);
  }
  const parsed = MatchSummaryV1.safeParse(body);
  if (!parsed.success) {
    return Response.json(
      { error: "invalid_match", issues: parsed.error.issues.slice(0, 10).map((i) => `${i.path.join(".")}: ${i.message}`) },
      { status: 400 },
    );
  }

  const result = await recordMatch(device, parsed.data);
  return Response.json(result, { status: result.status === "recorded" ? 201 : 200 });
}
