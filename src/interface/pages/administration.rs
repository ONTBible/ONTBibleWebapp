//! L'écran d'administration — qui porte quel droit.
//!
//! # Pourquoi il vit hors des arbres du lecteur
//!
//! Ce n'est ni une page de l'édition ni un écran de la webapp : c'est un
//! tableau de bord, et il n'a ni version anglaise ni raison d'être trouvé.
//! D'où `/admin`, à la racine, et non `/fr/admin` — un préfixe de langue
//! promettrait un `/en/admin` qui n'existera jamais.
//!
//! # Ce que ça lui épargne, par construction
//!
//! Vivant hors des arbres, il **n'a pas de sélecteur de thème**, donc il rend
//! toujours en `mystique`. C'est ce qui le met à l'abri de la dette connue du
//! dépôt : l'or de la marque est à 3,12:1 sur fond clair — sous AA — et à
//! 10,42:1 sur `mystique`.
//!
//! > ==Une dette évitée par construction ne redemande pas de vigilance.==
//!
//! # Ce que le premier jet ne fait pas, et pourquoi c'est écrit
//!
//! Il **lit**, il n'écrit pas. Décision de l'auteur, 9 décembre 2026.
//!
//! Et il ne montre que le registre des droits, non l'atelier ni les identités
//! que la maquette dessinait :
//!
//! | section | ce qui manque |
//! |---|---|
//! | l'atelier | `/atelier/manifeste` exige `Droit::LireLAtelier`, qu'un administrateur n'a pas forcément |
//! | les identités | `GET /identites` ne rend que celles **du porteur du jeton** — elle ne répond pas à une question d'administration |
//!
//! Les dessiner vides aurait promis ce qui n'existe pas. On répare un texte
//! qui promet trop par la fonctionnalité, jamais par la phrase.

use leptos::prelude::*;

use crate::api::{le_registre, RefusDuRegistre};
use crate::domaine::administration::SujetDuRegistre;
use crate::interface::design::attente::Attente;
use crate::interface::design::{Bloc, Entete};
use crate::interface::tete::Tete;

