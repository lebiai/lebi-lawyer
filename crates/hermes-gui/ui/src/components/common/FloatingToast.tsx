/**
 * @deprecated Prefer global API:
 *   import { toast } from "../../utils/toast"
 *   toast.success("…") / toast.error("…") / toast.info("…")
 * Host: <ToastHost /> in App (app-wide, not page-local).
 *
 * Re-export for any leftover imports.
 */
export { toast, type ToastVariant } from "../../utils/toast";
export { ToastHost as FloatingToast } from "./ToastHost";
