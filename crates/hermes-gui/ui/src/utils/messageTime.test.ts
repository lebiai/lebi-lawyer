import { describe, it } from "node:test";
import assert from "node:assert/strict";
import { formatSentAt } from "./messageTime";

describe("formatSentAt", () => {
  const now = new Date("2026-08-27T15:30:00+08:00");

  it("returns empty for missing or invalid (no backfill)", () => {
    assert.equal(formatSentAt(undefined, now), "");
    assert.equal(formatSentAt("not-a-date", now), "");
  });

  it("shows clock-only for today", () => {
    assert.equal(formatSentAt("2026-08-27T09:05:00+08:00", now), "09:05");
  });

  it("shows date+clock for other days", () => {
    assert.equal(formatSentAt("2026-08-26T21:00:00+08:00", now), "8月26日 21:00");
  });
});