/// L'écran d'administration.
#[component]
pub fn Administration() -> impl IntoView {
    // `new_blocking` : le serveur attend la réponse et rend la page entière.
    // En flux, le tableau partirait après `</html>` et n'existerait pas sans
    // JavaScript — pour une page dont tout le contenu est ce tableau.
    let registre = Resource::new_blocking(|| (), |_| async { le_registre().await });

    // ## Cette page-ci ne se met en cache nulle part
    //
    // Tout le site est en `no-cache`, et c'est délibéré : il autorise le
    // bouton « précédent » et n'exige qu'une révalidation. Ce qu'il autorise
    // aussi, c'est qu'un intermédiaire **garde le corps** de la réponse.
    //
    // Pour une page qui rend qui porte quel droit, ça ne convient pas. Elle
    // pose donc `private, no-store` — `private` interdit le stockage par un
    // partagé, `no-store` interdit le stockage tout court.
    //
    // ==Une règle générale avec sa raison ne se change pas pour une page : la
    // page pose la sienne, et la règle générale s'efface devant elle.== Le
    // filtre de `main.rs::sans_cache` rend la main dès qu'un `cache-control`
    // est déjà là — c'est sa toute première ligne, et elle existait avant ce
    // besoin.
    #[cfg(feature = "ssr")]
    if let Some(reponse) = use_context::<leptos_axum::ResponseOptions>() {
        reponse.insert_header(
            axum::http::header::CACHE_CONTROL,
            axum::http::HeaderValue::from_static("private, no-store"),
        );
    }

    view! {
        // ## `noindex`, et surtout pas un `Disallow`
        //
        // La tentation serait d'écrire `Disallow: /admin` dans `robots.txt`.
        // Ce serait l'inverse de ce qu'on veut : **ce fichier est public**, et
        // y inscrire l'adresse la publie à quiconque le lit — y compris à qui
        // cherche précisément ce qu'un site préfère cacher.
        //
        // > ==Ce qui protège cette page n'est ni le plan de site ni
        // > `robots.txt` : c'est `session_valide()`.== Les deux autres
        // > décident seulement si on la trouve.
        //
        // `follow` et non `nofollow` : il n'y a rien à suivre d'ici, et
        // `nofollow` dirait quelque chose de faux sur des liens qui n'existent
        // pas.
        <Tete
            titre="Administration"
            description="Qui porte quel droit sur La Bible ONT."
            chemin="/admin"
            hors_index=true
        />

        <Entete />
        <Bloc page=true>
            <a
                href="/fr"
                class="text-sm uppercase tracking-capitales text-encre-douce no-underline hover:text-encre"
            >
                "← Retour"
            </a>

            <h1 class="mt-6">"Administration"</h1>
            <p class="mb-12 text-encre-douce">
                "Ce que le serveur sait des droits, au moment où cette page a été demandée."
            </p>

            <h2 class="mb-4">"Le registre des droits"</h2>

            <Suspense fallback=|| {
                // Le composant du depot, depuis #179 — il fait ce que
                // j'avais ecrit a la main, et en plus il bouge et se tait
                // sous `prefers-reduced-motion`.
                //
                // Cinq lignes : l'en-tete du tableau et quatre rangs. La
                // reserve est en `lh` et non en pixels — une reserve en
                // pixels serait fausse exactement pour qui agrandit le
                // corps du texte.
                view! { <Attente lignes=5 /> }
            }>
                {move || Suspend::new(async move {
                    match registre.await {
                        Ok(Ok(sujets)) if sujets.is_empty() => view! { <RegistreVide /> }.into_any(),
                        Ok(Ok(sujets)) => view! { <TableDuRegistre sujets=sujets /> }.into_any(),
                        Ok(Err(refus)) => view! { <Refus refus=refus /> }.into_any(),
                        // Une erreur de transport — le serveur n'a pas pu
                        // répondre du tout. Distincte d'un refus, qui est une
                        // réponse.
                        Err(erreur) => {
                            view! {
                                <Avertissement>
                                    "Le serveur n'a pas pu répondre : " {erreur.to_string()}
                                </Avertissement>
                            }
                                .into_any()
                        }
                    }
                })}
            </Suspense>
        </Bloc>
    }
}

/// Le registre, en tableau.
///
/// `tabular-nums` sur l'ensemble : une colonne n'est pas une phrase. Sans
/// chasse fixe, un `1` et un `7` n'ont pas la même largeur et les colonnes
/// ondulent d'une ligne à l'autre.
#[component]
fn TableDuRegistre(sujets: Vec<SujetDuRegistre>) -> impl IntoView {
    view! {
        <div class="overflow-x-auto">
            <table class="w-full border-collapse text-start tabular-nums">
                <thead>
                    <tr class="border-b border-filet/50 text-start">
                        <th class="py-3 pe-4 text-start text-sm uppercase tracking-capitales text-encre-douce">
                            "Sujet"
                        </th>
                        <th class="py-3 pe-4 text-start text-sm uppercase tracking-capitales text-encre-douce">
                            "Nature"
                        </th>
                        <th class="py-3 pe-4 text-start text-sm uppercase tracking-capitales text-encre-douce">
                            "Droits"
                        </th>
                        <th class="py-3 text-start text-sm uppercase tracking-capitales text-encre-douce">
                            "Désigne un compte"
                        </th>
                    </tr>
                </thead>
                <tbody>
                    {sujets
                        .into_iter()
                        .map(|sujet| {
                            let ecrit = sujet.tel_qu_ecrit();
                            let droits = sujet.droits.join(", ");
                            let nature = if sujet.nature == "nom" {
                                "nom d'usage"
                            } else {
                                "identifiant"
                            };
                            view! {
                                <tr class="border-b border-filet/30">
                                    <td class="py-3 pe-4">
                                        <code class="text-sm">{ecrit}</code>
                                        {sujet
                                            .nom_actuel
                                            .map(|nom| {
                                                view! {
                                                    <span class="mt-1 block text-sm text-encre-douce">
                                                        "aujourd'hui @"
                                                        {nom}
                                                    </span>
                                                }
                                            })}
                                    </td>
                                    <td class="py-3 pe-4 text-sm text-encre-douce">{nature}</td>
                                    <td class="py-3 pe-4 text-sm">{droits}</td>
                                    <td class="py-3">
                                        <Designe etat=sujet.designe />
                                    </td>
                                </tr>
                            }
                        })
                        .collect_view()}
                </tbody>
            </table>
        </div>

        <p class="mt-6 text-sm text-encre-douce">
            "Un sujet qui ne désigne personne n'est pas une erreur de configuration visible : "
            "il entre dans le registre sans déclencher aucune alerte, et les journaux du "
            "serveur diront que tout va bien. Cette colonne est le seul endroit où ça se voit."
        </p>
    }
}

