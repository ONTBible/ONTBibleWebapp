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
//! # Il écrit, depuis le 10 décembre 2026
//!
//! Le premier jet lisait seulement — décision de l'auteur, 9 décembre. Le
//! lendemain, il a décidé que l'app **et le site** accorderaient et
//! retireraient des droits, « avec un socle » : ce que `ONT_DROITS` déclare
//! est acquis, aucun écran ne le retire, et c'est ce qui empêche de s'enfermer
//! dehors. La route est ONTBibleApp #453.
//!
//! Six règles, validées par l'auteur pour l'app et reprises telles quelles :
//!
//! 1. par personne du registre, une ligne par droit connu ;
//! 2. un droit du socle est verrouillé — cadenas et « socle », jamais un
//!    interrupteur ;
//! 3. un droit hors socle est un interrupteur : activer envoie aussitôt,
//!    retirer demande confirmation ;
//! 4. « Ajouter une personne » : un champ, les droits, un bouton — un refus du
//!    serveur s'affiche sous le champ, avec sa phrase ;
//! 5. tout tient **dans cette vue** — l'ajout et le journal compris ; seule la
//!    confirmation d'un retrait est une alerte ;
//! 6. **aucun optimisme** : pendant une requête l'interrupteur est grisé, et
//!    l'état affiché est toujours celui que le serveur a rendu.
//!
//! Ce qu'il ne montre toujours pas — l'atelier, les identités — reste écrit
//! ici pour la même raison qu'avant : les dessiner vides promettrait ce qui
//! n'existe pas.

use leptos::prelude::*;

use crate::api::{registry, rights_journal, set_rights, RegistryRefusal};
use crate::domain::administration::{
    granted_with, held_but_not_offered, journal_author, right_label, rights_to_add, JournalEntry,
    RegistrySubject, KNOWN_RIGHTS,
};
use crate::interface::design::waiting::Loading;
use crate::interface::design::{Block, Header};
use crate::interface::head::Head;

