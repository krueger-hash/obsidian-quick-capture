import { mount } from "svelte";
import "../lib/styles/theme.css";
import Capture from "./Capture.svelte";

const app = mount(Capture, { target: document.getElementById("app")! });

export default app;
