// Pure helpers for refreshing the board on core's change events, kept out of
// the React provider so they can be unit-tested in isolation.

export type Debounced = {
  (): void;
  cancel: () => void;
};

/**
 * Trailing debounce: coalesces a burst of calls into a single invocation of
 * `fn`, fired `ms` after the last call. `cancel()` drops any pending call.
 */
export function makeTrailingDebounce(fn: () => void, ms: number): Debounced {
  let timer: ReturnType<typeof setTimeout> | null = null;
  const debounced = () => {
    if (timer !== null) clearTimeout(timer);
    timer = setTimeout(() => {
      timer = null;
      fn();
    }, ms);
  };
  debounced.cancel = () => {
    if (timer !== null) {
      clearTimeout(timer);
      timer = null;
    }
  };
  return debounced;
}
