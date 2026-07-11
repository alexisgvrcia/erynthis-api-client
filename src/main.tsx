import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import SettingsWindow from "./components/settings/settings-window";
import "./styles/globals.css";

const Root = new URLSearchParams(window.location.search).get("window") === "settings"
  ? SettingsWindow
  : App;

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <Root />
  </React.StrictMode>,
);
