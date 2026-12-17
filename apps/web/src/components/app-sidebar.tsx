"use client";

import Link from "next/link";
import { usePathname } from "next/navigation";
import {
  ChevronsUpDownIcon,
  HistoryIcon,
  LayoutDashboardIcon,
  LogOutIcon,
  SettingsIcon,
  UserIcon,
  UserPlusIcon,
  UsersIcon,
} from "lucide-react";
import { signOut } from "@/app/actions";
import { Logo } from "@/components/logo";
import { UserAvatar } from "@/components/user-avatar";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import {
  Sidebar,
  SidebarContent,
  SidebarFooter,
  SidebarGroup,
  SidebarGroupAction,
  SidebarGroupContent,
  SidebarGroupLabel,
  SidebarHeader,
  SidebarMenu,
  SidebarMenuBadge,
  SidebarMenuButton,
  SidebarMenuItem,
  SidebarMenuSkeleton,
  SidebarRail,
  useSidebar,
} from "@/components/ui/sidebar";
import type { SidebarData } from "@/lib/sidebar";

const MAIN = [
  { href: "/dashboard", label: "Dashboard", icon: LayoutDashboardIcon },
  { href: "/matches", label: "Matches", icon: HistoryIcon },
  { href: "/friends", label: "Friends", icon: UsersIcon },
];

function useIsActive() {
  const pathname = usePathname();
  return (href: string) => pathname === href || pathname.startsWith(`${href}/`);
}

export function AppSidebar({ user, friends, requests, playlists }: SidebarData) {
  const isActive = useIsActive();
  const pathname = usePathname();

  return (
    <Sidebar collapsible="icon">
      <SidebarHeader>
        <Brand />
      </SidebarHeader>

      <SidebarContent>
        <SidebarGroup>
          <SidebarGroupContent>
            <SidebarMenu>
              {MAIN.map((item) => (
                <SidebarMenuItem key={item.href}>
                  {/* Friends stays highlighted on /friends, not on a friend's profile. */}
                  <SidebarMenuButton
                    asChild
                    isActive={item.href === "/friends" ? pathname === "/friends" : isActive(item.href)}
                    tooltip={item.label}
                  >
                    {/* With requests waiting, Friends opens on the Requests tab. */}
                    <Link href={item.href === "/friends" && requests > 0 ? "/friends?tab=requests" : item.href}>
                      <item.icon />
                      <span>{item.label}</span>
                    </Link>
                  </SidebarMenuButton>
                  {item.href === "/friends" && requests > 0 && (
                    <SidebarMenuBadge className="rounded-full bg-primary text-primary-foreground peer-hover/menu-button:text-primary-foreground peer-data-[active=true]/menu-button:text-primary-foreground">
                      {requests}
                    </SidebarMenuBadge>
                  )}
                </SidebarMenuItem>
              ))}
            </SidebarMenu>
          </SidebarGroupContent>
        </SidebarGroup>

        {playlists.length > 0 && (
          <SidebarGroup>
            <SidebarGroupLabel>Playlists</SidebarGroupLabel>
            <SidebarGroupContent>
              <SidebarMenu>
                {playlists.map((p) => (
                  <SidebarMenuItem key={p.key}>
                    <SidebarMenuButton asChild isActive={isActive(`/playlists/${p.slug}`)} tooltip={p.label}>
                      <Link href={`/playlists/${p.slug}`}>
                        <span className="flex size-4 shrink-0 items-center justify-center rounded-sm bg-sidebar-accent text-[9px] font-semibold tabular-nums">
                          {p.code}
                        </span>
                        <span>{p.label}</span>
                      </Link>
                    </SidebarMenuButton>
                  </SidebarMenuItem>
                ))}
              </SidebarMenu>
            </SidebarGroupContent>
          </SidebarGroup>
        )}

        <SidebarGroup>
          <SidebarGroupLabel>Friends</SidebarGroupLabel>
          <SidebarGroupAction asChild title="Add a friend">
            <Link href="/friends?tab=requests">
              <UserPlusIcon />
              <span className="sr-only">Add a friend</span>
            </Link>
          </SidebarGroupAction>
          <SidebarGroupContent>
            <SidebarMenu>
              {friends.length === 0 && (
                <p className="px-2 text-xs text-muted-foreground group-data-[collapsible=icon]:hidden">
                  No friends yet.{" "}
                  <Link href="/friends?tab=requests" className="underline underline-offset-4">
                    Add one
                  </Link>
                </p>
              )}
              {friends.map((f) => (
                <SidebarMenuItem key={f.id}>
                  <SidebarMenuButton asChild isActive={isActive(`/friends/${f.id}`)} tooltip={f.name}>
                    <Link href={`/friends/${f.id}`}>
                      <UserAvatar name={f.name} image={f.image} online={f.online} className="size-4" />
                      <span>{f.name}</span>
                    </Link>
                  </SidebarMenuButton>
                </SidebarMenuItem>
              ))}
            </SidebarMenu>
          </SidebarGroupContent>
        </SidebarGroup>
      </SidebarContent>

      <SidebarFooter>
        <NavUser user={user} />
      </SidebarFooter>
      <SidebarRail />
    </Sidebar>
  );
}

