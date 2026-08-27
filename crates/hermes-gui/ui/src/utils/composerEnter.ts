/** Enter should send only when it is not confirming an IME candidate. */
export function shouldSubmitOnEnter(
  e: {
    key: string;
    shiftKey: boolean;
    nativeEvent?: { isComposing?: boolean; keyCode?: number };
  },
  composing: boolean
): boolean {
  if (e.key !== "Enter" || e.shiftKey) return false;
  const ne = e.nativeEvent;
  if (composing || ne?.isComposing || ne?.keyCode === 229) return false;
  return true;
}
