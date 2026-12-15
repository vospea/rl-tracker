import "server-only";
import { createHash, randomBytes, randomInt } from "node:crypto";

export function sha256(value: string) {
  return createHash("sha256").update(value).digest("hex");
}

/** Long random secret. Prefix makes leaked tokens easy to recognise. */
export function newSecret(prefix: string) {
  return `${prefix}_${randomBytes(32).toString("base64url")}`;
}

// No 0/O, 1/I/L: easy to read and type.
const USER_CODE_ALPHABET = "ABCDEFGHJKMNPQRSTUVWXYZ23456789";

/** Short code shown by the client and confirmed on the website, e.g. "KQ7F-2XMB". */
export function newUserCode() {
  let s = "";
  for (let i = 0; i < 8; i++) s += USER_CODE_ALPHABET[randomInt(USER_CODE_ALPHABET.length)];
  return `${s.slice(0, 4)}-${s.slice(4)}`;
}

/** Accepts "kq7f2xmb", "KQ7F-2XMB", " kq7f 2xmb ". */
export function normalizeUserCode(input: string) {
  const s = input.toUpperCase().replace(/[^A-Z0-9]/g, "");
  return s.length === 8 ? `${s.slice(0, 4)}-${s.slice(4)}` : null;
}