function Brand() {
  return (
    <SidebarMenu>
      <SidebarMenuItem>
        <SidebarMenuButton size="lg" asChild>
          <Link href="/dashboard">
            <span className="flex aspect-square size-8 items-center justify-center rounded-lg bg-black ring-1 ring-sidebar-border">
              <Logo className="h-5 text-white" />
            </span>
            <span className="truncate font-semibold">RL Tracker</span>
          </Link>
        </SidebarMenuButton>
      </SidebarMenuItem>
    </SidebarMenu>
  );
}

function NavUser({ user }: { user: SidebarData["user"] }) {
  const { isMobile } = useSidebar();
  return (
    <SidebarMenu>
      <SidebarMenuItem>
        <DropdownMenu>
          <DropdownMenuTrigger asChild>
            <SidebarMenuButton size="lg" className="data-[state=open]:bg-sidebar-accent">
              <UserAvatar name={user.name} image={user.image} />
              <span className="flex-1 truncate text-left font-medium">{user.name}</span>
              <ChevronsUpDownIcon className="ml-auto size-4" />
            </SidebarMenuButton>
          </DropdownMenuTrigger>
          <DropdownMenuContent side={isMobile ? "bottom" : "right"} align="end" sideOffset={4} className="min-w-56">
            <DropdownMenuLabel className="truncate">{user.name}</DropdownMenuLabel>
            <DropdownMenuSeparator />
            <DropdownMenuItem asChild>
              <Link href={`/friends/${user.id}`}>
                <UserIcon /> My profile
              </Link>
            </DropdownMenuItem>
            <DropdownMenuItem asChild>
              <Link href="/settings">
                <SettingsIcon /> Settings
              </Link>
            </DropdownMenuItem>
            <DropdownMenuSeparator />
            <form action={signOut}>
              <DropdownMenuItem asChild>
                <button type="submit" className="w-full">
                  <LogOutIcon /> Sign out
                </button>
              </DropdownMenuItem>
            </form>
          </DropdownMenuContent>
        </DropdownMenu>
      </SidebarMenuItem>
    </SidebarMenu>
  );
}

/** While the session loads (and for signed-out visitors on a guarded page). */
export function AppSidebarSkeleton() {
  return (
    <Sidebar collapsible="icon">
      <SidebarHeader>
        <Brand />
      </SidebarHeader>
      <SidebarContent>
        <SidebarGroup>
          <SidebarMenu>
            {["70%", "55%", "62%"].map((width) => (
              <SidebarMenuItem key={width}>
                <SidebarMenuSkeleton showIcon width={width} />
              </SidebarMenuItem>
            ))}
          </SidebarMenu>
        </SidebarGroup>
      </SidebarContent>
    </Sidebar>
  );
}
