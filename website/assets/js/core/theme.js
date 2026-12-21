const storageKey = "launchy-theme";

export function initTheme() {
  const button = document.querySelector("[data-theme-toggle]");
  let saved = null;
  try {
    saved = localStorage.getItem(storageKey);
  } catch {
    saved = null;
  }
  const preferred = window.matchMedia("(prefers-color-scheme: light)").matches ? "light" : "dark";
  setTheme(saved || preferred);
  if (!button) return;
  button.addEventListener("click", () => {
    const next = document.documentElement.dataset.theme === "light" ? "dark" : "light";
    setTheme(next);
    try {
      localStorage.setItem(storageKey, next);
    } catch {
      return;
    }
  });
}

function setTheme(theme) {
  document.documentElement.dataset.theme = theme;
  document.querySelectorAll("[data-theme-toggle]").forEach((button) => {
    button.setAttribute("aria-label", theme === "light" ? "Activer le thème sombre" : "Activer le thème clair");
    button.setAttribute("title", theme === "light" ? "Thème sombre" : "Thème clair");
  });
}
