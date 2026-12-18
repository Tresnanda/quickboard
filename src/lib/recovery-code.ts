// Typing help for a recovery key: 28 Crockford Base32 symbols shown as seven
// groups of four. Core does the real check (including the two check symbols);
// this only keeps the field tidy while the user types or pastes.

export const RECOVERY_CODE_SYMBOLS = 28;
const GROUP = 4;

/** The code's symbols: letters and digits only, uppercased, at most 28. */
export function recoveryCodeSymbols(input: string): string {
  return input
    .toUpperCase()
    .replace(/[^0-9A-Z]/g, "")
    .slice(0, RECOVERY_CODE_SYMBOLS);
}

/** `abcd efgh-ij` → `ABCD-EFGH-IJ`. */
export function formatRecoveryCode(input: string): string {
  const s = recoveryCodeSymbols(input);
  const groups: string[] = [];
  for (let i = 0; i < s.length; i += GROUP) groups.push(s.slice(i, i + GROUP));
  return groups.join("-");
}
