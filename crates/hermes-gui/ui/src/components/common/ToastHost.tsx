import { useEffect, useState } from "react";
import {
  subscribeToasts,
  dismissToast,
  type ToastItem,
  type ToastVariant,
} from "../../utils/toast";

function colors(variant: ToastVariant): string {
  if (variant === "error") return "bg-red-600 text-white border-red-700";
  if (variant === "success") return "bg-emerald-600 text-white border-emerald-700";
  return "bg-gray-800 text-white border-gray-900";
}

/**
 * Global toast host — mount once in App.
 * Call toast.success / toast.error / toast.info from anywhere.
 */
export function ToastHost() {
  const [items, setItems] = useState<ToastItem[]>([]);

  useEffect(() => subscribeToasts(setItems), []);

  if (items.length === 0) return null;

  return (
    <div
      className="fixed bottom-8 left-1/2 -translate-x-1/2 z-[9000] flex flex-col-reverse gap-2 w-[min(28rem,calc(100vw-2rem))] px-0 pointer-events-none"
      role="region"
      aria-label="notifications"
    >
      {items.map((item) => (
        <div
          key={item.id}
          className={`pointer-events-auto shadow-lg rounded-xl border px-4 py-2.5 text-sm leading-relaxed flex items-start gap-3 ${colors(item.variant)} animate-[toast-in_0.2s_ease-out]`}
          role="status"
          aria-live={item.variant === "error" ? "assertive" : "polite"}
        >
          <span className="flex-1 break-words whitespace-pre-wrap">{item.message}</span>
          <button
            type="button"
            onClick={() => dismissToast(item.id)}
            className="shrink-0 opacity-80 hover:opacity-100 text-lg leading-none px-0.5"
            aria-label="dismiss"
          >
            ×
          </button>
        </div>
      ))}
      <style>{`
        @keyframes toast-in {
          from { opacity: 0; transform: translateY(8px); }
          to { opacity: 1; transform: translateY(0); }
        }
      `}</style>
    </div>
  );
}
