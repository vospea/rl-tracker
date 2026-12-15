import { Suspense } from "react";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { Skeleton } from "@/components/ui/skeleton";
import { LinkDeviceForm } from "@/components/link-device-form";
import { db } from "@/lib/db";
import { requireUser } from "@/lib/session";
import { normalizeUserCode } from "@/lib/tokens";

export default function LinkPage(props: PageProps<"/link">) {
  return (
    <div className="mx-auto grid w-full max-w-md gap-6 pt-10">
      <Suspense fallback={<Skeleton className="h-64 w-full" />}>
        <LinkContent {...props} />
      </Suspense>
    </div>
  );
}

async function LinkContent({ searchParams }: PageProps<"/link">) {
  const raw = (await searchParams).code;
  const code = normalizeUserCode(Array.isArray(raw) ? (raw[0] ?? "") : (raw ?? ""));
  const user = await requireUser(code ? `/link?code=${code}` : "/link");

  const pending = code
    ? await db.deviceCode.findFirst({
        where: { userCode: code, status: "PENDING", expiresAt: { gt: new Date() } },
        select: { deviceName: true },
      })
    : null;

  return (
    <Card>
      <CardHeader>
        <CardTitle className="text-xl">Link a desktop client</CardTitle>
        <CardDescription>
          Signed in as <strong className="text-foreground">{user.name}</strong>. Matches from this client will be uploaded
          to your account.
        </CardDescription>
      </CardHeader>
      <CardContent>
        <LinkDeviceForm initialCode={code ?? ""} deviceName={pending?.deviceName ?? null} />
      </CardContent>
    </Card>
  );
}
