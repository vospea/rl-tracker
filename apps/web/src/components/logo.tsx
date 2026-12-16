import { cn } from "@/lib/utils";

/**
 * The RL Tracker mark: R and L in the text colour, with an orange T on its side
 * through them. Same shapes as public/brand/mark.svg; pass `accent` for another
 * T colour (the blue version uses #338ced).
 */
export function Logo({ className, accent = "#ff8a1f" }: { className?: string; accent?: string }) {
  return (
    <svg viewBox="-6 -4 124 108" aria-hidden="true" className={cn("h-6 w-auto", className)}>
      <g transform="skewX(-10) translate(18 0)" fill="currentColor">
        <path d="M22 0H60V42H22V30H40V16H22Z" />
        <path d="M40 64H60V100H40Z" />
        <path fillRule="evenodd" d="M62 0H82V42H62Z M62 64H82V82H106V100H62Z" />
        <path fill={accent} d="M0 0H20V44H106V62H20V100H0Z" />
      </g>
    </svg>
  );
}
