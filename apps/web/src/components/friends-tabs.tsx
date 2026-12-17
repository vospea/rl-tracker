"use client";

import { usePathname, useRouter, useSearchParams } from "next/navigation";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";

/** Friends | Requests on /friends, kept in ?tab= so links can open either one. */
export function FriendsTabs({
  requests,
  friends,
  requestsTab,
}: {
  /** Requests waiting on you, shown as a count on the tab. */
  requests: number;
  friends: React.ReactNode;
  requestsTab: React.ReactNode;
}) {
  const router = useRouter();
  const pathname = usePathname();
  const params = useSearchParams();
  const tab = params.get("tab") === "requests" ? "requests" : "friends";

  return (
    <Tabs
      value={tab}
      onValueChange={(v) => {
        const next = new URLSearchParams(params);
        if (v === "requests") next.set("tab", "requests");
        else next.delete("tab");
        const qs = next.toString();
        router.replace(qs ? `${pathname}?${qs}` : pathname, { scroll: false });
      }}
      className="gap-6"
    >
      <TabsList>
        <TabsTrigger value="friends">Friends</TabsTrigger>
        <TabsTrigger value="requests" className="gap-1.5">
          Requests
          {requests > 0 && (
            <span className="rounded-full bg-primary px-1.5 text-[10px] leading-4 font-semibold text-primary-foreground tabular-nums">
              {requests}
            </span>
          )}
        </TabsTrigger>
      </TabsList>
      <TabsContent value="friends">{friends}</TabsContent>
      <TabsContent value="requests">{requestsTab}</TabsContent>
    </Tabs>
  );
}
