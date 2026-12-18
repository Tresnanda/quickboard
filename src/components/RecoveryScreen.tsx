import { useEffect, useRef, useState } from "react";
import { AnimatePresence, motion, useReducedMotion } from "framer-motion";
import { Check, KeyRound, RefreshCw } from "lucide-react";
import { quitApp, recoveryScreenShown, restartApp, restoreRecoveryKey } from "../lib/ipc";
import { formatRecoveryCode, RECOVERY_CODE_SYMBOLS, recoveryCodeSymbols } from "../lib/recovery-code";

const OUT = [0.23, 1, 0.32, 1] as const;
const SETTLE = { type: "spring", stiffness: 460, damping: 30 } as const;

type Phase = "idle" | "working" | "done";

/**
 * Shown in place of the board when the keychain lost Quickboard's key but this
 * Mac has data (core's recovery error). The only way forward is the recovery
 * key; nothing else in the app runs. Same backdrop and type as the onboarding
 * welcome.
 */
export function RecoveryScreen() {
  const reduce = useReducedMotion();
  const [code, setCode] = useState("");
  const [phase, setPhase] = useState<Phase>("idle");
  const [error, setError] = useState<string | null>(null);
  const [shake, setShake] = useState(0);
  const input = useRef<HTMLInputElement>(null);

  useEffect(() => {
    void recoveryScreenShown().catch(() => {});
    input.current?.focus();
  }, []);

  const complete = recoveryCodeSymbols(code).length === RECOVERY_CODE_SYMBOLS;

  async function unlock() {
    if (!complete || phase !== "idle") return;
    setPhase("working");
    setError(null);
    try {
      await restoreRecoveryKey(code);
      setPhase("done");
      window.setTimeout(() => void restartApp().catch(() => setError("Unlocked. Quit and reopen Quickboard to finish.")), reduce ? 300 : 900);
    } catch (e) {
      setPhase("idle");
      setError(typeof e === "string" ? e : e instanceof Error ? e.message : "That didn't work. Try again.");
      setShake((n) => n + 1);
      window.setTimeout(() => input.current?.select(), 0);
    }
  }

  return (
    <div className="relative flex h-screen w-screen flex-col items-center justify-center overflow-hidden">
      <div data-tauri-drag-region className="absolute inset-x-0 top-0 z-20 h-10" />
      <div className="absolute inset-0" style={{ background: "linear-gradient(155deg,#fef8fb 0%,#faf8fe 50%,#f7fbff 100%)" }} />
      <div className="absolute inset-0" style={{ background: "radial-gradient(820px circle at 50% 40%, rgba(255,255,255,0.6), transparent 62%)" }} />

      <motion.button
        whileHover={{ scale: 1.04 }}
        whileTap={{ scale: 0.94 }}
        onClick={() => void quitApp()}
        className="absolute right-5 top-5 z-30 rounded-full px-3 py-1.5 text-[12px] font-medium text-[#7c7689] transition-colors hover:bg-black/[0.05]"
      >
        Quit
      </motion.button>

      <motion.div
        initial={reduce ? { opacity: 0 } : { opacity: 0, y: 14, filter: "blur(6px)" }}
        animate={reduce ? { opacity: 1 } : { opacity: 1, y: 0, filter: "blur(0.01px)" }}
        transition={{ duration: 0.45, ease: OUT }}
        className="relative z-10 flex w-full max-w-[460px] flex-col items-center px-8 text-center"
      >
        <div className="relative">
          <span
            className="absolute left-1/2 top-1/2 -z-10 h-40 w-40 -translate-x-1/2 -translate-y-1/2 rounded-full blur-3xl"
            style={{ background: "radial-gradient(circle, rgba(180,150,235,0.5), transparent 70%)" }}
          />
          <img src="/quickboard-logo.svg" alt="quickboard" className="h-20 w-20 rounded-[22px]" style={{ boxShadow: "0 22px 55px -18px rgba(0,0,0,0.5)" }} />
        </div>

        <h1 className="mt-6 text-[26px] font-extrabold tracking-[-0.04em] text-[#1f2024]">Unlock your data</h1>
        <p className="mt-2 max-w-[380px] text-[14px] leading-relaxed text-[#6b6577]">
          This Mac's keychain no longer has Quickboard's key, so your items can't be opened yet. They're safe and unchanged. Enter the recovery key you saved to unlock them.
        </p>

        <motion.div
          key={shake}
          animate={shake && !reduce ? { x: [0, -6, 6, -4, 4, 0] } : undefined}
          transition={{ duration: 0.4, ease: "easeInOut" }}
          className="mt-7 w-full"
        >
          <label htmlFor="recovery-code" className="sr-only">
            Recovery key
          </label>
          <input
            id="recovery-code"
            ref={input}
            value={code}
            onChange={(e) => {
              setCode(formatRecoveryCode(e.target.value));
              if (error) setError(null);
            }}
            onKeyDown={(e) => {
              if (e.key === "Enter") void unlock();
            }}
            disabled={phase !== "idle"}
            spellCheck={false}
            autoCapitalize="characters"
            autoComplete="off"
            autoCorrect="off"
            placeholder="XXXX-XXXX-XXXX-XXXX-XXXX-XXXX-XXXX"
            aria-invalid={!!error}
            aria-describedby={error ? "recovery-error" : undefined}
            className="qb-input h-[48px] w-full rounded-[13px] border border-black/[0.08] bg-white/90 px-4 text-center font-mono text-[15px] tracking-[0.06em] text-[#1f2024] shadow-[0_1px_2px_rgba(0,0,0,0.04)] outline-none placeholder:text-[#c4c0cc] focus:border-[#cfcec6] focus:shadow-[0_0_0_3px_rgba(11,11,12,.05)] disabled:opacity-60"
          />
        </motion.div>

        <div className="mt-2.5 min-h-[36px] text-[12.5px] leading-snug" aria-live="polite">
          <AnimatePresence mode="wait" initial={false}>
            {error ? (
              <motion.p key="err" id="recovery-error" initial={{ opacity: 0, y: -4 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0 }} transition={{ duration: 0.18 }} className="text-[#b4424f]">
                {error}
              </motion.p>
            ) : phase === "done" ? (
              <motion.p key="ok" initial={{ opacity: 0, y: -4 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0 }} transition={{ duration: 0.18 }} className="text-[#3f7a57]">
                Unlocked. Restarting Quickboard…
              </motion.p>
            ) : (
              <motion.p key="hint" initial={{ opacity: 0 }} animate={{ opacity: 1 }} exit={{ opacity: 0 }} transition={{ duration: 0.18 }} className="text-[#9a93a8]">
                28 letters and numbers. Dashes and capitals don't matter.
              </motion.p>
            )}
          </AnimatePresence>
        </div>

        <motion.button
          onClick={() => void unlock()}
          disabled={!complete || phase !== "idle"}
          whileHover={complete && phase === "idle" ? { y: -2 } : undefined}
          whileTap={complete && phase === "idle" ? { scale: 0.96 } : undefined}
          transition={SETTLE}
          className="mt-4 flex h-[46px] min-w-[150px] items-center justify-center gap-2 rounded-full bg-[#1f2024] px-6 text-[14px] font-bold text-white transition-opacity disabled:opacity-40"
          style={{ boxShadow: "0 8px 24px -8px rgba(0,0,0,0.55)" }}
        >
          {phase === "working" ? (
            <>
              <RefreshCw size={15} className={reduce ? "" : "animate-spin"} /> Checking…
            </>
          ) : phase === "done" ? (
            <>
              <Check size={16} strokeWidth={2.6} /> Unlocked
            </>
          ) : (
            <>
              <KeyRound size={16} strokeWidth={2.4} /> Unlock
            </>
          )}
        </motion.button>

        <p className="mt-8 max-w-[360px] text-[12px] leading-relaxed text-[#9a93a8]">
          No recovery key? Quit and restore Quickboard's keychain entry from a backup, then reopen the app. Your data stays as it is until then.
        </p>
      </motion.div>
    </div>
  );
}
