import { db } from "@/lib/db";
import { authenticateDevice, jsonError } from "@/lib/devices";

/** For the desktop client: checks its token and returns who it uploads for. */
export async function GET(request: Request) {
  const device = await authenticateDevice(request);
  if (!device) return jsonError(401, "invalid_token", "Link this client again");

  const accounts = await db.playerAccount.findMany({
    where: { userId: device.userId },
    select: { primaryId: true, name: true, platform: true, verified: true },
    orderBy: { lastSeenAt: "desc" },
  });
  return Response.json({
    user: { name: device.user.name },
    device: { id: device.id, name: device.name },
    playerAccounts: accounts,
  });
}
