import assert from "node:assert/strict";
import test from "node:test";
import {
  lawyerConfirmDetail,
  lawyerConfirmTitle,
  stripToolPrefix,
} from "./confirmCopy.ts";

test("confirm copy never leads with raw bash:", () => {
  const d = lawyerConfirmDetail("bash", "bash: rm -rf /tmp/x");
  assert.equal(d.startsWith("bash:"), false);
  assert.match(d, /本机运行/);
  assert.match(d, /rm -rf/);
});

test("write path is lawyer-facing", () => {
  const d = lawyerConfirmDetail("write", "write: documents/generated/a.md");
  assert.equal(d.includes("write:"), false);
  assert.match(d, /写入文件/);
});

test("title uses Chinese label", () => {
  assert.equal(lawyerConfirmTitle("bash"), "运行本机命令");
  assert.equal(lawyerConfirmTitle("web_search"), "联网搜索");
});

test("stripToolPrefix", () => {
  assert.equal(stripToolPrefix("read", "read: /tmp/a"), "/tmp/a");
});
