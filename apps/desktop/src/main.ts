import "@fontsource-variable/archivo/wdth.css";
import { configureEngine } from "@ultra-motion-x/web";
import { mount } from "svelte";
import App from "./App.svelte";
import "./app.css";

configureEngine({ reducedMotion: "user", powerAware: true });
export default mount(App, { target: document.getElementById("app")! });
