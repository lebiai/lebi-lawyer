/** Attach into an existing thread only after the lawyer picks the target. */
export function shouldConfirmAskTarget(messageCount: number): boolean {
  return messageCount > 0;
}
