/**
 * A value that closes itself after a duration and reports its progress.
 *
 * The UI never runs the timer: it receives `progress` (0..1) and draws it.
 */
export class AutoDismiss {
  private untilMs = 0;

  constructor(private readonly durationMs: number) {}

  open(nowMs: number): void {
    this.untilMs = nowMs + this.durationMs;
  }

  close(): void {
    this.untilMs = 0;
  }

  toggle(nowMs: number): void {
    if (this.isOpen(nowMs)) {
      this.close();
    } else {
      this.open(nowMs);
    }
  }

  isOpen(nowMs: number): boolean {
    return nowMs < this.untilMs;
  }

  /** 0 at open, 1 when the duration has elapsed. */
  progress(nowMs: number): number {
    if (!this.isOpen(nowMs)) {
      return 0;
    }
    return 1 - (this.untilMs - nowMs) / this.durationMs;
  }
}
