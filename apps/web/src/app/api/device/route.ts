import { db } from "@/lib/db";
import { authenticateDevice, jsonError } from "@/lib/devices";

/** For the desktop client's `rl-tracker unlink`: revokes its own token. */
export async function DELETE(request: Request) {
  const device = await authenticateDevice(request);
  if (!device) return jsonError(401, "invalid_token");
  await db.device.update({ where: { id: device.id }, data: { revokedAt: new Date() } });
  return new Response(null, { status: 204 });
}
