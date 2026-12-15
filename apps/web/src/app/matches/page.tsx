import { Suspense } from "react";
import { Skeleton } from "@/components/ui/skeleton";
import { MatchTable } from "@/components/match-table";
import { QueueTabs } from "@/components/queue-tabs";
import { getRecentMatches, parseQueueFilter } from "@/lib/queries";
import { requireUser } from "@/lib/session";

export default function MatchesPage(props: PageProps<"/matches">) {
  return (
    <div className="grid gap-6">
      <div className="flex flex-wrap items-center justify-between gap-4">
        <div>
          <h1 className="text-2xl font-semibold tracking-tight">Matches</h1>
          <p className="text-sm text-muted-foreground">
            Fix a wrongly detected playlist or queue from the menu at the end of each row.
          </p>
        </div>
        <Suspense>
          <QueueTabs />
        </Suspense>
      </div>
      <Suspense fallback={<Skeleton className="h-96 w-full" />}>
        <MatchList {...props} />
      </Suspense>
    </div>
  );
}

async function MatchList({ searchParams }: PageProps<"/matches">) {
  const user = await requireUser("/matches");
  const queue = parseQueueFilter((await searchParams).queue);
  const matches = await getRecentMatches(user.id, { queue, take: 500 });
  return <MatchTable matches={matches} editable />;
}
