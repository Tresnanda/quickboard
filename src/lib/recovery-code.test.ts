import { describe, expect, it } from "vitest";
import { formatRecoveryCode, recoveryCodeSymbols, RECOVERY_CODE_SYMBOLS } from "./recovery-code";

describe("recovery code typing help", () => {
  it("groups symbols in fours with dashes, uppercased", () => {
    expect(formatRecoveryCode("abcd efgh-ij")).toBe("ABCD-EFGH-IJ");
    expect(formatRecoveryCode("ABCD-")).toBe("ABCD");
  });

  it("drops anything but letters and digits and stops at 28 symbols", () => {
    const pasted = " 7K2M-9QXA-PB4R-ZT8W-3HN6-VY1C-DE5F-EXTRA\n";
    expect(recoveryCodeSymbols(pasted)).toHaveLength(RECOVERY_CODE_SYMBOLS);
    expect(formatRecoveryCode(pasted)).toBe("7K2M-9QXA-PB4R-ZT8W-3HN6-VY1C-DE5F");
  });
});
