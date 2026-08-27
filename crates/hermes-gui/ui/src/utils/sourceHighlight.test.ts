import assert from "node:assert/strict";
import test from "node:test";
import {
  extractStatuteCiteHint,
  highlightSourceHtml,
  matchStatuteHint,
} from "./sourceHighlight.ts";
import { collectSourceKinds } from "./sourceTags.ts";

test("replaces statute marker with a badge, leaves the sentence unwrapped", () => {
  const html = "<p>【法规库】《民法典》第五百七十七条：当事人一方不履行合同义务。</p>";
  const out = highlightSourceHtml(html);
  assert.match(out, /data-src="statute"/);
  assert.match(out, /lebi-src-tag">法规库/);
  assert.match(out, /<\/span><\/span>《民法典》第五百七十七条：当事人一方不履行合同义务。/);
  assert.doesNotMatch(out, /【法规库】/);
  assert.doesNotMatch(out, /lebi-src-statute"[^>]*>《民法典》/);
});

test("replaces web and inference markers with badges", () => {
  const html =
    "<p>【网页·未核验】某媒体报道称新规已出台。⚠ 推断：可能影响牌照。</p>";
  const out = highlightSourceHtml(html);
  assert.match(out, /data-src="web"/);
  assert.match(out, /data-src="ai"/);
  assert.match(out, /网页·未核验/);
  assert.match(out, /推断/);
  assert.match(out, /某媒体报道称新规已出台/);
});

test("does not rewrite fenced code", () => {
  const html = "<pre><code>【法规库】should stay</code></pre>";
  const out = highlightSourceHtml(html);
  assert.equal(out, html);
});

test("is idempotent", () => {
  const html = "<p>【本案材料】判决书写明双方于2020年结婚。</p>";
  const once = highlightSourceHtml(html);
  const twice = highlightSourceHtml(once);
  assert.equal(once, twice);
});

test("marks 判决书第X页 locator", () => {
  const html = "<p>法院认定该协议有效（判决书第2页）。</p>";
  const out = highlightSourceHtml(html);
  assert.match(out, /lebi-src-loc/);
  assert.match(out, /判决书第2页/);
});

test("extracts cite hint from statute sentence", () => {
  const h = extractStatuteCiteHint("《中华人民共和国民法典》第五百七十七条：违约");
  assert.match(h, /中华人民共和国民法典/);
  assert.match(h, /第五百七十七条/);
});

test("plain history text does not get an AI source chip", () => {
  assert.deepEqual(collectSourceKinds({ text: "好的，我先读判决再写速览。" }), []);
});

test("statute marker still counts as a source chip", () => {
  assert.ok(
    collectSourceKinds({ text: "【法规库】《民法典》第五百七十七条。" }).includes(
      "statute"
    )
  );
});

test("matchStatuteHint prefers title+article", () => {
  const s = matchStatuteHint(
    "中华人民共和国民法典",
    "第五百七十七条",
    "中华人民共和国民法典 第五百七十七条"
  );
  assert.ok(s >= 4);
  const miss = matchStatuteHint("公司法", "第一条", "民法典 第五百七十七条");
  assert.ok(miss < s);
});
