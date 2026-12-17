import { cn } from "@/lib/utils";

function initials(name: string) {
  return name
    .split(/\s+/)
    .map((w) => w[0])
    .join("")
    .slice(0, 2)
    .toUpperCase();
}

/** Profile picture (or initials), with an optional "client online" dot. */
export function UserAvatar({
  name,
  image,
  online,
  className,
}: {
  name: string;
  image: string | null;
  /** Shows a green dot when true; nothing when undefined. */
  online?: boolean;
  className?: string;
}) {
  return (
    <span className={cn("relative inline-flex size-8 shrink-0", className)}>
      {image ? (
        // eslint-disable-next-line @next/next/no-img-element -- small avatar from Steam/Discord
        <img src={image} alt="" className="size-full rounded-full object-cover" />
      ) : (
        <span className="flex size-full items-center justify-center rounded-full bg-muted text-[0.6em] font-semibold">
          {initials(name)}
        </span>
      )}
      {online && (
        <span
          className="absolute -right-0.5 -bottom-0.5 size-[35%] min-h-2 min-w-2 rounded-full bg-win ring-2 ring-background"
          title="Desktop client online"
        />
      )}
    </span>
  );
}
