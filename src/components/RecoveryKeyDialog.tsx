import { useState } from "react";
import * as Dialog from "@radix-ui/react-dialog";
import { AnimatePresence, motion } from "framer-motion";
import { Check, KeyRound } from "lucide-react";
import { cn } from "../lib/utils";

/**
 * Shows a freshly made recovery key once. The user confirms they saved it;
 * "Not now" closes without confirming (Settings then says it isn't confirmed,
 * and the only way to see a key again is to make a new one).
 */
export function RecoveryKeyDialog({ code, onConfirm, onClose }: { code: string | null; onConfirm: () => Promise<void>; onClose: () => void }) {
  // The tick belongs to one code: a new code starts unticked.
  const [checkedFor, setCheckedFor] = useState<string | null>(null);
  const checked = !!code && checkedFor === code;
  const [busy, setBusy] = useState(false);

  async function done() {
    if (!checked || busy) return;
    setBusy(true);
    try {
      await onConfirm();
    } finally {
      setBusy(false);
    }
  }

  const groups = code ? code.split("-") : [];

  return (
    <Dialog.Root open={!!code} onOpenChange={(o) => !o && onClose()}>
      <AnimatePresence>
        {code && (
          <Dialog.Portal forceMount>
            <Dialog.Overlay asChild forceMount>
              <motion.div className="fixed inset-0 z-[70] bg-black/40 backdrop-blur-[3px]" initial={{ opacity: 0 }} animate={{ opacity: 1 }} exit={{ opacity: 0 }} transition={{ duration: 0.18 }} />
            </Dialog.Overlay>
            <div className="pointer-events-none fixed inset-0 z-[70] grid place-items-center p-6">
              <Dialog.Content asChild forceMount onOpenAutoFocus={(e) => e.preventDefault()}>
                <motion.div
                  className="pointer-events-auto w-[420px] max-w-[calc(100vw-3rem)] rounded-[20px] bg-white p-5 shadow-modal"
                  initial={{ opacity: 0, scale: 0.94, y: 10 }}
                  animate={{ opacity: 1, scale: 1, y: 0 }}
                  exit={{ opacity: 0, scale: 0.97, y: 6 }}
                  transition={{ type: "spring", duration: 0.4, bounce: 0.14 }}
                >
                  <div className="flex items-center gap-2.5">
                    <span className="grid h-8 w-8 shrink-0 place-items-center rounded-[10px] bg-[#efeaf6] text-[#6b5ca8]">
                      <KeyRound size={16} />
                    </span>
                    <Dialog.Title className="text-[15px] font-extrabold tracking-[-0.02em] text-[var(--ink)]">Your recovery key</Dialog.Title>
                  </div>
                  <Dialog.Description className="mt-2 text-[12.5px] leading-relaxed text-[var(--muted)]">
                    If this Mac's keychain ever loses Quickboard's key, this unlocks your data. Write it down or keep it in your password manager. You'll only see it now.
                  </Dialog.Description>

                  <div className="mt-4 grid grid-cols-4 gap-1.5 rounded-[14px] border border-[var(--hair)] bg-[#fafafc] p-3" aria-label={`Recovery key ${code}`}>
                    {groups.map((g, i) => (
                      <motion.span
                        key={i}
                        initial={{ opacity: 0, y: 4 }}
                        animate={{ opacity: 1, y: 0 }}
                        transition={{ duration: 0.22, ease: [0.23, 1, 0.32, 1], delay: 0.08 + i * 0.03 }}
                        className="select-text rounded-[8px] bg-white py-1.5 text-center font-mono text-[14px] font-semibold tracking-[0.08em] text-[var(--ink)] shadow-[0_1px_2px_rgba(0,0,0,0.05)]"
                      >
                        {g}
                      </motion.span>
                    ))}
                  </div>

                  <label className="mt-4 flex cursor-pointer items-start gap-2.5 text-[12.5px] text-[var(--text)]">
                    <input type="checkbox" checked={checked} onChange={(e) => setCheckedFor(e.target.checked ? code : null)} className="mt-[1px] h-4 w-4 shrink-0 accent-[var(--ink)]" />
                    I've saved my recovery key somewhere safe, away from this Mac.
                  </label>

                  <div className="mt-5 flex justify-end gap-2">
                    <button type="button" onClick={onClose} className="qb-press h-[38px] rounded-[11px] border border-[var(--border)] bg-white px-4 text-[12.5px] font-semibold text-[var(--text)]">
                      Not now
                    </button>
                    <button
                      type="button"
                      onClick={() => void done()}
                      disabled={!checked || busy}
                      className={cn("qb-press flex h-[38px] items-center gap-1.5 rounded-[11px] bg-[var(--ink)] px-4 text-[12.5px] font-semibold text-white shadow-ink transition-opacity", (!checked || busy) && "opacity-40")}
                    >
                      <Check size={14} strokeWidth={2.6} /> Done
                    </button>
                  </div>
                </motion.div>
              </Dialog.Content>
            </div>
          </Dialog.Portal>
        )}
      </AnimatePresence>
    </Dialog.Root>
  );
}
