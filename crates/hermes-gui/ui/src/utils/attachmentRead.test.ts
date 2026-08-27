import assert from "node:assert/strict";
import test from "node:test";
import { isLegacyDocName, UNREAD_MARKER } from "./attachmentRead.ts";

test("legacy .doc is flagged, .docx is not", () => {
  assert.equal(isLegacyDocName("判决书.doc"), true);
  assert.equal(isLegacyDocName("判决书.DOC"), true);
  assert.equal(isLegacyDocName("判决书.docx"), false);
  assert.equal(isLegacyDocName("合同.pdf"), false);
});

test("unread marker is stable", () => {
  assert.equal(UNREAD_MARKER, "未能识别正文");
});
