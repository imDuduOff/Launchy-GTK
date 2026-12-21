(() => {
    const grid = document.querySelector("[data-game-grid]");
    if (grid && window.LaunchyData) {
        const base = document.body.dataset.base || "";
        const createCard = (game) => {
            const card = document.createElement("article");
            card.className = "card game-card reveal";
            card.dataset.category = game.category;
            const tag = document.createElement("span");
            tag.className = "card-tag";
            tag.textContent = game.category;
            const title = document.createElement("h3");
            title.textContent = game.title;
            const description = document.createElement("p");
            description.textContent = game.description;
            const actions = document.createElement("div");
            actions.className = "card-actions";
            const download = document.createElement("a");
            download.className = "button button-primary button-small";
            download.href = `${base}pages/download.html?id=${encodeURIComponent(game.id)}`;
            download.textContent = "Télécharger";
            const details = document.createElement("a");
            details.className = "button button-secondary button-small";
            details.href = `${base}pages/architecture.html#catalogue`;
            details.textContent = "Détails";
            actions.append(download, details);
            card.append(tag, title, description, actions);
            return card;
        };
        window.LaunchyData.games.forEach((game) => grid.append(createCard(game)));
        const filters = document.querySelectorAll("[data-filter]");
        filters.forEach((button) => {
            button.addEventListener("click", () => {
                filters.forEach((item) => item.setAttribute("aria-pressed", String(item === button)));
                const filter = button.dataset.filter;
                grid.querySelectorAll(".game-card").forEach((card) => {
                    card.hidden = filter !== "all" && card.dataset.category !== filter;
                });
            });
        });
    }

    const copyButtons = document.querySelectorAll("[data-copy]");
    copyButtons.forEach((button) => {
        button.addEventListener("click", async () => {
            const target = document.querySelector(button.dataset.copy);
            if (!target) return;
            await navigator.clipboard.writeText(target.innerText);
            showToast("Commande copiée");
        });
    });

    const toast = document.createElement("div");
    toast.className = "toast";
    toast.setAttribute("role", "status");
    document.body.append(toast);
    window.showLaunchyToast = (message) => {
        toast.textContent = message;
        toast.classList.add("is-visible");
        window.setTimeout(() => toast.classList.remove("is-visible"), 1800);
    };
})();

function showToast(message) {
    if (window.showLaunchyToast) window.showLaunchyToast(message);
}
