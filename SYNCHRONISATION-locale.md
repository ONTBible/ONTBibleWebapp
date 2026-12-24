# Les entrées locales de ONTBibleWebapp

Ce fichier porte ce que **ce dépôt seul** a appris. Il ne voyage jamais.

`SYNCHRONISATION.md`, à côté, est une **copie engendrée** du tronc commun, qui
vit dans `ONTBible/ONTBibleTranslation`. Le workflow Journal la réécrit en
entier : une entrée locale écrite là-bas disparaîtrait au prochain passage.
Elle s'écrit donc ici, avec la marque `*(local)*` dans son titre.

---

## 24 décembre 2026 — le temple, l'appareil, et un clic qu'on ne voyait qu'en ligne *(local)*

### Une scène, un appareil, trois PR

- **Le temple est une seule scène pour toutes les pages** de la vitrine :
  `design/temple.rs` monte un canvas une fois, dans `App`, hors des routes, et
  changer de page revient à marcher vers une autre pièce. Le rendu est
  `design/door_gl.rs`, en WebGL2. Arrivé sur `main` avec **#391**
  (`temple-rooms`).
- **`door_gl.rs` est plus ancien que le temple** : il vient de **#371**
  (`showcase-home`), la porte du seuil en 3D.
- **L'appareil du visiteur** est `design/device_gl.rs`, piloté par
  `DeviceModel` (`design/device_model.rs`). Arrivé avec **#385**
  (`device-model`), pour « Sur chaque écran ».
- **#435** reprend le même modèle sur `/fr/app` :
  `<DeviceModel device app_only=true />`. `AppScreen` et le châssis plat ont
  disparu. Ses règles CSS (`.frame`, `.frame-screen`, `.frame-button*`,
  `.frame-glare`) ont été retirées ensuite, plus aucune page ne les employant.
- **`app_only`** passe par `Device::that_runs_the_app` : un visiteur sous
  Android (`Pixel`) ou sous Windows (`Pc`) voit un iPhone, puisque l'app n'existe
  pas chez lui.

### « Lire » sautait la marche vers l'Arche, en ligne seulement — #433

`interface/host_guard.rs` envoie un lien vers l'autre hôte par un chargement
complet. Il écoute le clic **sur `window`, en phase de capture**, il est
installé **avant le routeur** (`lib.rs::hydrate`), et il appelle
`stop_immediate_propagation`. L'écouteur du temple, posé après, ne voyait donc
jamais le clic : depuis la vitrine, « Lire » ouvrait la webapp d'un coup.

Il ne s'active que sur un hôte qu'il reconnaît (`Host::from_name`). Sur
`127.0.0.1`, il s'efface : **le défaut était invisible en local**.

Depuis #433, c'est `host_guard` qui appelle lui-même
`door_gl::walk_out(adresse)`, et **seulement vers la webapp** : la marche
traverse le voile puis ouvre l'adresse. Sans temple — pas de WebGL, ou moins
de mouvement demandé —, `walk_out` rend `false` et le chargement part tout de
suite.

> ==Un écouteur qui arrête la propagation décide pour tous ceux d'après== — y
> compris pour ceux qu'on écrira plus tard.

### Voir les deux hôtes en local

En compilation de développement, `Host::from_name` reconnaît
`ontbible.localhost` comme la vitrine et `app.ontbible.localhost` comme la
webapp (`domain/hosts.rs`). Les navigateurs envoient tout `*.localhost` vers
cette machine : `http://ontbible.localhost:3000` et
`http://app.ontbible.localhost:3000` suffisent, le port étant celui du serveur.

**Mais l'arrivée est en production.** Un lien qui change d'hôte part vers
`Host::origin()`, qui ne connaît que `https://ontbible.com` et
`https://app.ontbible.com`. Mesuré : le serveur, à qui l'on donne l'hôte de
développement par `x-ont-host`, renvoie `/fr/webapp/bible` vers
`https://app.ontbible.com/fr/bible`. En local, on voit donc **le départ** — le
garde, la marche du temple —, pas la page d'arrivée.

C'est voulu, et `origin()` reste tel quel : le départ est ce qui se casse en
local, et **l'arrivée se vérifie en production après chaque déploiement**.