/// L'écran d'administration.
#[component]
pub fn Administration() -> impl IntoView {
    // `new_blocking` : le serveur attend la réponse et rend la page entière.
    // En flux, le tableau partirait après `</html>` et n'existerait pas sans
    // JavaScript — pour une page dont tout le contenu est ce tableau.
    //
    // `version` is the only thing a change touches: every successful `PUT`
    // bumps it, and both lists are asked again. The screen never edits what it
    // shows — it shows what the server answered (rule 6).
    let version = RwSignal::new(0u32);
    let registry = Resource::new_blocking(move || version.get(), |_| async { registry().await });
    let journal =
        Resource::new_blocking(move || version.get(), |_| async { rights_journal().await });
    provide_context(Version(version));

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
    if let Some(response) = use_context::<leptos_axum::ResponseOptions>() {
        response.insert_header(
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
        // > `robots.txt` : c'est `valid_session()`.== Les deux autres
        // > décident seulement si on la trouve.
        //
        // `follow` et non `nofollow` : il n'y a rien à suivre d'ici, et
        // `nofollow` dirait quelque chose de faux sur des liens qui n'existent
        // pas.
        <Head
            title="Administration"
            description="Qui porte quel droit sur La Bible ONT."
            path="/admin"
            no_index=true
        />

        <Header />
        <Block page=true>
            <a
                href=crate::interface::lang::href("/fr")
                class="text-sm uppercase tracking-caps text-ink-soft no-underline hover:text-ink"
            >
                "← Retour"
            </a>

            <h1 class="mt-6">"Administration"</h1>
            <p class="mb-12 text-ink-soft">
                "Ce que le serveur sait des droits, au moment où cette page a été demandée."
            </p>

            <h2 class="mb-4">"Le registre des droits"</h2>

            // `Transition` and not `Suspense`: after a change the list is asked
            // again, and the old one stays on screen until the new one
            // arrives — no blank, no jump.
            <Transition fallback=|| view! { <Loading rows=5 /> }>
                {move || Suspend::new(async move {
                    match registry.await {
                        Ok(Ok(subjects)) => view! {
                            {subjects.is_empty().then(|| view! { <EmptyRegistry /> })}
                            <RegistryList subjects=subjects.clone() />
                            <AddSubject subjects=subjects />
                        }
                            .into_any(),
                        Ok(Err(refusal)) => view! { <Refusal refusal=refusal /> }.into_any(),
                        // Une erreur de transport — le serveur n'a pas pu
                        // répondre du tout. Distincte d'un refus, qui est une
                        // réponse.
                        Err(error) => {
                            view! {
                                <Warning>
                                    "Le serveur n'a pas pu répondre : " {error.to_string()}
                                </Warning>
                            }
                                .into_any()
                        }
                    }
                })}
            </Transition>

            <Transition fallback=|| view! { <Loading rows=3 /> }>
                {move || Suspend::new(async move {
                    // The registry names the authors (rule 9); without it, the
                    // journal still reads, by the first characters.
                    let subjects = match registry.await {
                        Ok(Ok(subjects)) => subjects,
                        _ => Vec::new(),
                    };
                    match journal.await {
                        Ok(Ok(entries)) => view! {
                            <h2 class="mt-16 mb-4">"Journal des changements"</h2>
                            <Journal entries=entries subjects=subjects />
                        }
                            .into_any(),
                        // The registry above already says why; saying it twice
                        // would make one refusal read as two.
                        Ok(Err(_)) | Err(_) => ().into_any(),
                    }
                })}
            </Transition>
        </Block>
    }
}

/// The refresh trigger, shared by every switch and by the add form.
#[derive(Clone, Copy)]
struct Version(RwSignal<u32>);

/// The registry, one card per subject.
///
/// **Cards and not a table**, like the app: a phone does not hold four
/// columns once the text grows with the reader's size setting — and the
/// author reads at large sizes.
#[component]
fn RegistryList(subjects: Vec<RegistrySubject>) -> impl IntoView {
    view! {
        <ul class="m-0 flex list-none flex-col gap-4 p-0">
            {subjects
                .into_iter()
                .map(|subject| view! { <SubjectCard subject=subject /> })
                .collect_view()}
        </ul>
        <p class="mt-6 text-sm text-ink-soft">
            "Un sujet qui ne désigne personne n'est pas une erreur de configuration visible : "
            "il entre dans le registre sans déclencher aucune alerte, et les journaux du "
            "serveur diront que tout va bien. Cette carte est le seul endroit où ça se voit."
        </p>
    }
}

#[component]
fn SubjectCard(subject: RegistrySubject) -> impl IntoView {
    let written = subject.as_written();
    let nature = if subject.nature == "nom" {
        "nom d'usage"
    } else {
        "identifiant"
    };
    // One request at a time per subject — the route sets a state, and two
    // switches in flight would start from the same state, the second erasing
    // the first. `pending` holds the right and the position asked for: the
    // switch shows that position, greyed, until the server answers.
    let pending = RwSignal::new(None::<(String, bool)>);
    let failure = RwSignal::new(None::<String>);
    let editable = subject
        .editable()
        .map(|(base, granted)| (base.to_vec(), granted.to_vec()));
    let written_for_rows = StoredValue::new(written.clone());
    let rights_text = if subject.rights.is_empty() {
        "aucun".to_string()
    } else {
        subject
            .rights
            .iter()
            .map(|k| right_label(k))
            .collect::<Vec<_>>()
            .join(", ")
    };

    view! {
        <li class="rounded-card border border-hairline bg-surface p-4">
            <p class="m-0 flex flex-wrap items-baseline gap-x-3">
                <code class="text-sm">{written.clone()}</code>
                <span class="text-sm text-ink-soft">{nature}</span>
            </p>
            {subject
                .current_name
                .clone()
                .map(|name| view! { <p class="m-0 mt-1 text-sm text-ink-soft">"aujourd'hui @" {name}</p> })}
            <p class="m-0 mt-1 text-sm">
                "Désigne un compte : " <Designated state=subject.designated />
            </p>
            {match editable {
                Some((base, granted)) => view! {
                    <ul class="m-0 mt-3 list-none p-0">
                        {KNOWN_RIGHTS
                            .iter()
                            .map(|(key, label)| {
                                let key = key.to_string();
                                let in_base = base.contains(&key);
                                let on = in_base || granted.contains(&key);
                                view! {
                                    <RightRow
                                        key=key
                                        label=label
                                        on=on
                                        in_base=in_base
                                        subject=written_for_rows.get_value()
                                        granted=granted.clone()
                                        pending=pending
                                        failure=failure
                                    />
                                }
                            })
                            .collect_view()}
                        {held_but_not_offered(&base, &granted)
                            .into_iter()
                            .map(|key| view! { <HeldRow in_base=base.contains(&key) key=key /> })
                            .collect_view()}
                    </ul>
                }
                    .into_any(),
                // Rule 8: the backend did not say what is base and what is
                // granted. « We do not know » is not « none » — no switch.
                None => view! {
                    <p class="m-0 mt-3 text-sm">"Droits : " {rights_text}</p>
                    <p class="m-0 mt-1 text-sm text-ink-soft">
                        "Le serveur n'a pas dit ce qui relève du socle : cette carte reste en lecture."
                    </p>
                }
                    .into_any(),
            }}
            {move || {
                failure
                    .get()
                    .map(|why| view! { <p role="alert" class="m-0 mt-2 text-sm text-emphasis">{why}</p> })
            }}
        </li>
    }
}

/// One right of one subject: locked when it comes from the base, a switch
/// otherwise.
#[component]
fn RightRow(
    key: String,
    label: &'static str,
    on: bool,
    in_base: bool,
    subject: String,
    granted: Vec<String>,
    pending: RwSignal<Option<(String, bool)>>,
    failure: RwSignal<Option<String>>,
) -> impl IntoView {
    let key_for_click = key.clone();
    let busy = move || pending.get().is_some();
    // The position shown: the one asked for while its request runs, the
    // server's otherwise (rule 5). A failure clears `pending`, and the switch
    // falls back to the server's position on its own.
    let key_shown = StoredValue::new(key.clone());
    let shown = move || match pending.get() {
        Some((k, asked)) if key_shown.with_value(|key| *key == k) => asked,
        _ => on,
    };
    let toggle = move |_| {
        if pending.get_untracked().is_some() {
            return;
        }
        let turning_on = !on;
        // Removing asks first (rule 3); adding asks nothing.
        if !turning_on && !confirm_removal(&key_for_click, &subject) {
            return;
        }
        let next = granted_with(&granted, &key_for_click, turning_on);
        let subject = subject.clone();
        let key = key_for_click.clone();
        pending.set(Some((key, turning_on)));
        failure.set(None);
        let version = use_context::<Version>();
        leptos::task::spawn_local(async move {
            let outcome = set_rights(subject, next).await;
            pending.set(None);
            match outcome {
                Ok(Ok(_)) => {
                    if let Some(Version(v)) = version {
                        v.update(|n| *n += 1);
                    }
                }
                Ok(Err(refusal)) => failure.set(Some(refusal_sentence(&refusal))),
                Err(error) => {
                    failure.set(Some(format!("Le serveur n'a pas pu répondre : {error}")))
                }
            }
        });
    };

    view! {
        <li class="flex items-center justify-between gap-4 border-t border-hairline/40 py-2.5 first:border-t-0">
            <span>{label}</span>
            {if in_base {
                // Rule 2: never a switch. The words say it; the padlock only
                // repeats it, and is hidden from a screen reader.
                view! {
                    <span class="flex items-center gap-2 text-sm text-ink-soft">
                        <span aria-hidden="true">"🔒"</span>
                        "socle"
                    </span>
                }
                    .into_any()
            } else {
                view! {
                    <button
                        type="button"
                        role="switch"
                        aria-checked=move || if shown() { "true" } else { "false" }
                        aria-label=label
                        aria-busy=move || busy().then_some("true")
                        disabled=busy
                        on:click=toggle
                        class="relative inline-flex h-7 w-12 shrink-0 items-center rounded-full border border-hairline transition-colors disabled:cursor-wait disabled:opacity-50"
                        class=("bg-gold", shown)
                        class=("bg-surface-raised", move || !shown())
                    >
                        <span
                            class="inline-block size-5 rounded-full bg-ink-strong shadow transition-transform motion-reduce:transition-none"
                            class=("translate-x-6", shown)
                            class=("translate-x-1", move || !shown())
                        />
                    </button>
                }
                    .into_any()
            }}
        </li>
    }
}

/// A right the account holds and the screen does not offer: named, never a
/// switch — what it cannot grant, it does not offer to take away either.
#[component]
fn HeldRow(key: String, in_base: bool) -> impl IntoView {
    view! {
        <li class="flex items-center justify-between gap-4 border-t border-hairline/40 py-2.5 first:border-t-0">
            <span>{right_label(&key).to_string()}</span>
            <span class="flex items-center gap-2 text-sm text-ink-soft">
                <span aria-hidden="true">"🔒"</span>
                {if in_base { "socle" } else { "accordé" }}
            </span>
        </li>
    }
}

/// « Retirer « atelier » à @x ? » — the one alert of the screen (rule 5).
///
/// The browser's own dialog: it is modal, it is read by every screen reader,
/// and it takes Échap — three things a drawn dialog would have to earn.
fn confirm_removal(key: &str, subject: &str) -> bool {
    #[cfg(feature = "hydrate")]
    {
        let question = format!(
            "Retirer « {} » à {subject} ?",
            crate::domain::administration::right_label(key)
        );
        web_sys::window()
            .and_then(|w| w.confirm_with_message(&question).ok())
            .unwrap_or(false)
    }
    #[cfg(not(feature = "hydrate"))]
    {
        let _ = (key, subject);
        false
    }
}

fn refusal_sentence(refusal: &RegistryRefusal) -> String {
    match refusal {
        RegistryRefusal::NoSession => {
            "La session a expiré : rouvrez-la, puis recommencez.".to_string()
        }
        RegistryRefusal::MissingRight => {
            "Ce compte n'a plus le droit d'administration.".to_string()
        }
        RegistryRefusal::Refused(why) => why.clone(),
        RegistryRefusal::Unavailable(why) => format!("Le serveur n'a pas répondu : {why}"),
    }
}

/// « Ajouter une personne » — a section of the same view (rule 5).
#[component]
fn AddSubject(subjects: Vec<RegistrySubject>) -> impl IntoView {
    let subjects = StoredValue::new(subjects);
    let typed = RwSignal::new(String::new());
    let chosen = RwSignal::new(Vec::<String>::new());
    let pending = RwSignal::new(false);
    let failure = RwSignal::new(None::<String>);
    let version = use_context::<Version>();

    let submit = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        if pending.get_untracked() {
            return;
        }
        let subject = typed.get_untracked().trim().to_string();
        if subject.is_empty() {
            failure.set(Some(
                "Indiquez un @nom d'usage ou un identifiant complet.".to_string(),
            ));
            return;
        }
        // Rule 7: someone already in the registry keeps what they hold — the
        // route sets a state, and sending only the chosen rights would take
        // the others away.
        let rights = subjects.with_value(|s| rights_to_add(s, &subject, &chosen.get_untracked()));
        pending.set(true);
        failure.set(None);
        leptos::task::spawn_local(async move {
            let outcome = set_rights(subject, rights).await;
            pending.set(false);
            match outcome {
                Ok(Ok(_)) => {
                    typed.set(String::new());
                    chosen.set(Vec::new());
                    if let Some(Version(v)) = version {
                        v.update(|n| *n += 1);
                    }
                }
                Ok(Err(refusal)) => failure.set(Some(refusal_sentence(&refusal))),
                Err(error) => {
                    failure.set(Some(format!("Le serveur n'a pas pu répondre : {error}")))
                }
            }
        });
    };

    view! {
        <h2 class="mt-16 mb-4">"Ajouter une personne"</h2>
        <form on:submit=submit class="rounded-card border border-hairline bg-surface p-4">
            <label class="block text-sm text-ink-soft" for="sujet-a-ajouter">
                "Nom d'usage (avec @) ou identifiant complet"
            </label>
            <input
                id="sujet-a-ajouter"
                type="text"
                autocapitalize="off"
                autocomplete="off"
                spellcheck="false"
                placeholder="@nom"
                class="mt-2 w-full rounded-block border border-hairline bg-night px-3 py-2 text-ink"
                prop:value=move || typed.get()
                on:input=move |e| typed.set(event_target_value(&e))
            />
            // Rule 4: the server's sentence, under the field it is about.
            {move || {
                failure
                    .get()
                    .map(|why| view! { <p role="alert" class="m-0 mt-2 text-sm text-emphasis">{why}</p> })
            }}
            <ul class="m-0 mt-4 list-none p-0">
                {KNOWN_RIGHTS
                    .iter()
                    .map(|(key, label)| {
                        let key = key.to_string();
                        let k = key.clone();
                        // `StoredValue` and `RwSignal` are `Copy`, so the closure is too, and
                        // it can serve the four attributes that read it.
                        let k = StoredValue::new(k);
                        let is_on = move || k.with_value(|k| chosen.get().contains(k));
                        view! {
                            <li class="flex items-center justify-between gap-4 py-2">
                                <span>{*label}</span>
                                <button
                                    type="button"
                                    role="switch"
                                    aria-label=*label
                                    aria-checked=move || if is_on() { "true" } else { "false" }
                                    on:click=move |_| {
                                        let key = key.clone();
                                        chosen.update(|c| {
                                            if c.contains(&key) {
                                                c.retain(|x| *x != key);
                                            } else {
                                                c.push(key);
                                            }
                                        })
                                    }
                                    class="relative inline-flex h-7 w-12 shrink-0 items-center rounded-full border border-hairline transition-colors"
                                    class=("bg-gold", is_on)
                                    class=("bg-surface-raised", move || !is_on())
                                >
                                    <span
                                        class="inline-block size-5 rounded-full bg-ink-strong shadow transition-transform motion-reduce:transition-none"
                                        class=("translate-x-6", is_on)
                                        class=("translate-x-1", move || !is_on())
                                    />
                                </button>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
            <button
                type="submit"
                disabled=move || pending.get()
                class="mt-4 rounded-full bg-brand-ink px-6 py-2.5 text-on-brand-accent disabled:cursor-wait disabled:opacity-50"
            >
                "Ajouter"
            </button>
        </form>
    }
}

/// The journal, newest first, in the same view (rule 5).
#[component]
fn Journal(entries: Vec<JournalEntry>, subjects: Vec<RegistrySubject>) -> impl IntoView {
    if entries.is_empty() {
        return view! { <p class="text-ink-soft">"Aucun changement n'a encore été fait depuis un écran."</p> }
            .into_any();
    }
    let list = |rights: &[String]| {
        if rights.is_empty() {
            "aucun".to_string()
        } else {
            rights
                .iter()
                .map(|k| right_label(k))
                .collect::<Vec<_>>()
                .join(", ")
        }
    };
    view! {
        <ol class="m-0 list-none p-0 tabular-nums">
            {entries
                .into_iter()
                .map(|e| {
                    let subject = if e.nature == "nom" { format!("@{}", e.subject) } else { e.subject.clone() };
                    // `2026-12-10T16:00:00Z` → `2026-12-10 16:00 UTC`: the
                    // backend writes UTC, and an hour without its zone is not
                    // an hour.
                    let when = e.when.get(..16).map(|w| format!("{} UTC", w.replace('T', " "))).unwrap_or(e.when.clone());
                    let by = journal_author(&e.by, &subjects);
                    view! {
                        <li class="border-t border-hairline/40 py-3 first:border-t-0">
                            <p class="m-0 text-sm text-ink-soft">{when} " · par " <code>{by}</code></p>
                            <p class="m-0 mt-1">
                                <code class="text-sm">{subject}</code> " : " {list(&e.before)} " → " {list(&e.after)}
                            </p>
                        </li>
                    }
                })
                .collect_view()}
        </ol>
    }
    .into_any()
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
fn Designated(state: Option<bool>) -> impl IntoView {
    match state {
        Some(true) => view! { <span class="text-sm text-accent">"oui"</span> }.into_any(),
        Some(false) => view! {
            <span class="text-sm text-emphasis">"non — personne ne le porte"</span>
        }
        .into_any(),
        None => view! {
            <span class="text-sm text-ink-soft">"non vérifié"</span>
        }
        .into_any(),
    }
}

/// Le registre est vide — l'état de tout déploiement non configuré.
#[component]
fn EmptyRegistry() -> impl IntoView {
    view! {
        <Warning>
            "Le registre est vide : " <code>"ONT_DROITS"</code>
            " ne porte aucune déclaration sur ce déploiement."
        </Warning>
        <p class="mt-4 text-sm text-ink-soft">
            "Ce n'est pas une panne. C'est l'état par défaut, et il est voulu : un compte "
            "absent du registre n'a aucun droit, donc une configuration oubliée ferme un "
            "accès au lieu d'en ouvrir un."
        </p>
    }
}

/// Ce que le serveur a refusé, et ce qu'il faut en faire.
#[component]
fn Refusal(refusal: RegistryRefusal) -> impl IntoView {
    match refusal {
        RegistryRefusal::NoSession => view! {
            <Warning>"Il faut un compte ouvert pour voir cette page."</Warning>
            <p class="mt-4 text-sm text-ink-soft">
                // Par `paths`, jamais en dur : une garde du depot le releve,
                // et elle a raison — une adresse ecrite a la main survit au
                // jour ou l'arbre change de nom.
                <a
                    href=crate::interface::lang::href(&crate::domain::paths::account(crate::domain::reading::Tree::Webapp))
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
        RegistryRefusal::MissingRight => view! {
            <Warning>
                "Ce compte n'a pas le droit d'administration."
            </Warning>
            <p class="mt-4 text-sm text-ink-soft">
                "Se reconnecter n'y changera rien : la session est valide, c'est le droit "
                "qui manque. Il s'accorde dans " <code>"ONT_DROITS"</code>
                ", côté serveur, et demande un déploiement."
            </p>
        }
        .into_any(),
        RegistryRefusal::Unavailable(reason) => {
            view! { <Warning>"Le serveur n'a pas répondu : " {reason}</Warning> }.into_any()
        }
        RegistryRefusal::Refused(reason) => view! { <Warning>{reason}</Warning> }.into_any(),
    }
}

/// Un bandeau d'avertissement, comme ailleurs sur le site.
#[component]
fn Warning(children: Children) -> impl IntoView {
    view! {
        <p class="rounded-block bg-emphasis/12 px-4 py-3 text-emphasis">{children()}</p>
    }
}
