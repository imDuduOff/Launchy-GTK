# Launchy

Launchy est un lanceur de jeux écrit en Rust avec une interface GTK4. Il organise des exécutables locaux, télécharge des jeux depuis `https://games.launchy.vynora.fr/game/:id` et fournit **Launchy GameCheck™**, un moniteur de santé des processus.

## Fonctionnalités

- Bibliothèque persistante en JSON avec écritures atomiques.
- Ajout et lancement d’exécutables locaux.
- Téléchargement par identifiant avec validation des chemins et fichier `.part`.
- Onboarding GTK avec trois wallpapers SVG originaux.
- CLI pour la bibliothèque, le catalogue, le diagnostic et GameCheck.
- GameCheck avec sévérités minimal, modéré et critique.
- Site statique avec navbar, boutons, cartes, parallaxe et animations réduites.
- Icônes SVG classées et aucune police ou icône distante.

## Architecture

Le workspace contient quatre crates :

- `crates/launchy-core` : modèles, repositories, services et plateforme.
- `crates/launchy-gtk` : application GTK4, controllers, vues et CSS.
- `crates/launchy-cli` : commandes d’administration et de GameCheck.
- `crates/launchy-gamecheck` : moniteur léger et rapports.

Voir [ARCHITECTURE.md](ARCHITECTURE.md) et [docs/architecture/overview.md](docs/architecture/overview.md).

## Installation et build

### Arch Linux

```bash
sudo pacman -S --needed rust gtk4 pkgconf git
git clone https://github.com/imDuduOff/Launchy-GTK.git
cd Launchy-GTK
cargo build --release -p launchy-gtk -p launchy-cli -p launchy-gamecheck
```

Les binaires sont `target/release/launchy`, `target/release/launchy-cli` et `target/release/launchy-gamecheck`.

Pour les installer :

```bash
sudo install -m755 target/release/launchy /usr/local/bin/launchy
sudo install -m755 target/release/launchy-cli /usr/local/bin/launchy-cli
sudo install -m755 target/release/launchy-gamecheck /usr/local/bin/launchy-gamecheck
```

### Windows

Utilisez MSYS2 UCRT avec Rust, GTK4 et pkgconf :

```powershell
winget install MSYS2.MSYS2
C:\msys64\usr\bin\bash.exe -lc "pacman -S --needed mingw-w64-ucrt-x86_64-toolchain mingw-w64-ucrt-x86_64-gtk4 mingw-w64-ucrt-x86_64-pkgconf"
```

Dans le shell MSYS2, depuis la racine du dépôt :

```bash
cargo build --release -p launchy-gtk -p launchy-cli -p launchy-gamecheck
```

Le script `scripts/windows/build-windows.ps1` automatise cette étape.

### macOS

```bash
xcode-select --install
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
brew install gtk+4 pkg-config
cargo build --release -p launchy-gtk -p launchy-cli -p launchy-gamecheck
```

## Utilisation

```bash
cargo run -p launchy-gtk
cargo run -p launchy-cli -- list
cargo run -p launchy-cli -- add "Mon jeu" /chemin/vers/jeu
cargo run -p launchy-cli -- download mon-jeu "Mon jeu" mon-jeu.zip
cargo run -p launchy-gamecheck -- /chemin/vers/jeu
```

## GameCheck™

GameCheck lance le jeu avec un `Child` Rust et échantillonne son état sans cibler les processus système.

- **Minimal** : observation continue.
- **Modéré** : notification par défaut ; l’arrêt est optionnel avec `stop_on_moderate`.
- **Critique** : arrêt contrôlé du processus enfant et alerte.

Sous Unix, l’arrêt commence par `SIGTERM`, attend le délai de grâce puis utilise `kill` si nécessaire. Le sampling CPU et mémoire détaillé est implémenté sous Linux ; macOS suit l’existence du processus et Windows suit le cycle de vie du handle.

## Site web

```bash
python3 scripts/website/serve.py
python3 scripts/website/check_links.py
```

Le serveur d’aperçu écoute uniquement sur `127.0.0.1:8080`. Le site peut être publié en copiant le contenu de `website` sur un hébergeur statique.

## Assets et polices

Les icônes sont dans `assets/icons` et `website/assets/icons`. Les wallpapers sont dans `assets/wallpapers`. Aucun fichier de police n’est fourni : l’interface utilise la pile de polices système. Les seules dépendances tierces sont les crates Rust et les bibliothèques système GTK nécessaires à la compilation.

## Arborescence complète

