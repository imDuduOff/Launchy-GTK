import { initNavigation } from "./navigation.js";
import { initTheme } from "./theme.js";
import { initParallax } from "../motion/parallax.js";
import { initReveal } from "../motion/reveal.js";
import { initCounters } from "../motion/counters.js";
import { initEndpointDemo } from "./endpoint.js";

function start() {
  initNavigation();
  initTheme();
  initParallax();
  initReveal();
  initCounters();
  initEndpointDemo();
}

if (document.readyState === "loading") {
  document.addEventListener("DOMContentLoaded", start, { once: true });
} else {
  start();
}
