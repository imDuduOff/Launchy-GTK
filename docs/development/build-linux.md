# Build Linux

```bash
git clone https://github.com/imDuduOff/Launchy-GTK.git
cd Launchy-GTK
cargo build --release -p launchy-gtk -p launchy-cli -p launchy-gamecheck
```

Les binaires sont `target/release/launchy`, `target/release/launchy-cli` et `target/release/launchy-gamecheck`.
