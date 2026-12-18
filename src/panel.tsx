import "@fontsource/plus-jakarta-sans/400.css";
import "@fontsource/plus-jakarta-sans/500.css";
import "@fontsource/plus-jakarta-sans/600.css";
import "@fontsource/plus-jakarta-sans/700.css";
import "@fontsource/plus-jakarta-sans/800.css";
import "./index.css";
import React from "react";
import ReactDOM from "react-dom/client";
import { ItemsProvider } from "./lib/items-store";
import { SummonPanel } from "./components/SummonPanel";
import { installInputAssistOff } from "./lib/input-assist";
import { boot } from "./lib/boot";

installInputAssistOff();

// Render once core-owned state is loaded (main: after the one-time import).
void boot("summon").finally(() =>
  ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
    <React.StrictMode>
      <ItemsProvider>
        <SummonPanel />
      </ItemsProvider>
    </React.StrictMode>,
  ),
);
