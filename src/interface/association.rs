//! `/.well-known/apple-app-site-association` — l'autorisation donnée à l'app.
//!
//! Ce n'est pas une page : personne ne la lit. C'est le fichier que iOS va
//! chercher pour savoir si l'app a le droit d'ouvrir les liens `ontbible.com`.
//! Il est ici parce qu'il est servi, comme une page l'est — c'est le bord
//! extérieur du site, pas sa mise en forme.
//!
//! ## Pourquoi ce fichier est dangereux
//!
//! Il est aujourd'hui rendu par la **Lambda de l'API**, qui répond encore à la
//! racine du domaine. Le jour où le site prend cette racine, il doit le rendre
//! à sa place — sinon les liens partagés cessent d'ouvrir l'app, et rien ne le
//! signale.
//!
//! Trois pièges, tous silencieux :
//!
//! * il doit sortir en **`application/json`** — servi en `text/plain`, iOS
//!   l'ignore sans un mot ;
//! * **aucune redirection** n'est tolérée sur ce chemin, pas même un `/` final
//!   normalisé — d'où une route posée avant le routeur de Leptos ;
//! * il est relu **à l'installation et à la mise à jour de l'app**, et Apple
//!   le met en cache derrière son propre CDN. Une erreur ici ne se voit pas le
//!   jour où on la commet ; elle se voit des semaines plus tard, chez
//!   quelqu'un qui vient d'installer l'app.
//!
//!   **Ce fichier disait « *qu'à* l'installation », et ce « ne… que » n'est
//!   pas mesuré.** Le système rafraîchit aussi la copie d'apps **déjà
//!   installées** ; à quelle cadence et sous quelles conditions, personne ici
//!   ne l'a cherché. La session Android l'a relevé le 9 décembre 2026 en
//!   refusant de bâtir un calendrier sur l'affirmation inverse.
//!
//!   ==Une restriction qu'on n'a pas mesurée se relit comme une garantie.== Ce
//!   qui est établi : le fichier *est* lu à l'installation. Ce qui ne l'est
//!   pas : qu'il ne le soit *qu'alors*.
//!
//!   La conséquence est pratique et elle compte : on ne peut pas compter sur
//!   un rétrécissement de ce fichier pour n'atteindre que les appareils qui
//!   portent déjà le code correspondant. Un élargissement non plus — il
//!   pourrait toucher des appareils dont la liseuse ne sait pas encore lire ce
//!   qu'on vient de leur accorder, et y rouvrir une interruption.
//!
//! C'est cette invisibilité qui justifie le test plus bas. Un fichier qu'on ne
//! consulte jamais et dont la casse est différée doit être tenu par une
//! machine.
//!
//! ## `HEAD` rend un corps vide, et ce n'est pas un défaut d'ici
//!
//! Relevé par la session Android en éprouvant l'accord des liens :
//!
//! ```text
//! GET  /.well-known/assetlinks.json  →  200, application/json, 261 octets
//! HEAD /.well-known/assetlinks.json  →  200, application/json, content-length: 0
//! ```
//!
//! **Rien ne casse** : iOS et Android font tous deux un `GET`, et l'association
//! d'Apple répond de la même façon depuis le premier jour sans que personne ne
//! s'en soit aperçu. C'est le comportement d'axum sur **toutes** ses routes, pas
//! une particularité de celles-ci — le corriger ici en ferait deux exceptions
//! sans rien gagner.
//!
//! Ce qu'il faut savoir, en revanche : **un outil qui sonderait en `HEAD`
//! conclurait à un fichier vide.** C'est le motif qu'on se renvoie depuis deux
//! jours — une réponse parfaitement bien formée à une question qu'on n'avait pas
//! posée. Pour vérifier ce fichier, faire un `GET`.
//!
//! ## La vérification ne part pas de l'appareil, et c'est un quatrième piège
//!
//! **Google va chercher ce fichier depuis ses propres serveurs**, pas depuis le
//! téléphone. Ce fichier peut donc être parfait, l'appareil l'atteindre en
//! douze millisecondes, et la vérification échouer quand même.
//!
//! Relevé le 28 août 2026 sur un Galaxy S20+, dans le journal du système :
//!
//! ```text
//! AppLinksIntentOperation: Verifying requested domains
//! AppLinksAsyncVerifierV2: Error performing check: jgre: UNAVAILABLE
//! ```
//!
//! La session Android avait tout contrôlé avant de conclure — `autoVerify` posé,
//! empreinte installée conforme à celle qu'on publie, domaine joignable, et une
//! autre application `verified` sur le **même** appareil, donc le mécanisme
//! fonctionnant chez lui. C'était le service de Google qui ne répondait pas.
//!
//! **Aucun relevé fait depuis le téléphone ne peut montrer ça.** Quand un lien
//! n'ouvre pas l'app, il faut donc chercher dans cet ordre : le fichier servi en
//! `GET`, l'empreinte installée, puis l'état du service de Google — et non
//! l'inverse, où l'on réécrit un fichier qui n'a jamais été en cause.
//!
//! ## Comment interroger Google, et pourquoi une seule fois ne suffit pas
//!
//! Son service expose ce qu'il voit, et c'est la seule façon de savoir ce qu'il
//! lira au moment de vérifier :
//!
//! ```bash
//! curl -s "https://digitalassetlinks.googleapis.com/v1/statements:list\
//! ?source.web.site=https://ontbible.com\
//! &relation=delegate_permission/common.handle_all_urls"
//! ```
//!
//! **`maxAge` est le champ qui compte**, et il est rarement remarqué : c'est la
//! durée de vie **restante** de la réponse en cache. Il décroît à chaque appel,
//! donc il dit à tout moment combien de temps il reste avant relecture. Une
//! valeur qui **remonte** signifie que Google est allé rechercher le fichier —
//! c'est le signal qu'on attend après un déploiement, et il évite de sonder à
//! l'aveugle.
//!
//! **Et il faut plusieurs appels.** Le 28 août 2026, cinq appels d'affilée à
//! trois secondes d'intervalle ont rendu :
//!
//! ```text
//! 1 empreinte,  maxAge 2071 s     ← un nœud portant l'ancien fichier
//! 2 empreintes, maxAge 3463 s
//! 2 empreintes, maxAge 3460 s
//! 2 empreintes, maxAge 3457 s
//! 1 empreinte,  maxAge 2059 s     ← le même ancien, de nouveau
//! ```
//!
//! **Deux réponses contradictoires au même instant.** Ce ne sont pas deux états
//! successifs — les appels 1 et 5 encadrent les trois autres. Plusieurs nœuds
//! répondent, et ils ne s'accordent pas pendant la propagation.
//!
//! La conséquence pratique est qu'une vérification peut **réussir sur un
//! appareil et échouer sur un autre**, au même moment, sans qu'aucun défaut
//! n'existe nulle part. Le symptôme est indiscernable d'une régression.
//!
//! **Une seule mesure ne peut pas voir ça** : un appel rend une réponse
//! plausible, complète et sans erreur. C'est le contre-pied de la règle qu'on
//! s'applique partout ailleurs — ici, mesurer une fois suffit à se tromper. On
//! considère la propagation finie quand **cinq appels d'affilée** rendent tous
//! le même contenu.

