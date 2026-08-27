import { Component, type ReactNode } from "react";
import { Button, EmptyState } from "./components/ui";

interface Props {
  children: ReactNode;
}

interface State {
  error: Error | null;
}

/** Product default is Chinese; keep self-contained (no store) for crash paths. */
export class ErrorBoundary extends Component<Props, State> {
  state: State = { error: null };

  static getDerivedStateFromError(error: Error): State {
    return { error };
  }

  componentDidCatch(error: Error, info: React.ErrorInfo) {
    console.error("[ErrorBoundary]", error, info.componentStack);
  }

  render() {
    if (this.state.error) {
      return (
        <EmptyState
          tone="danger"
          title="界面出现错误"
          description="操作未完成。你可以尝试重新加载；若反复出现，请从设置检查 API Key 后重启应用。"
          action={
            <Button
              size="md"
              onClick={() => {
                this.setState({ error: null });
                window.location.reload();
              }}
            >
              重新加载
            </Button>
          }
        >
          <pre className="text-xs text-gray-500 dark:text-gray-400 whitespace-pre-wrap break-all bg-gray-100 dark:bg-gray-800 rounded-lg p-4 text-left max-h-60 overflow-auto">
            {this.state.error.message}
          </pre>
        </EmptyState>
      );
    }

    return this.props.children;
  }
}
