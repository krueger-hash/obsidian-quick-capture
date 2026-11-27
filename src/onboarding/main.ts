import { mount } from "svelte";
import "../lib/styles/theme.css";
import Onboarding from "./Onboarding.svelte";

const app = mount(Onboarding, { target: document.getElementById("app")! });

export default app;
