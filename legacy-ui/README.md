# legacy-ui — l'édition retirée

Le 23 décembre 2026, Gloire a retiré l'habillage « liseuse » (l'édition,
`/fr/reader/…`) : la webapp est le seul lecteur. Ses fichiers ne sont pas
supprimés, ils sont rangés ici. Ce dossier n'est **pas compilé** : rien de ce
qui s'y trouve n'est servi.

Toute adresse de l'édition mène en un seul 308 à la même page de la webapp
(`legacy_path`, `src/main.rs`).

| fichier | d'où il vient |
|---|---|
| `layout_choice.rs` | le choix de l'habillage dans « Vous » — `pages/account.rs` |
| `layout_follow.rs` | l'effet qui suivait la préférence et son cookie — `design/reading_settings.rs` |
