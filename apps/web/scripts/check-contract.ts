/**
 * Checks that match records written by the desktop client (`--log file.jsonl`)
 * pass the server's upload schema. Run after changing either side:
 *
 *   npm run check:contract -w apps/web -- path/to/matches.jsonl
 */
import { readFileSync } from "node:fs";
import { MatchSummaryV1 } from "../src/lib/ingest/schema";

const file = process.argv[2];
if (!file) {
  console.error("Usage: npm run check:contract -- <matches.jsonl>");
  process.exit(1);
}

const lines = readFileSync(file, "utf8").split(/\r?\n/).filter(Boolean);
let failed = 0;
lines.forEach((line, i) => {
  const result = MatchSummaryV1.safeParse(JSON.parse(line));
  if (!result.success) {
    failed++;
    console.error(`line ${i + 1}:`, result.error.issues.map((x) => `${x.path.join(".")}: ${x.message}`).join("; "));
  }
});
console.log(`${lines.length - failed}/${lines.length} records match the upload schema`);
process.exit(failed ? 1 : 0);
