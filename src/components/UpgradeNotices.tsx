import { useEffect, useState } from "react";
import { AnimatePresence, motion } from "framer-motion";
import { useNavigate } from "@tanstack/react-router";
import { revealItemInDir } from "@tauri-apps/plugin-opener";
import { FolderSearch, KeyRound, TriangleAlert, X } from "lucide-react";
import { setFlag, useFlags } from "../lib/flags";
import { dismissQuarantineNotice, onCoreEvent, quarantineNotice, recoveryStatus, type QuarantineNotice } from "../lib/ipc";

const PILL =
  "flex w-fit max-w-full items-center gap-1.5 rounded-[16px] border border-black/[0.06] bg-white/90 py-1.5 pl-3.5 pr-1.5 shadow-[0_1px_2px_rgba(0,0,0,0.06),0_14px_34px_-12px_rgba(0,0,0,0.32)] backdrop-blur-md";
const ENTER = { opacity: 0, y: 16, scale: 0.96 };
const SHOW = { opacity: 1, y: 0, scale: 1 };
const EXIT = { opacity: 0, y: 12, scale: 0.97 };
const SPRING = { type: "spring", stiffness: 460, damping: 30 } as const;

/**
 * Two one-time notes after the v0.3.0 upgrade, stacked at the bottom right of
 * the board. Neither blocks anything.
 * - What the upgrade set aside (quarantine): marked seen as soon as it shows,
 *   so it appears once; it stays until dismissed in this session.
 * - A nudge toward Settings → Recovery key, until a key is saved or the nudge
 *   is dismissed.
 */
export function UpgradeNotices() {
  const navigate = useNavigate();
  const flags = useFlags();
  const [quarantine, setQuarantine] = useState<QuarantineNotice | null>(null);
  const [recoverySaved, setRecoverySaved] = useState<boolean | null>(null);

  useEffect(() => {
    let alive = true;
    void quarantineNotice()
      .then((n) => {
        if (!alive || !n) return;
        setQuarantine(n);
        void dismissQuarantineNotice().catch(() => {});
      })
      .catch(() => {});
    return () => {
      alive = false;
    };
  }, []);

  useEffect(() => {
    const load = () =>
      void recoveryStatus()
        .then((s) => setRecoverySaved(s.saved))
        .catch(() => {});
    load();
    return onCoreEvent(["settings"], load);
  }, []);

  const nudge = flags.onboarded && !flags.recoveryNudged && recoverySaved === false;

  return (
    <div className="pointer-events-none absolute bottom-3 right-3 z-40 flex max-w-[calc(100%-1.5rem)] flex-col items-end gap-2">
      <AnimatePresence>
        {quarantine && (
          <motion.div key="quarantine" layout initial={ENTER} animate={SHOW} exit={EXIT} transition={SPRING} className={`pointer-events-auto ${PILL}`} role="status">
            <TriangleAlert size={14} strokeWidth={2.2} className="shrink-0 text-[#b07d18]" />
            <span className="min-w-0 pr-1 text-[12.5px] font-medium text-[var(--ink)]">
              {quarantine.count === 1 ? "1 item couldn't be read during the upgrade and was set aside" : `${quarantine.count} items couldn't be read during the upgrade and were set aside`}
            </span>
            <button
              type="button"
              onClick={() => void revealItemInDir(quarantine.folder).catch(() => {})}
              className="flex shrink-0 items-center gap-1 rounded-[9px] px-2.5 py-1.5 text-[12px] font-medium text-[var(--muted)] transition-colors hover:bg-black/[0.05] hover:text-[var(--ink)]"
            >
              <FolderSearch size={13} /> Show in Finder
            </button>
            <motion.button whileTap={{ scale: 0.9 }} type="button" onClick={() => setQuarantine(null)} aria-label="Dismiss" className="grid h-7 w-7 shrink-0 place-items-center rounded-full text-[var(--faint)] transition-colors hover:bg-black/[0.06] hover:text-[var(--ink)]">
              <X size={14} />
            </motion.button>
          </motion.div>
        )}
        {nudge && (
          <motion.div key="recovery" layout initial={ENTER} animate={SHOW} exit={EXIT} transition={SPRING} className={`pointer-events-auto ${PILL}`}>
            <KeyRound size={14} strokeWidth={2.2} className="shrink-0 text-[var(--muted)]" />
            <span className="min-w-0 pr-1 text-[12.5px] font-medium text-[var(--ink)]">Save a recovery key so you can always unlock your data</span>
            <motion.button
              whileTap={{ scale: 0.96 }}
              type="button"
              onClick={() => {
                setFlag("recoveryNudged");
                void navigate({ to: "/settings", hash: "recovery-key" });
              }}
              className="shrink-0 whitespace-nowrap rounded-[10px] bg-[var(--ink)] px-3 py-1.5 text-[12px] font-semibold text-white"
            >
              Set up
            </motion.button>
            <motion.button whileTap={{ scale: 0.9 }} type="button" onClick={() => setFlag("recoveryNudged")} aria-label="Dismiss" className="grid h-7 w-7 shrink-0 place-items-center rounded-full text-[var(--faint)] transition-colors hover:bg-black/[0.06] hover:text-[var(--ink)]">
              <X size={14} />
            </motion.button>
          </motion.div>
        )}
      </AnimatePresence>
    </div>
  );
}
