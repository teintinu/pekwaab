import type { ReactNode } from "react";

export interface AutoDismissButtonProps {
  /** Accessible name; also used when no icon is given. */
  label: string;
  /** Whether the popover/overlay this button controls is open. */
  pressed: boolean;
  /** Auto-close progress, 0..1. The border draws it. */
  progress: number;
  onToggle: () => void;
  icon?: ReactNode;
}

/**
 * Button whose border is a progress bar for an auto-closing overlay.
 *
 * The duration and the timer live in the domain; this component only paints
 * `progress` around the whole button.
 */
export function AutoDismissButton({
  label,
  pressed,
  progress,
  onToggle,
  icon,
}: AutoDismissButtonProps) {
  const clamped = Math.min(Math.max(progress, 0), 1);
  const angle = Math.round(clamped * 360);
  return (
    <button
      type="button"
      aria-label={label}
      aria-pressed={pressed}
      data-progress={clamped.toFixed(2)}
      onClick={onToggle}
      style={{
        padding: 3,
        border: "none",
        borderRadius: 12,
        cursor: "pointer",
        background: `conic-gradient(#0ea5e9 ${angle}deg, #cbd5e1 ${angle}deg)`,
      }}
    >
      <span
        style={{
          display: "grid",
          placeItems: "center",
          minWidth: 34,
          minHeight: 28,
          borderRadius: 9,
          padding: "2px 6px",
          background: pressed ? "#0ea5e9" : "#e2e8f0",
          color: pressed ? "#04121f" : "#0f172a",
          fontSize: 12,
        }}
      >
        {icon ?? label}
      </span>
    </button>
  );
}