/// L'identifiant d'équipe et le bundle, tels qu'Apple les attend.
///
/// Repris **tel quel** de `ONTBibleApp/backend/src/interface/web.rs`. Le bundle
/// porte le nom français (`labibleont`) alors que le domaine nomme le projet
/// (`ontbible.com`) : c'est délibéré et gelé. Un identifiant d'app se fixe à la
/// première publication ; le changer coûterait de refaire toute la
/// configuration Sign in with Apple.
pub const APP_ID: &str = "N49VNC2G57.com.labibleont.ONT";

/// Les chemins que l'app a le droit d'ouvrir — **aucun, depuis le 9 décembre
/// 2026**.
///
/// ## Ce n'est pas un retrait, c'est un changement de modèle
///
/// Un lien universel se joue **avant la page** : le système lit ce fichier,
/// décide, et ouvre l'app sans qu'une ligne de HTML n'arrive. Aucun script ne
/// tourne, donc rien ne peut demander quoi que ce soit au lecteur.
///
/// > ==Le dialogue et le lien universel s'excluent sur une même adresse : le
/// > premier suppose que la page existe, le second l'empêche d'exister.==
///
/// L'auteur a tranché le modèle de Notion : la page se charge **toujours**, et
/// elle propose — `design/ouvrir_dans_l_app.rs`, avec un schéma privé
/// `ont://read/…` que les deux liseuses reçoivent déjà. **Rien à livrer sur un
/// magasin** : le dessin marche sur tout le parc installé.
///
/// ## Ce qui l'a décidé : trois défauts en une journée
///
/// Tous les trois venaient de ce que ce fichier accordait, et aucun n'était
/// visible depuis le dépôt qui le servait :
///
/// * `/fr/liseuse/*` a avalé la **route d'authentification** — la connexion
///   web de l'auteur ouvrait l'app macOS à sa place (#174) ;
/// * les deux préfixes d'arbre réclamaient la **forme canonique**, que ni iOS
///   ni Android ne savent lire : `Router.swift:469` exige « lire » en second
///   segment. Un lien copié d'une barre d'adresse ouvrait donc l'app sur rien ;
/// * et le site **fabriquait lui-même** cette forme dans son partage (#178).
///
/// ==Réclamer un chemin qu'on ne sait pas lire transforme un lien qui marchait
/// en interruption.==
///
/// ## Ce qu'on perd, et qui a été pesé
///
/// Un lien `/fr/lire/…` partagé depuis l'app ouvrait l'app directement. Il
/// ouvrira le site, qui demandera. **C'est un geste de plus contre un choix
/// qu'on rend** — l'arbitrage est de l'auteur, posé avec son coût.
///
/// ## Les trois âges ne sont plus gardés ici, et c'est voulu
///
/// Ce commentaire exigeait que `/fr/lire/*`, `/fr/liseuse/*` et `/fr/webapp/*`
/// restent déclarés, « parce qu'un lien partagé vit dans une conversation, un
/// signet, un message archivé ». **L'argument tenait pour un lien universel**,
/// et il tombe avec lui : ces liens continuent d'ouvrir *quelque chose* — la
/// page, qui les sert tous les trois par redirection. Ils ne sont plus perdus,
/// ils sont servis autrement.
///
/// ## Le délai, qu'on ne sait pas mesurer
///
/// Apple sert ce fichier derrière son CDN et le système en rafraîchit la copie
/// d'apps déjà installées, à une cadence que personne ici n'a cherchée (voir
/// l'en-tête du module). **Une partie du parc continuera donc d'intercepter
/// ces chemins**, et n'affichera jamais la bande. Ce n'est pas un défaut :
/// c'est l'ancien comportement qui survit.
pub const PATHS: [&str; 0] = [];

