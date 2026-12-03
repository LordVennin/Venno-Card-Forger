import "@fontsource-variable/inter";
import "./app.css";
import { mount } from "svelte";
import App from "./App.svelte";
import { runParityIfRequested } from "./lib/parity";
import { theme } from "./state/theme.svelte";

void runParityIfRequested();
theme.apply();

export default mount(App, { target: document.getElementById("app")! });
