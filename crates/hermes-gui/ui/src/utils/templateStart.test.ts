import assert from "node:assert/strict";
import test from "node:test";
import {
  lawyerTemplateDraft,
  templateDraftLooksLawyerFacing,
} from "./templateStart.ts";

test("template draft names the mother and slots, not tools", () => {
  const draft = lawyerTemplateDraft({
    name: "会议纪要",
    fileExt: "docx",
    fillSlots: ["会议时间", "会议内容"],
  });
  assert.match(draft, /会议纪要/);
  assert.match(draft, /会议时间/);
  assert.match(draft, /我已知\/待补充/);
  assert.equal(templateDraftLooksLawyerFacing(draft), true);
});

test("draft without slots still has no tool names", () => {
  const draft = lawyerTemplateDraft({ name: "授权书", fileExt: "docx" });
  assert.equal(templateDraftLooksLawyerFacing(draft), true);
  assert.doesNotMatch(draft, /file_template/);
});
