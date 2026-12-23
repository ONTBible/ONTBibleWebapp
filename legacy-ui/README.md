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
| `reader_routes.rs` | les onze routes de `/fr/reader/…` — `interface/app.rs` |
| `reading_page.rs` | le gabarit complet, avec ses deux habillages — `design/reading_page.rs` |
| `edition.rs` | les branches propres à l'édition, chacune avec son fichier d'origine |
| `edition.css` | les dix-neuf règles `.edition-screen` — `style/main.css` |

Vérifié au retrait : le HTML servi des 19 pages témoins (accueil, pages du site,
tous les écrans de la webapp) est identique avant et après, aux empreintes près
et au marqueur vide de l'en-tête retiré.
