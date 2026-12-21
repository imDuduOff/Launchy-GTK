(() => {
    const reduceMotion = window.matchMedia("(prefers-reduced-motion: reduce)");
    const layers = Array.from(document.querySelectorAll("[data-parallax]"));
    let scheduled = false;

    const update = () => {
        const offset = window.scrollY;
        layers.forEach((layer) => {
            const speed = Number(layer.dataset.parallax || 0.08);
            layer.style.transform = `translate3d(0, ${offset * speed}px, 0)`;
        });
        scheduled = false;
    };

    const requestUpdate = () => {
        if (!scheduled && !reduceMotion.matches) {
            scheduled = true;
            window.requestAnimationFrame(update);
        }
    };

    window.addEventListener("scroll", requestUpdate, { passive: true });
    reduceMotion.addEventListener("change", () => {
        if (reduceMotion.matches) {
            layers.forEach((layer) => layer.style.removeProperty("transform"));
        }
        requestUpdate();
    });
    update();
})();
