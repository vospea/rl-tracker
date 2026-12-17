"use client";

import { useEffect } from "react";

/**
 * Fades in every `[data-reveal]` element as it scrolls into view. Without
 * JavaScript, or with reduced motion, everything is simply visible: the hiding
 * CSS only applies once this has added `reveal-armed` to <html>.
 */
export function RevealOnScroll() {
  useEffect(() => {
    const root = document.documentElement;
    const items = Array.from(document.querySelectorAll<HTMLElement>("[data-reveal]"));
    // Whatever is already on screen stays visible, so arming doesn't make it flicker.
    for (const el of items) {
      if (el.getBoundingClientRect().top < window.innerHeight) el.dataset.shown = "";
    }
    root.classList.add("reveal-armed");

    const observer = new IntersectionObserver(
      (entries) => {
        for (const entry of entries) {
          if (!entry.isIntersecting) continue;
          (entry.target as HTMLElement).dataset.shown = "";
          observer.unobserve(entry.target);
        }
      },
      { rootMargin: "0px 0px -10% 0px", threshold: 0.1 },
    );
    for (const el of items) if (!("shown" in el.dataset)) observer.observe(el);

    return () => {
      observer.disconnect();
      root.classList.remove("reveal-armed");
    };
  }, []);
  return null;
}
