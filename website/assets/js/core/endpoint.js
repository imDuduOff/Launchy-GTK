export function initEndpointDemo() {
  const form = document.querySelector("[data-endpoint-form]");
  if (!form) return;
  const input = form.querySelector("input[name='game-id']");
  const output = document.querySelector("[data-endpoint-output]");
  form.addEventListener("submit", (event) => {
    event.preventDefault();
    const id = input.value.trim();
    if (!id) {
      output.textContent = "Saisissez un identifiant de jeu.";
      return;
    }
    output.textContent = `https://games.launchy.vynora.fr/game/${encodeURIComponent(id)}`;
  });
}
