import { describe, expect, test } from "bun:test";
import { RuleId } from "./rule-id";

describe("RuleId", () => {
  test("accepts milestone and topic rule ids", () => {
    expect(RuleId.parse("M1-THEME-001").toString()).toBe("M1-THEME-001");
    expect(RuleId.parse("P2P-ICE-002").toString()).toBe("P2P-ICE-002");
    expect(RuleId.parse("SRV-TURN-001").toString()).toBe("SRV-TURN-001");
  });

  test("rejects lowercase segments", () => {
    expect(() => RuleId.parse("m1-THEME-001")).toThrow();
    expect(() => RuleId.parse("M1-theme-001")).toThrow();
  });

  test("rejects a wrong number of segments", () => {
    expect(() => RuleId.parse("M1-THEME")).toThrow();
    expect(() => RuleId.parse("M1-THEME-001-x")).toThrow();
  });

  test("rejects a bad numeric suffix", () => {
    expect(() => RuleId.parse("M1-THEME-1")).toThrow();
    expect(() => RuleId.parse("M1-THEME-01A")).toThrow();
  });
});
