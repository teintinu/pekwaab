/** Identifier of a behaviour rule, for example `M1-THEME-001` or `P2P-ICE-002`. */
export class RuleId {
  private constructor(private readonly raw: string) {}

  /** Parse a rule id, rejecting anything that is not `<AREA>-<TOPIC>-<NNN>`. */
  static parse(value: string): RuleId {
    const segments = value.split("-");
    if (segments.length !== 3) {
      throw new RuleIdError("malformed rule id: expected <AREA>-<TOPIC>-<NNN>");
    }
    const [area, topic, number] = segments as [string, string, string];
    if (!isSegment(area, 6) || !isSegment(topic, 12)) {
      throw new RuleIdError("invalid rule id segment: expected uppercase letters and digits");
    }
    if (!/^\d{3}$/.test(number)) {
      throw new RuleIdError("invalid rule id number: expected three digits");
    }
    return new RuleId(value);
  }

  toString(): string {
    return this.raw;
  }
}

/** Raised when a rule id cannot be parsed. */
export class RuleIdError extends Error {
  constructor(message: string) {
    super(message);
    this.name = "RuleIdError";
  }
}

function isSegment(segment: string, maxLength: number): boolean {
  return /^[A-Z][A-Z0-9]*$/.test(segment) && segment.length <= maxLength;
}
