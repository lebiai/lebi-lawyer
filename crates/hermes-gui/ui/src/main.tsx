import ReactDOM from "react-dom/client";
import App from "./App";
import { ErrorBoundary } from "./ErrorBoundary";
import "./index.css";

declare global {
  interface Window {
    __LEBI_UI_MOUNTED__?: boolean;
    __LEBI_HIDE_LOADING__?: () => void;
  }
}

function hideLoading() {
  const el = document.getElementById("loading-screen");
  if (el) {
    el.classList.add("hidden");
    setTimeout(() => {
      try {
        el.remove();
      } catch {
        /* ignore */
      }
    }, 400);
  }
}

// Expose for App to call only after first successful paint/mount.
window.__LEBI_HIDE_LOADING__ = hideLoading;

function showBootFailure(err: unknown) {
  const root = document.getElementById("root");
  const msg = err instanceof Error ? err.message : String(err);
  if (root) {
    root.innerHTML = `<div style="padding:2rem;font-family:system-ui,sans-serif;max-width:28rem;margin:10vh auto;color:#0f172a">
      <h1 style="color:#b91c1c;font-size:1.15rem;margin:0 0 0.5rem">界面启动失败</h1>
      <p style="color:#64748b;font-size:0.875rem;line-height:1.5">
        请完全退出后重试。开发者可在终端执行：
        <code style="display:block;margin-top:0.5rem;background:#f1f5f9;padding:0.5rem;border-radius:0.35rem;font-size:0.75rem">
cd crates/hermes-gui/ui && npm run build && cd ../../.. && cargo run -p hermes-gui
        </code>
      </p>
      <pre style="background:#fef2f2;color:#991b1b;padding:0.75rem;border-radius:0.5rem;font-size:0.75rem;overflow:auto;white-space:pre-wrap">${msg
        .replace(/&/g, "&amp;")
        .replace(/</g, "&lt;")}</pre>
    </div>`;
  }
  window.__LEBI_UI_MOUNTED__ = true;
  hideLoading();
}

const rootEl = document.getElementById("root");
if (!rootEl) {
  showBootFailure(new Error("页面根节点 #root 缺失"));
} else {
  try {
    // Note: no StrictMode — double-mount can race splash hide + IPC in Tauri webview.
    ReactDOM.createRoot(rootEl).render(
      <ErrorBoundary>
        <App />
      </ErrorBoundary>
    );
    // Do NOT hide loading here — React 18 paints asynchronously.
    // App.useEffect will call __LEBI_HIDE_LOADING__ after mount.
  } catch (e) {
    showBootFailure(e);
  }
}
