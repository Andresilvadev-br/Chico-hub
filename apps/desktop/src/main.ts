import "@fontsource-variable/archivo/wdth.css";
import { mount } from "svelte";
import App from "./App.svelte";
import "./app.css";

if (import.meta.env.DEV) void import("./lib/motion.svelte.ts").then((m) => Object.assign(window, { gsap: m.gsap, motion: m.motion }));
export default mount(App, { target: document.getElementById("app")! });
