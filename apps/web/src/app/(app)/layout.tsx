import { Suspense } from "react";
import { AppSidebar, AppSidebarSkeleton } from "@/components/app-sidebar";
import { LiveStatus } from "@/components/live-status";
import { Separator } from "@/components/ui/separator";
import { SidebarInset, SidebarProvider, SidebarTrigger } from "@/components/ui/sidebar";
import { getSidebarData } from "@/lib/sidebar";

/** Signed-in pages: the sidebar, a slim top bar and the page. */
export default function AppLayout({ children }: { children: React.ReactNode }) {
  return (
    <SidebarProvider>
      {/* The sidebar reads the session; the pages guard themselves. */}
      <Suspense fallback={<AppSidebarSkeleton />}>
        <SidebarLoader />
      </Suspense>
      <SidebarInset>
        <header className="sticky top-0 z-30 flex h-12 shrink-0 items-center gap-2 border-b bg-background/80 px-4 backdrop-blur">
          <SidebarTrigger className="-ml-1" />
          <Separator orientation="vertical" className="mr-2 data-[orientation=vertical]:h-4" />
          <div className="ml-auto">
            <LiveStatus />
          </div>
        </header>
        <div className="mx-auto w-full max-w-6xl flex-1 px-4 py-6 sm:px-6 lg:py-8">{children}</div>
      </SidebarInset>
    </SidebarProvider>
  );
}

async function SidebarLoader() {
  const data = await getSidebarData();
  return data ? <AppSidebar {...data} /> : <AppSidebarSkeleton />;
}
