import { readFileSync } from "node:fs";
import * as textkit from "./textkit.ts";

const fns = textkit as unknown as Record<string, (...args: unknown[]) => unknown>;
const calls = readFileSync("examples.jsonl", "utf8")
  .split("\n")
  .filter((l) => l.trim())
  .map((l) => JSON.parse(l) as { fn: string; args: unknown[] });
for (let i = 0; i < 400; i++) {
  for (const c of calls) {
    try {
      fns[c.fn](...c.args);
    } catch {}
  }
}