/// Les chemins que l'app ne doit **pas** ouvrir, bien qu'ils soient dans la
/// liseuse.
///
/// ## Ce que ça a coûté, le 9 décembre 2026
///
/// Gloire s'est connecté avec Apple depuis Safari sur son Mac. La connexion a
/// abouti — le cookie de session était posé —, et **l'app macOS s'est ouverte à
/// sa place**. Il est resté devant un site où rien ne s'était passé.
///
/// La chaîne, mesurée en production :
///
/// ```text
/// appleid.apple.com   →  302  /fr/compte/retour?code=…   non réclamé
///                     →  302  /fr/compte                 non réclamé
///                     →  308  /fr/liseuse/compte         RÉCLAMÉ par /fr/liseuse/*
/// ```
///
/// Le parcours du compte **finit dans la liseuse**, et la liseuse est réclamée
/// en entier. Le dernier saut de la connexion web est donc un lien universel.
///
/// ==Une autorisation donnée à un préfixe est donnée à tout ce qui finira
/// dessous.== `/fr/liseuse/*` a été écrit pour des liens de lecture ; il a
/// avalé une route d'authentification qui n'existait pas encore à cet endroit
/// quand on l'a écrit.
///
/// ## Pourquoi une exclusion plutôt qu'une adresse de retour déplacée
///
/// Déplacer le retour hors de la liseuse ne suffirait pas : `/fr/compte/retour`
/// **est déjà** hors de la liseuse, et c'est la page d'arrivée qui est prise.
/// Il faudrait donc aussi sortir la page de compte des deux arbres — c'est-à-
/// dire défaire l'habillage, pour un défaut qui est dans le fichier.
///
/// Et c'est la bonne borne de toute façon : une page de compte n'est pas un
/// lien qu'on partage. Ce fichier existe pour que *le passage que quelqu'un
/// m'a envoyé* s'ouvre dans l'app, pas pour que mon écran de connexion le
/// fasse.
///
/// ## L'ordre est le mécanisme, pas une présentation
///
/// Apple évalue les composants **dans l'ordre et s'arrête au premier qui
/// accroche**. Une exclusion posée après `/fr/liseuse/*` ne serait jamais lue :
/// elle aurait l'air d'une correction et n'en serait pas une. Elles sont donc
/// émises en tête, et une épreuve tient ce rang.
///
/// ## Et ça ne te dépannera pas aujourd'hui
///
/// iOS ne relit ce fichier **qu'à l'installation ou à la mise à jour de
/// l'app**, derrière le CDN d'Apple. La correction vaut pour les installations
/// à venir ; l'appareil qui a déjà le mauvais cache le garde.
pub const EXCLUDED: [&str; 4] = [
    // Les deux arbres, parce que l'habillage décide lequel sert — et qu'un
    // lecteur qui a choisi « l'application » arrive sur le second.
    "/fr/liseuse/compte*",
    "/fr/webapp/compte*",
    // The webapp's account since it lost its segment (23 December 2026).
    "/fr/account*",
    // Hors des arbres : les trois routes qui *agissent* — `start`, `callback`,
    // `sign_out`. Aucun motif inclus ne les attrape aujourd'hui ; celui-ci est
    // écrit pour le jour où l'un d'eux s'élargira. ==Une route qui porte un
    // code d'autorisation ne doit jamais pouvoir devenir un lien universel :
    // l'app recevrait le code, et le navigateur qui l'attend n'aurait rien.==
    "/fr/compte*",
];

