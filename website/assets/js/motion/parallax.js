export function initParallax() {
  const layers = [...document.querySelectorAll("[data-parallax]")];
  if (!layers.length || window.matchMedia("(prefers-reduced-motion: reduce)").matches) return;
  let ticking = false;
  const update = () => {
    const scroll = window.scrollY;
    layers.forEach((layer) => {
      const speed = Number(layer.dataset.speed || 0.06);
      layer.style.transform = `translate3d(0, ${scroll * speed}px, 0)`;
    });
    ticking = false;
  };
  window.addEventListener("scroll", () => {
    if (ticking) return;
    ticking = true;
    requestAnimationFrame(update);
  }, { passive: true });
  update();
}
