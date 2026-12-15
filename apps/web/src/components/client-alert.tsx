import Link from "next/link";
import { MonitorDownIcon } from "lucide-react";
import { Alert, AlertAction, AlertDescription, AlertTitle } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";

/** Shown until a desktop client is linked to this account. */
export function ClientAlert() {
  return (
    <Alert>
      <MonitorDownIcon />
      <AlertTitle>Link the desktop client</AlertTitle>
      <AlertDescription>
        Matches are recorded by the RL Tracker client running next to Rocket League on your PC. Link it once and every
        online match you finish is uploaded here.
      </AlertDescription>
      <AlertAction>
        <Button asChild size="sm" variant="outline">
          <Link href="/settings#client">How to link</Link>
        </Button>
      </AlertAction>
    </Alert>
  );
}
