# Réglage de la barre

Règle la puissance et le timbre d'une barre de son Sound Blaster GS3, et rend ce réglage permanent. Linux avec PipeWire et WirePlumber pour l'instant. Logiciel indépendant, sans lien avec Creative.

## Les dossiers

- `application/` : le logiciel construit, celui que le menu ouvre (hors de git).
- `interface/` : la fenêtre (HTML, CSS, JavaScript).
- `src-tauri/src/reglage.rs` : ce que l'on règle et ses limites.
- `src-tauri/src/filtre.rs` : le calcul du son.
- `src-tauri/src/memoire.rs` : l'enregistrement du réglage et du précédent.
- `src-tauri/src/sortie_linux.rs` : tout ce qui est propre à Linux.

## Construire

`cargo build --release` dans `src-tauri`, avec Rust, `libwebkit2gtk-4.1-dev` et `librsvg2-dev`.
