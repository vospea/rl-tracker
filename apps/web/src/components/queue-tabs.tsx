"use client";

import { usePathname, useRouter, useSearchParams } from "next/navigation";
import { Tabs, TabsList, TabsTrigger } from "@/components/ui/tabs";

const OPTIONS = [
  { value: "ALL", label: "All" },
  { value: "RANKED", label: "Ranked" },
  { value: "CASUAL", label: "Casual" },
  { value: "TOURNAMENT", label: "Tournament" },
  { value: "PRIVATE", label: "Private" },
];

/** Filters the page by queue via ?queue=… */
export function QueueTabs() {
  const router = useRouter();
  const pathname = usePathname();
  const params = useSearchParams();
  const value = params.get("queue")?.toUpperCase() ?? "ALL";

  return (
    <Tabs
      value={OPTIONS.some((o) => o.value === value) ? value : "ALL"}
      onValueChange={(v) => {
        const next = new URLSearchParams(params);
        if (v === "ALL") next.delete("queue");
        else next.set("queue", v.toLowerCase());
        const qs = next.toString();
        router.replace(qs ? `${pathname}?${qs}` : pathname, { scroll: false });
      }}
    >
      <TabsList>
        {OPTIONS.map((o) => (
          <TabsTrigger key={o.value} value={o.value}>
            {o.label}
          </TabsTrigger>
        ))}
      </TabsList>
    </Tabs>
  );
}
