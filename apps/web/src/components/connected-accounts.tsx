"use client";

import { useTransition } from "react";
import { useRouter } from "next/navigation";
import { toast } from "sonner";
import { Button } from "@/components/ui/button";
import { authClient } from "@/lib/auth-client";

export function LinkDiscordButton() {
  const [pending, start] = useTransition();
  return (
    <Button
      size="sm"
      variant="outline"
      disabled={pending}
      onClick={() =>
        start(async () => {
          const { error } = await authClient.linkSocial({
            provider: "discord",
            callbackURL: "/settings",
            errorCallbackURL: "/settings",
          });
          if (error) toast.error(error.message ?? "Couldn't link Discord");
        })
      }
    >
      Link Discord
    </Button>
  );
}

export function LinkEpicButton() {
  const [pending, start] = useTransition();
  return (
    <Button
      size="sm"
      variant="outline"
      disabled={pending}
      onClick={() =>
        start(async () => {
          const { error } = await authClient.linkSocial({
            provider: "epic",
            callbackURL: "/settings",
            errorCallbackURL: "/settings",
          });
          if (error) toast.error(error.message ?? "Couldn't link Epic Games");
        })
      }
    >
      Link Epic Games
    </Button>
  );
}

/** accountId is the row id of the Account (better-auth's id), not the provider's user id. */
export function UnlinkButton({ accountId, label }: { accountId: string; label: string }) {
  const router = useRouter();
  const [pending, start] = useTransition();
  return (
    <Button
      size="sm"
      variant="ghost"
      disabled={pending}
      onClick={() =>
        start(async () => {
          const { error } = await authClient.unlinkAccount({ accountId });
          if (error) toast.error(error.message ?? `Couldn't unlink ${label}`);
          else {
            toast.success(`${label} unlinked`);
            router.refresh();
          }
        })
      }
    >
      Unlink
    </Button>
  );
}
