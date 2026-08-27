import type { ButtonHTMLAttributes, ReactNode } from "react";
import { cx } from "./cx";

export type ButtonVariant = "primary" | "secondary" | "ghost" | "danger";
export type ButtonSize = "sm" | "md" | "icon";

const variants: Record<ButtonVariant, string> = {
  primary:
    "bg-lebi-primary text-white hover:bg-lebi-primary-hover disabled:opacity-50",
  secondary:
    "border border-lebi-line text-lebi-ink bg-lebi-surface hover:bg-lebi-paper disabled:opacity-50",
  ghost:
    "text-lebi-ink-muted hover:bg-lebi-primary-soft hover:text-lebi-ink disabled:opacity-40",
  danger: "bg-red-600 text-white hover:bg-red-700 disabled:opacity-50",
};

const sizes: Record<ButtonSize, string> = {
  sm: "text-xs px-2.5 py-1.5 rounded-md",
  md: "text-sm px-3 py-2 rounded-md",
  icon: "p-1.5 rounded-md",
};

export function Button({
  variant = "primary",
  size = "sm",
  className,
  children,
  type = "button",
  ...rest
}: ButtonHTMLAttributes<HTMLButtonElement> & {
  variant?: ButtonVariant;
  size?: ButtonSize;
  children?: ReactNode;
}) {
  return (
    <button
      type={type}
      className={cx(
        "inline-flex items-center justify-center gap-1.5 font-medium transition-colors duration-150 disabled:cursor-not-allowed",
        variants[variant],
        sizes[size],
        className
      )}
      {...rest}
    >
      {children}
    </button>
  );
}
