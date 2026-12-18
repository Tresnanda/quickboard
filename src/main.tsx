import "@fontsource/plus-jakarta-sans/400.css";
import "@fontsource/plus-jakarta-sans/500.css";
import "@fontsource/plus-jakarta-sans/600.css";
import "@fontsource/plus-jakarta-sans/700.css";
import "@fontsource/plus-jakarta-sans/800.css";
import "slot-text/style.css";
import "./index.css";
import React from "react";
import ReactDOM from "react-dom/client";
import { RouterProvider } from "@tanstack/react-router";
import { router } from "./router";
import { ItemsProvider } from "./lib/items-store";
import { ToastProvider } from "./components/Toast";
import { ConfettiProvider } from "./components/Confetti";
import { MintFlightProvider } from "./components/MintFlight";
import { ShaderBakerProvider } from "./components/ShaderBaker";
import { ConfirmProvider } from "./components/ConfirmDialog";
import { installInputAssistOff } from "./lib/input-assist";
import { boot } from "./lib/boot";
import { startupState } from "./lib/ipc";
import { RecoveryScreen } from "./components/RecoveryScreen";

installInputAssistOff();

/** Recovery mode: the keychain lost the key, so there is no core to boot.
 * Outside Tauri (tests, a plain browser) the call fails: render the board. */
async function inRecovery(): Promise<boolean> {
  try {
    return (await startupState()).mode === "recovery";
  } catch {
    return false;
  }
}

void inRecovery().then((recovery) => {
  const root = ReactDOM.createRoot(document.getElementById("root") as HTMLElement);
  if (recovery) {
    root.render(
      <React.StrictMode>
        <RecoveryScreen />
      </React.StrictMode>,
    );
    return;
  }
  // Render once core-owned state is loaded (main: after the one-time import).
  void boot("main").finally(() =>
    root.render(
    <React.StrictMode>
      <ItemsProvider>
        <ToastProvider>
          <ConfettiProvider>
            <MintFlightProvider>
              <ShaderBakerProvider>
                <ConfirmProvider>
                  <RouterProvider router={router} />
                </ConfirmProvider>
              </ShaderBakerProvider>
            </MintFlightProvider>
          </ConfettiProvider>
        </ToastProvider>
      </ItemsProvider>
    </React.StrictMode>,
    ),
  );
});
