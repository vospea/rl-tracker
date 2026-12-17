import { NextResponse, type NextRequest } from "next/server";
import { getSessionCookie } from "better-auth/cookies";

/**
 * `/` is the public landing page. Someone with a session cookie goes straight
 * to their dashboard instead (the dashboard checks the session properly and
 * sends anyone whose cookie is no longer valid to /login).
 */
export function proxy(request: NextRequest) {
  if (getSessionCookie(request)) {
    return NextResponse.redirect(new URL("/dashboard", request.url));
  }
  return NextResponse.next();
}

export const config = {
  matcher: "/",
};
