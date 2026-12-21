import { clientView, dashboardView } from "@/lib/client-api";

/** For the desktop dashboard; see src/lib/client-api.ts. */
export function GET(request: Request) {
  return clientView(request, dashboardView);
}
