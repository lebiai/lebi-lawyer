import assert from "node:assert/strict";
import test from "node:test";
import { shouldConfirmAskTarget } from "./askTarget.ts";

test("empty draft does not confirm", () => {
  assert.equal(shouldConfirmAskTarget(0), false);
});

test("an existing thread must confirm target", () => {
  assert.equal(shouldConfirmAskTarget(1), true);
  assert.equal(shouldConfirmAskTarget(4), true);
});
