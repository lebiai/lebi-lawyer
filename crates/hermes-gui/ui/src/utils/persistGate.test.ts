import assert from "node:assert/strict";
import test from "node:test";
import {
  canPersistWorkProduct,
  looksLikeCaseAnalysisReport,
  looksLikeOtherWorkProduct,
} from "./persistGate.ts";

test("short chat cannot persist", () => {
  assert.equal(canPersistWorkProduct("好的，我知道了。"), false);
});

test("contract review can persist without 争议焦点", () => {
  const md =
    "合同审查意见书。风险条款：付款期限不明。可替换条款建议写清交货日。审查结论：修订后再签。".repeat(
      12
    );
  assert.equal(looksLikeCaseAnalysisReport(md), false);
  assert.equal(looksLikeOtherWorkProduct(md), true);
  assert.equal(canPersistWorkProduct(md), true);
});

test("judgment analysis still detected", () => {
  const md =
    "争议焦点：是否违约。证据链：转账记录。法律路径：适用民法典。".repeat(15);
  assert.equal(looksLikeCaseAnalysisReport(md), true);
});
