import assert from "node:assert/strict";
import test from "node:test";
import {
  extractUploadNames,
  stripEmbeddedUploads,
  titleFromQuestion,
  visibleUserNote,
} from "./userMessage.ts";
import type { MessageData } from "../types";

test("strips full docx dump, keeps the question", () => {
  const raw =
    "请审查这份合同的违约条款。\n" +
    "\n--- 文件内容: 采购合同.docx (1200 字符) ---\n" +
    "文件路径: /tmp/a.docx\n" +
    "甲方……很长正文\n" +
    "--- 文件内容结束 ---\n";
  assert.equal(stripEmbeddedUploads(raw), "请审查这份合同的违约条款。");
  assert.deepEqual(extractUploadNames(raw), ["采购合同.docx"]);
});

test("strips .doc path note", () => {
  const raw =
    "分析案例\n" +
    "\n[用户上传了文件: 判决书.doc]\n" +
    "文件路径: /Users/a/.lebi-superlawyer/workspace/uploads/判决书.doc（原始文件已保存在工作区，可用 read 或 convert 工具读取和分析）\n";
  assert.equal(stripEmbeddedUploads(raw), "分析案例");
  assert.deepEqual(extractUploadNames(raw), ["判决书.doc"]);
});

test("visibleUserNote joins blocks and chips files", () => {
  const message: MessageData = {
    role: "user",
    content: [
      { type: "text", text: "分析案例" },
      {
        type: "text",
        text: "\n[用户上传了文件: 白某.doc]\n文件路径: /x/白某.doc（原始文件已保存在工作区）\n",
      },
    ],
  };
  const note = visibleUserNote(message);
  assert.equal(note.text, "分析案例");
  assert.deepEqual(note.fileNames, ["白某.doc"]);
});

test("titleFromQuestion truncates on Unicode scalars", () => {
  assert.equal(titleFromQuestion("短"), "短");
  const long = "甲".repeat(80);
  const t = titleFromQuestion(long, 8);
  assert.ok(t.endsWith("…"));
  assert.equal(Array.from(t).length, 8);
});