```text
Launchy-GTK/
    .github/
        CODEOWNERS
        ISSUE_TEMPLATE/
            bug_report.md
            feature_request.md
        PULL_REQUEST_TEMPLATE.md
        dependabot.yml
        workflows/
            ci.yml
            website.yml
    .gitignore
    ARCHITECTURE.md
    BUILD.md
    CHANGELOG.md
    CONTRIBUTING.md
    Cargo.lock
    Cargo.toml
    LICENSE
    Makefile
    README.md
    assets/
        dbus/
            fr.launchy.Launchy.service
        desktop/
            launchy.desktop
        icons/
            actions/
                core/
                    add.svg
                    download.svg
                    launch.svg
                    stop.svg
                view/
                    close.svg
                    fullscreen.svg
                    refresh.svg
            application/
                launcher.svg
                library.svg
                logo.svg
                settings.svg
            games/
                controller.svg
                game.svg
                installed.svg
                remote.svg
            status/
                critical.svg
                error.svg
                info.svg
                success.svg
                warning.svg
            website/
                architecture.svg
                gamecheck.svg
                github.svg
                logo.svg
                parallax.svg
        metainfo/
            fr.launchy.Launchy.metainfo.xml
        wallpapers/
            aurora.svg
            dune.svg
            midnight.svg
    config/
        default/
            catalog.json
            gamecheck.json
            library.json
            settings.json
        examples/
            downloads.json
            events.jsonl
            library.json
        schema/
            gamecheck.schema.json
            library.schema.json
            settings.schema.json
    crates/
        launchy-cli/
            Cargo.toml
            src/
                commands/
                    library/
                        add.rs
                        launch.rs
                        list.rs
                        mod.rs
                    mod.rs
                    system/
                        doctor.rs
                        download.rs
                        gamecheck.rs
                        mod.rs
                context.rs
                main.rs
                output/
                    json.rs
                    mod.rs
                    text.rs
            tests/
                cli.rs
        launchy-core/
            Cargo.toml
            src/
                error.rs
                lib.rs
                model/
                    download.rs
                    event.rs
                    executable.rs
                    game.rs
                    library.rs
                    mod.rs
                    settings.rs
                    stats.rs
                    wallpaper.rs
                platform/
                    linux.rs
                    macos.rs
                    mod.rs
                    paths.rs
                    process.rs
                    windows.rs
                repository/
                    json.rs
                    memory.rs
                    mod.rs
                    paths.rs
                    serializer.rs
                service/
                    catalog.rs
                    download.rs
                    event_bus.rs
                    launch.rs
                    library_service.rs
                    mod.rs
                    settings_service.rs
                util/
                    fs.rs
                    id.rs
                    mod.rs
                    time.rs
                    url.rs
            tests/
                library.rs
                url.rs
        launchy-gamecheck/
            Cargo.toml
            src/
                config/
                    mod.rs
                    model.rs
                    validation.rs
                error.rs
                events/
                    mod.rs
                    model.rs
                lib.rs
                main.rs
                monitor/
                    actions.rs
                    mod.rs
                    runner.rs
                    severity.rs
                platform/
                    linux.rs
                    macos.rs
                    mod.rs
                    windows.rs
                report/
                    console.rs
                    json.rs
                    mod.rs
                sampler.rs
            tests/
                config.rs
                severity.rs
        launchy-gtk/
            Cargo.toml
            resources/
                css/
                    application.css
                    game_cards.css
                    onboarding.css
                    responsive.css
            src/
                app.rs
                assets.rs
                controller/
                    download/
                        mod.rs
                        service.rs
                    launch/
                        mod.rs
                        service.rs
                    library/
                        mod.rs
                        service.rs
                    mod.rs
                    onboarding/
                        mod.rs
                        service.rs
                    ui/
                        download_actions.rs
                        library_actions.rs
                        mod.rs
                        onboarding_actions.rs
                lib.rs
                main.rs
                style/
                    loader.rs
                    mod.rs
                    theme.rs
                view/
                    game_row.rs
                    main_window.rs
                    mod.rs
                    status_bar.rs
                    wallpaper_picker.rs
    docs/
        README.md
        api/
            core.md
            gamecheck.md
        architecture/
            overview.md
            persistence.md
            state-management.md
            testing.md
            threading.md
        assets/
            icons.md
            wallpapers.md
        development/
            build-linux.md
            build-macos.md
            build-windows.md
            release.md
            setup-arch.md
        gamecheck/
            actions.md
            linux.md
            overview.md
            severity.md
            windows-macos.md
        security.md
        website/
            animation.md
            structure.md
    packaging/
        arch/
            PKGBUILD
            launchy.install
        linux/
            build.sh
            install.sh
            launchy-gamecheck@.service
            launchy.service
            uninstall.sh
        macos/
            Info.plist
            build.sh
            entitlements.plist
        windows/
            build.ps1
            launchy.iss
    rust-toolchain.toml
    scripts/
        arch/
            build-linux.sh
            check.sh
            install-rust.sh
            run-dev.sh
        macos/
            build-macos.sh
            install-rust.sh
        release/
            archive.sh
            checksums.sh
        website/
            check_links.py
            serve.py
        windows/
            build-windows.ps1
            install-rust.ps1
    website/
        assets/
            css/
                animations.css
                base.css
                components.css
                pages.css
                responsive.css
                tokens.css
            icons/
                brand/
                    logo.svg
                features/
                    download.svg
                    library.svg
                    palette.svg
                    shield.svg
                navigation/
                    arrow.svg
                    close.svg
                    external.svg
                    menu.svg
                social/
                    github.svg
                    mail.svg
                    rss.svg
                status/
                    critical.svg
                    error.svg
                    info.svg
                    success.svg
                    warning.svg
            images/
                architecture.svg
                gamecheck.svg
                hero.svg
                library.svg
                og-cover.svg
            js/
                app.js
                components.js
                data.js
                parallax.js
        index.html
        pages/
            404.html
            architecture.html
            download.html
            gamecheck.html
            games.html
        robots.txt
        site.webmanifest
        sitemap.xml
```

## Vérifications

```bash
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo check --workspace
python3 scripts/website/check_links.py
```

Voir [BUILD.md](BUILD.md), [CONTRIBUTING.md](CONTRIBUTING.md) et [docs](docs/README.md).
