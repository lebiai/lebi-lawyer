import { describe, it } from "node:test";
import assert from "node:assert/strict";
import { shouldSubmitOnEnter } from "./composerEnter";

describe("shouldSubmitOnEnter", () => {
  it("sends on plain Enter", () => {
    assert.equal(shouldSubmitOnEnter({ key: "Enter", shiftKey: false }, false), true);
  });

  it("does not send on Shift+Enter", () => {
    assert.equal(shouldSubmitOnEnter({ key: "Enter", shiftKey: true }, false), false);
  });

  it("does not send while composing (IME candidate confirm)", () => {
    assert.equal(shouldSubmitOnEnter({ key: "Enter", shiftKey: false }, true), false);
    assert.equal(
      shouldSubmitOnEnter(
        { key: "Enter", shiftKey: false, nativeEvent: { isComposing: true } },
        false
      ),
      false
    );
    assert.equal(
      shouldSubmitOnEnter(
        { key: "Enter", shiftKey: false, nativeEvent: { keyCode: 229 } },
        false
      ),
      false
    );
  });
});
