import { describe, it } from "node:test";
import assert from "node:assert/strict";
import { isLocalToday, partitionByToday, recordActivityAt } from "./workRecordGroups";

describe("workRecordGroups", () => {
  const now = new Date("2026-08-27T15:00:00+08:00");

  it("treats local calendar day as today", () => {
    assert.equal(isLocalToday("2026-08-27T01:00:00+08:00", now), true);
    assert.equal(isLocalToday("2026-08-26T23:50:00+08:00", now), false);
  });

  it("prefers updatedAt over createdAt", () => {
    assert.equal(
      recordActivityAt({
        createdAt: "2026-08-01T00:00:00Z",
        updatedAt: "2026-08-27T04:00:00Z",
      }),
      "2026-08-27T04:00:00Z"
    );
  });

  it("moves a historically created record into today when updated today", () => {
    const { today, history } = partitionByToday(
      [
        {
          id: "old",
          createdAt: "2026-08-20T00:00:00+08:00",
          updatedAt: "2026-08-27T10:00:00+08:00",
        },
        {
          id: "older",
          createdAt: "2026-08-19T00:00:00+08:00",
          updatedAt: "2026-08-19T12:00:00+08:00",
        },
      ],
      now
    );
    assert.deepEqual(
      today.map((x) => x.id),
      ["old"]
    );
    assert.deepEqual(
      history.map((x) => x.id),
      ["older"]
    );
  });
});
