import { prefersReducedMotion } from "svelte/motion";
/** Duration in milliseconds, or none when the system asks for reduced motion. */
export const ms = (n: number) => (prefersReducedMotion.current ? 0 : n);