/// L'état d'un sujet — désigne, ne désigne pas, ou on ne sait pas.
///
/// **Trois états, pas deux.** Replier « on n'a pas pu vérifier » sur « non »
/// ferait d'une panne de lecture une accusation, et enverrait chercher une
/// faute de frappe qui n'existe pas.
///
/// Et la couleur ne porte rien toute seule : chaque état est écrit en toutes
/// lettres. Une pastille verte ou rouge sans mot est illisible pour qui
/// distingue mal les couleurs — et pour qui lit à l'oreille.
#[component]
fn Designe(etat: Option<bool>) -> impl IntoView {
    match etat {
        Some(true) => view! { <span class="text-sm text-accent">"oui"</span> }.into_any(),
        Some(false) => view! {
            <span class="text-sm text-accentuation">"non — personne ne le porte"</span>
        }
        .into_any(),
        None => view! {
            <span class="text-sm text-encre-douce">"non vérifié"</span>
        }
        .into_any(),
    }
}

/// Le registre est vide — l'état de tout déploiement non configuré.
#[component]
fn RegistreVide() -> impl IntoView {
    view! {
        <Avertissement>
            "Le registre est vide : " <code>"ONT_DROITS"</code>
            " ne porte aucune déclaration sur ce déploiement."
        </Avertissement>
        <p class="mt-4 text-sm text-encre-douce">
            "Ce n'est pas une panne. C'est l'état par défaut, et il est voulu : un compte "
            "absent du registre n'a aucun droit, donc une configuration oubliée ferme un "
            "accès au lieu d'en ouvrir un."
        </p>
    }
}

/// Ce que le serveur a refusé, et ce qu'il faut en faire.
#[component]
fn Refus(refus: RefusDuRegistre) -> impl IntoView {
    match refus {
        RefusDuRegistre::SansSession => view! {
            <Avertissement>"Il faut un compte ouvert pour voir cette page."</Avertissement>
            <p class="mt-4 text-sm text-encre-douce">
                // Par `chemins`, jamais en dur : une garde du depot le releve,
                // et elle a raison — une adresse ecrite a la main survit au
                // jour ou l'arbre change de nom.
                <a
                    href=crate::domaine::chemins::compte(crate::domaine::lecture::Arbre::Liseuse)
                    class="text-accent"
                >
                    "Ouvrir une session"
                </a>
            </p>
        }
        .into_any(),
        // **Et surtout pas « reconnectez-vous ».** La session est parfaite ;
        // se reconnecter réussirait, et le refus reviendrait. C'est la boucle
        // que le backend évite en séparant `401` de `403`, et la perdre ici
        // l'annulerait au dernier mètre.
        RefusDuRegistre::SansLeDroit => view! {
            <Avertissement>
                "Ce compte n'a pas le droit d'administration."
            </Avertissement>
            <p class="mt-4 text-sm text-encre-douce">
                "Se reconnecter n'y changera rien : la session est valide, c'est le droit "
                "qui manque. Il s'accorde dans " <code>"ONT_DROITS"</code>
                ", côté serveur, et demande un déploiement."
            </p>
        }
        .into_any(),
        RefusDuRegistre::Indisponible(pourquoi) => {
            view! { <Avertissement>"Le serveur n'a pas répondu : " {pourquoi}</Avertissement> }
                .into_any()
        }
    }
}

/// Un bandeau d'avertissement, comme ailleurs sur le site.
#[component]
fn Avertissement(children: Children) -> impl IntoView {
    view! {
        <p class="rounded-bloc bg-accentuation/12 px-4 py-3 text-accentuation">{children()}</p>
    }
}