/// Le corps du fichier.
///
/// Écrit à la main plutôt que sérialisé : c'est un document figé de trois
/// lignes, dont la forme exacte est imposée par Apple. Une structure `serde`
/// ajouterait un étage d'indirection sans rien garantir de plus — le test, lui,
/// garantit quelque chose.
pub fn body() -> String {
    // Un composant par chemin, **les exclusions d'abord**. Apple les évalue
    // dans l'ordre et s'arrête au premier qui accroche : une exclusion placée
    // après le motif qu'elle retire ne serait jamais atteinte.
    let components = EXCLUDED
        .iter()
        .map(|path| format!(r#"{{"/":"{path}","exclude":true}}"#))
        .chain(PATHS.iter().map(|path| format!(r#"{{"/":"{path}"}}"#)))
        .collect::<Vec<_>>()
        .join(",");
    // **`webcredentials`** : l'app peut se servir des passkeys d'`ontbible.com`
    // — la même passkey ouvre le site et l'app (ONTBibleApp#617). Une seule
    // entrée : l'app Mac porte le même identifiant que l'app iOS.
    format!(
        r#"{{"applinks":{{"details":[{{"appIDs":["{APP_ID}"],"components":[{components}]}}]}},"webcredentials":{{"apps":["{APP_ID}"]}}}}"#
    )
}

// ───────────────────────── l'autorisation Android ─────────────────────────────

/// Le nom du paquet Android.
///
/// **Minuscules**, là où le bundle iOS porte `ONT` en capitales. Ce n'est pas
/// une négligence : Android impose la convention du paquet Java, iOS non, et
/// les deux identifiants sont gelés depuis la première publication de chaque
/// plateforme. Relevé dans `android/app/build.gradle.kts` — `applicationId` —
/// et non recopié d'un message.
pub const PAQUET_ANDROID: &str = "com.labibleont.ont";

/// Le fichier d'Android qui borne, et qui n'est **pas** celui-ci.
///
/// `assetlinks()` plus bas accorde le **domaine entier** — `handle_all_urls`
/// n'a pas de champ de chemins. La borne vit donc dans le filtre d'intention
/// de l'app, et elle est inscrite ici parce que **rien, dans ce dépôt, ne
/// pourrait la nommer autrement** :
///
/// ```text
/// ONTBibleApp/android/app/src/main/AndroidManifest.xml
/// ```
///
/// ## Les motifs ne sont **pas** recopiés ici, et c'est le fruit d'une faute
///
/// Ce commentaire les a portés pendant une heure, le 9 décembre 2026 : quatre
/// motifs relevés sur la branche du voisin, avec le raisonnement qui
/// justifiait chacun. Une heure plus tard, **deux n'existaient plus et deux
/// manquaient** — la session Android avait élargi sa portée à la forme
/// canonique dans le même tour.
///
/// Le pire n'était pas la liste fausse : c'était l'explication, longue et
/// convaincante, de pourquoi deux entrées supprimées devaient exister.
///
/// > ==Une liste recopiée d'un dépôt voisin ne se périme pas bruyamment :
/// > elle se relit comme une mesure.== Et le raisonnement qui l'accompagne
/// > la rend plus crédible à mesure qu'elle devient plus fausse.
///
/// On pointe donc le fichier et on dit **pourquoi il faut y aller**. Les
/// motifs vivent là où ils sont vérifiés — par la compilation de l'app et par
/// ses propres épreuves, pas par un commentaire d'ici.
///
/// ## Ce qui reste vrai quel que soit leur contenu
///
/// La borne d'Android est dans ce fichier et nulle part ailleurs, et les
/// motifs d'un filtre d'intention sont **positifs seulement** : `<data>` n'a
/// ni exclusion ni négation. Là où nous retirons trois chemins d'une liste
/// qui accorde tout, Android doit **énumérer ce qu'il réclame** — c'est le
/// geste inverse, et il ne se transpose pas.
///
/// ## Pourquoi Android ne réclame pas ce que ce fichier-ci réclame
///
/// Nous accordons `/fr/liseuse/*` et `/fr/webapp/*`. Android ne les prend pas,
/// et il a raison deux fois :
///
/// * `/fr/liseuse/` **contient** `/fr/liseuse/compte` — le préfixe même que
///   les exclusions d'`EXCLUDED` viennent de retirer ;
/// * et surtout, **aucune des deux liseuses ne sait lire la forme
///   canonique**. Relevé dans `Router.swift:469` : `parts[1] == "lire"`, là où
///   le site annonce `og:url = /fr/liseuse/bible/<livre>/<unité>`. Un lien
///   copié depuis une barre d'adresse ouvre donc l'app **sur rien**.
///
/// ==Réclamer un chemin qu'on ne sait pas lire transforme un lien qui
/// marchait en interruption.== C'est le défaut refermé sur le compte, resté
/// ouvert sur la lecture — et c'est une décision de l'auteur, pas un
/// correctif : elle change quels liens ouvrent l'app.
pub const ANDROID_MANIFEST: &str = "ONTBibleApp/android/app/src/main/AndroidManifest.xml";

/// Les empreintes de signature qu'Android acceptera.
///
/// ## Il y en aura une seconde, et il faudra l'**ajouter**
///
/// Celle-ci est la clé de **téléversement**. Avec Play App Signing, Google
/// resigne l'application avec **sa** clé, et c'est celle-là que l'appareil voit
/// en production — son empreinte n'existe qu'après le premier téléversement,
/// dans la console.
///
/// Le tableau en accepte plusieurs, et c'est ce qui rend la suite sûre : le
/// jour où l'empreinte de Google arrive, elle **s'ajoute**. La remplacer ferait
/// cesser d'être reconnues toutes les installations de test, y compris celles
/// des bêta-testeurs — et la panne serait celle du §8 ci-dessus, silencieuse.
pub const FINGERPRINTS: &[&str] = &[
    // La clé de **téléversement** — celle des versions construites sur une
    // machine de développement et installées par `adb`.
    "AB:BB:7D:95:62:DD:68:09:6D:A3:AB:0A:18:D8:16:E1:17:04:4F:13:A9:C0:0C:03:06:62:5F:F7:54:EB:AF:EE",
    // La clé de **signature de Play** — celle des installations venues du
    // Store, ajoutée le 28 août 2026 après le premier téléversement.
    //
    // Les deux coexistent parce que ce sont **deux chemins de distribution
    // simultanés**, pas deux états d'une même chose : tant qu'on installera des
    // versions locales pour les éprouver, les deux empreintes seront en usage.
    //
    // ## Celle-ci est lue sur l'app, pas dans une console
    //
    // Une première valeur a failli entrer ici, recopiée depuis la Play Console.
    // Elle était **fausse** — et la console n'avait pas menti : sa page présente
    // maintenant **deux** certificats côte à côte, la clé classique et une clé
    // post-quantique que Google vient d'introduire, avec deux boutons
    // « Empreinte SHA-256 » l'un à côté de l'autre. C'est l'autre qui a été
    // copié.
    //
    // Elle commençait par `8C:` comme celle-ci et divergeait au **deuxième**
    // octet : de quoi ne pas relire.
    //
    // Celle qui suit vient de l'objet et non d'une page, mesurée deux fois par
    // des chemins indépendants — `adb dumpsys package` sur un appareil où l'app
    // est installée depuis le Store, et `apksigner --print-certs` sur l'APK tiré
    // de cet appareil, dont le condensat a été recalculé.
    //
    // **La règle qui en sort** : quand une valeur décrit un objet qu'on peut
    // interroger, on interroge l'objet. Une console fait autorité sans être une
    // mesure — et rien, dans une page qui affiche deux empreintes, ne dit
    // laquelle Android ira lire.
    "8C:C6:7A:37:A8:CA:8C:DA:61:CB:76:F6:E0:9D:50:8D:CC:72:AF:13:D3:3B:C8:BC:9A:93:48:0B:CB:A5:C7:DA",
];

/// Le corps de `/.well-known/assetlinks.json`.
///
/// L'équivalent Android du fichier d'Apple, et il porte les **mêmes trois
/// pièges** — `application/json`, aucune redirection, mise en cache par le
/// système. Deux différences comptent :
///
/// * **Android est plus sévère sur la redirection.** Depuis Android 12, un lien
///   web non vérifié ne propose même plus de sélecteur : il part droit au
///   navigateur, sans que rien ne dise pourquoi.
/// * **Il n'y a pas de champ de chemins.** `handle_all_urls` accorde le domaine
///   entier, là où Apple laisse restreindre à `/fr/webapp/*`. C'est le filtre
///   d'intention de l'app qui borne, côté Android — donc la borne vit là-bas,
///   et ce fichier ne peut pas la reproduire.
pub fn assetlinks() -> String {
    let fingerprints = FINGERPRINTS
        .iter()
        .map(|e| format!(r#""{e}""#))
        .collect::<Vec<_>>()
        .join(",");
    format!(
        r#"[{{"relation":["delegate_permission/common.handle_all_urls"],"target":{{"namespace":"android_app","package_name":"{PAQUET_ANDROID}","sha256_cert_fingerprints":[{fingerprints}]}}}}]"#
    )
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use super::*;

    /// Le corps est du JSON valide, et il porte ce qu'Apple attend là où Apple
    /// l'attend.
    ///
    /// On navigue la structure au lieu de comparer deux chaînes : une
    /// comparaison littérale casserait au premier espace ajouté, ce qui
    /// donnerait un test qui crie sans qu'il y ait de faute.
    #[test]
    fn body_is_conforming_json() {
        let value: serde_json::Value =
            serde_json::from_str(&body()).expect("le fichier d'association doit être du JSON");

        let details = &value["applinks"]["details"][0];
        assert_eq!(details["appIDs"][0], APP_ID);
        // Les passkeys d'`ontbible.com`, partagées avec l'app.
        assert_eq!(value["webcredentials"]["apps"][0], APP_ID);

        // **Les exclusions d'abord**, puis les chemins. L'ordre est le
        // mécanisme : Apple s'arrête au premier composant qui accroche.
        for (rank, path) in EXCLUDED.iter().enumerate() {
            assert_eq!(
                details["components"][rank]["/"], *path,
                "le composant {rank} doit exclure {path}"
            );
            assert_eq!(
                details["components"][rank]["exclude"], true,
                "« {path} » est posé en tête sans son `exclude` — il \
                 *accorderait* alors ce qu'il doit retirer"
            );
        }
        for (rank, path) in PATHS.iter().enumerate() {
            let rank = EXCLUDED.len() + rank;
            assert_eq!(
                details["components"][rank]["/"], *path,
                "le composant {rank} doit déclarer {path}"
            );
            assert!(
                details["components"][rank]["exclude"].is_null(),
                "« {path} » porte un `exclude` : il n'accorderait plus rien"
            );
        }
        assert!(
            details["components"][EXCLUDED.len() + PATHS.len()].is_null(),
            "un composant de plus que les tables : le fichier et `CHEMINS` ont divergé"
        );

        // **Plus aucun chemin n'est accordé**, et cette épreuve exigeait
        // l'inverse il y a quelques heures : « les trois âges, et aucun ne
        // part ». L'argument tenait pour un lien universel et tombe avec lui —
        // voir le commentaire de `PATHS`.
        //
        // On le vérifie **sur le corps rendu** et pas seulement sur la table :
        // un composant accordé qui se glisserait ici rouvrirait l'enlèvement
        // que ce modèle existe pour supprimer, et il le rouvrirait en silence.
        for component in details["components"].as_array().into_iter().flatten() {
            assert_eq!(
                component["exclude"], true,
                "« {} » est accordé : le système ouvrirait l'app avant la page, \
                 et la bande qui demande où lire ne s'afficherait jamais",
                component["/"]
            );
        }
    }

    /// Ce qu'Apple décidera, adresse par adresse.
    ///
    /// Rejoue sa règle — **le premier composant qui accroche gagne** — plutôt
    /// que de relire la liste. Les deux tables peuvent être justes chacune et
    /// donner le mauvais verdict par leur ordre, et c'est exactement le défaut
    /// du 9 décembre : rien n'était faux, tout était dans le mauvais rang.
    ///
    /// ==Une liste de motifs ne se vérifie pas en la lisant, mais en lui posant
    /// des adresses dont on connaît la réponse.==
    ///
    /// Le `*` d'Apple couvre n'importe quelle suite de caractères, `/` compris.
    #[test]
    fn apple_opens_nothing_and_the_account_least_of_all() {
        /// Vrai si `pattern` accroche `path`, aux règles d'Apple.
        fn matches_pattern(pattern: &str, path: &str) -> bool {
            match pattern.split_once('*') {
                None => pattern == path,
                Some((start, end)) => {
                    assert!(!end.contains('*'), "un seul `*` par motif suffit ici");
                    path.len() >= start.len() + end.len()
                        && path.starts_with(start)
                        && path.ends_with(end)
                }
            }
        }

        /// Ce qu'Apple fait de ce chemin : `Some(true)` = ouvre l'app.
        fn verdict(path: &str) -> Option<bool> {
            EXCLUDED
                .iter()
                .map(|m| (m, false))
                .chain(PATHS.iter().map(|m| (m, true)))
                .find(|(m, _)| matches_pattern(m, path))
                .map(|(_, opens)| opens)
        }

        // **Plus rien n'ouvre l'app, et les liens de lecture moins que tout.**
        //
        // Ce bloc exigeait l'inverse — « c'est la raison d'être du fichier ».
        // Elle a changé le 9 décembre 2026 : la page se charge toujours, et
        // c'est elle qui propose. Un chemin accordé ici reprendrait la décision
        // au lecteur **avant** que la page n'existe.
        for link in [
            "/fr/liseuse/bible/bereshit/bereshit-1",
            "/fr/webapp/bible/bereshit/bereshit-1",
            "/fr/lire/bereshit/bereshit-1",
            "/fr/liseuse/lexique/bara",
        ] {
            assert_ne!(
                verdict(link),
                Some(true),
                "« {link} » ouvrirait l'app avant la page, et la bande qui \
                 demande où lire ne s'afficherait jamais"
            );
        }

        // Le compte reste au navigateur, dans les deux arbres et hors d'eux.
        for account in [
            "/fr/liseuse/compte",
            "/fr/webapp/compte",
            "/fr/liseuse/compte/profil",
            "/fr/compte",
            "/fr/compte/retour",
            "/fr/compte/aller/apple",
        ] {
            assert_ne!(
                verdict(account),
                Some(true),
                "« {account} » ouvrirait l'app. Sur la route de retour, l'app \
                 recevrait le code d'autorisation et le navigateur qui l'attend \
                 n'aurait rien ; sur la page d'arrivée, le lecteur verrait \
                 l'app s'ouvrir au lieu de sa connexion aboutir."
            );
        }

        // Et le reste du site n'a jamais été réclamé — on le vérifie, parce que
        // c'est ce que promet le commentaire de `PATHS`.
        for other_path in ["/fr", "/fr/le-pourquoi", "/fr/accessibilite"] {
            assert_eq!(
                verdict(other_path),
                None,
                "« {other_path} » n'est pas réclamé"
            );
        }
    }

    /// Le fichier doit rester d'accord avec le backend de l'app, qui le sert
    /// aujourd'hui. Les deux diverger, c'est exactement la panne qu'on redoute.
    ///
    /// Le test lit le dépôt voisin. S'il n'est pas là — clone partiel, machine
    /// de compilation — il passe : un test d'accord ne peut pas exiger la
    /// présence de ce avec quoi il accorde.
    #[test]
    fn identifier_agrees_with_backend() {
        let backend = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../ONTBibleApp/backend/src/interface/web.rs"
        );
        let Ok(source) = std::fs::read_to_string(backend) else {
            return;
        };
        assert!(
            source.contains(APP_ID),
            "l'identifiant d'app a changé dans le backend sans changer ici"
        );
        // ## On vérifie **l'ancien chemin seul**, et j'ai dû le réapprendre
        //
        // Cette épreuve a exigé les trois âges pendant un commit. Elle a fait
        // rougir la CI, et pour une raison qui était écrite ici même avant que
        // je ne l'efface : ==une garde qui accuse le mauvais dépôt est une
        // garde qu'on désarme.==
        //
        // La session iOS avait aligné sa copie dans **une branche**. Je l'ai
        // mesurée dans mon arbre local — où son travail était visible — et j'en
        // ai conclu qu'elle était alignée. La CI, elle, clone `dev`, où la PR
        // attendait encore.
        //
        // ```text
        // mon arbre local   /fr/lire/*  /fr/liseuse/*  /fr/webapp/*
        // dev               /fr/lire/*  …
        // ```
        //
        // ==Le dépôt voisin qu'on lit n'est pas celui que la CI clone.== Un
        // arbre de travail porte les branches de qui y travaille ; une CI ne
        // voit que ce qui est fusionné. Les deux répondent à la même commande
        // et ne disent pas la même chose.
        //
        // C'est la fenêtre de quatre heures du 29 septembre, retournée : là une
        // promotion précédait la fusion du lecteur, ici une garde précédait la
        // fusion de ce qu'elle garde. Dans les deux cas, **le rouge tombe chez
        // qui n'a rien à corriger**.
        //
        // ## Ce qu'on garde ici, et ce qu'on laisse à l'autre
        //
        // `/fr/lire/*` est l'invariant qui ne dépend de personne : il est dans
        // les deux copies depuis le premier jour, et le retirer ferait cesser
        // d'ouvrir l'app à tous les liens partagés avant le déménagement — en
        // silence, iOS ne relisant ce fichier qu'à l'installation.
        //
        // L'alignement des âges plus récents est gardé **chez le voisin**, à
        // l'endroit du geste : il l'a écrit dans son `web.rs` le 1er octobre
        // 2026. Chacun garde ce qu'il contrôle, et aucune des deux gardes ne
        // peut mettre l'autre en file d'attente.
        assert!(
            source.contains("/fr/lire/*"),
            "`/fr/lire/*` a disparu du backend : les liens partagés avant le \
             déménagement n'ouvrent plus l'app, et rien ne le signale"
        );
    }

    /// Le corps Android est du JSON valide, et conforme à ce qu'Android attend.
    ///
    /// La racine est un **tableau**, et ça n'a rien d'accessoire : Android
    /// accepte plusieurs déclarations pour un même domaine — plusieurs apps,
    /// plusieurs paquets. Un objet seul, à la place, est rejeté sans message.
    #[test]
    fn android_authorization_is_valid_json() {
        let value: serde_json::Value =
            serde_json::from_str(&assetlinks()).expect("assetlinks.json doit être du JSON");

        let first = &value[0];
        assert_eq!(
            first["relation"][0], "delegate_permission/common.handle_all_urls",
            "sans cette relation exacte, Android ignore la déclaration"
        );
        assert_eq!(first["target"]["namespace"], "android_app");
        assert_eq!(first["target"]["package_name"], PAQUET_ANDROID);

        let fingerprints = first["target"]["sha256_cert_fingerprints"]
            .as_array()
            .expect("les empreintes doivent être un tableau");
        assert_eq!(fingerprints.len(), FINGERPRINTS.len());
        assert!(
            !fingerprints.is_empty(),
            "une déclaration sans empreinte n'accorde rien, et ne dit pas qu'elle n'accorde rien"
        );
    }

    /// Chaque empreinte a la forme qu'Android exige.
    ///
    /// **La forme ne dit rien de la justesse**, et il faut le savoir en lisant ce
    /// test : la valeur fausse du 28 août portait exactement la même — 32 octets
    /// hexadécimaux majuscules, séparés par des deux-points. Elle serait passée
    /// ici sans un mot.
    ///
    /// Ce test attrape une empreinte **mal recopiée** ; il ne peut rien contre
    /// une empreinte **bien recopiée depuis la mauvaise source**. Celle-là se
    /// prévient en amont, en lisant l'objet plutôt qu'une console — voir
    /// `FINGERPRINTS`.
    ///
    /// Trente-deux octets en hexadécimal majuscule, séparés par des
    /// deux-points. Une empreinte en minuscules, ou copiée sans les
    /// séparateurs, est **acceptée à la lecture et refusée à la
    /// vérification** — le fichier reste du JSON valide, la déclaration reste
    /// bien formée, et le lien n'ouvre simplement jamais l'app.
    ///
    /// C'est la faute la plus probable ici : une empreinte se colle depuis un
    /// terminal, et `keytool` la rend dans un format, la console Play dans un
    /// autre.
    #[test]
    fn fingerprints_have_the_expected_shape() {
        for digest in FINGERPRINTS {
            let bytes: Vec<&str> = digest.split(':').collect();
            assert_eq!(
                bytes.len(),
                32,
                "une empreinte SHA-256 fait 32 octets, celle-ci en a {} : {digest}",
                bytes.len()
            );
            for byte in bytes {
                assert!(
                    byte.len() == 2
                        && byte
                            .chars()
                            .all(|c| c.is_ascii_digit() || c.is_ascii_uppercase()),
                    "« {byte} » n'est pas un octet hexadécimal majuscule dans {digest}"
                );
            }
        }
    }

    /// Les deux chemins de distribution restent accordés.
    ///
    /// Une empreinte **retirée** ne casse rien de visible : le fichier reste du
    /// JSON valide, la déclaration reste bien formée, et l'app continue d'ouvrir
    /// les liens — sur la moitié du parc qui porte l'autre clé. L'autre moitié
    /// cesse simplement, sans qu'aucune erreur ne le dise.
    ///
    /// C'est le piège que le commentaire de `FINGERPRINTS` annonce, et la seule
    /// façon de le tenir est de compter.
    #[test]
    fn both_distribution_paths_stay_declared() {
        assert_eq!(
            FINGERPRINTS.len(),
            2,
            "il faut **deux** empreintes : la clé de téléversement pour les \
             versions construites à la main, celle de Play pour les \
             installations venues du Store. En retirer une coupe silencieusement \
             les liens sur toute une moitié du parc."
        );
        assert!(
            FINGERPRINTS
                .iter()
                .collect::<std::collections::HashSet<_>>()
                .len()
                == 2,
            "les deux empreintes sont identiques — l'une des deux a été recopiée \
             sur l'autre au lieu d'être ajoutée"
        );
    }

    /// Le chemin du manifeste Android existe vraiment.
    ///
    /// ## Pourquoi on ne contrôle **que** le chemin
    ///
    /// L'envie est de vérifier les quatre motifs. Elle est mauvaise, et ce
    /// fichier porte déjà la leçon trois cents lignes plus haut : une garde
    /// qui exige d'un dépôt voisin ce qui n'y est pas encore **accuse le
    /// mauvais dépôt**, et une garde qu'on désarme ne garde plus rien.
    ///
    /// Les quatre motifs vivent dans une PR du voisin au moment où ceci est
    /// écrit. Les exiger ici ferait rougir notre CI pour un travail en cours
    /// chez quelqu'un d'autre.
    ///
    /// Ce que cette garde tient est ce que `ANDROID_MANIFEST` **affirme** :
    /// qu'un fichier est là. ==Un pointeur vers le dépôt d'à côté se périme en
    /// silence : le fichier déménage, la constante reste, et le commentaire
    /// qui l'explique se relit comme s'il était juste.==
    ///
    /// Elle se tait si le dépôt n'est pas là — un test d'accord ne peut pas
    /// exiger la présence de ce avec quoi il accorde.
    #[test]
    fn android_manifest_is_there() {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/..");
        let neighbor = std::path::Path::new(root).join("ONTBibleApp");
        if !neighbor.is_dir() {
            return;
        }
        // Le chemin se dérive de la constante, jamais réécrit à côté d'elle :
        // deux exemplaires finiraient par désigner deux endroits, et c'est
        // précisément ce qu'on vient de documenter.
        let from_root = std::path::Path::new(root).join(ANDROID_MANIFEST);
        assert!(
            from_root.is_file(),
            "`MANIFESTE_ANDROID` pointe « {ANDROID_MANIFEST} », qui n'existe \
             pas. La borne des liens universels d'Android y vit, et ce dépôt \
             n'a aucun autre moyen de la nommer : un chemin faux rend le \
             commentaire qui l'explique indétectablement périmé."
        );
    }

    /// Le paquet reste d'accord avec le dépôt Android.
    ///
    /// Même raison que pour le backend : deux identifiants qui divergent font
    /// une panne muette. Le test lit le dépôt voisin et se tait s'il n'est pas
    /// là — un test d'accord ne peut pas exiger la présence de ce avec quoi il
    /// accorde.
    #[test]
    fn package_matches_the_android_repository() {
        let gradle = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../ONTBibleApp/android/app/build.gradle.kts"
        );
        let Ok(source) = std::fs::read_to_string(gradle) else {
            return;
        };
        assert!(
            source.contains(&format!("applicationId = \"{PAQUET_ANDROID}\"")),
            "`applicationId` a changé dans le dépôt Android sans changer ici — \
             les liens cesseront d'ouvrir l'app, et rien ne le dira"
        );
    }
}
