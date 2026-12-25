//! Les passkeys dans « Vous » — se connecter, ajouter, retirer.
//!
//! Décision de Gloire du 11 décembre 2026 : une passkey **s'ajoute** à un
//! compte ouvert par Apple, Google ou GitHub, et ne crée jamais un compte
//! seule. Elle vaut sur le site comme dans l'app — la même, synchronisée par le
//! trousseau, parce qu'elle est liée au domaine `ontbible.com`.
//!
//! Les deux composants ne se rendent **qu'après l'hydratation**, et seulement si
//! le navigateur sait faire des passkeys : le serveur ne peut pas le savoir, et
//! un bouton qui ne ferait rien serait une promesse non tenue.

use leptos::prelude::*;

#[cfg(feature = "hydrate")]
use crate::api::PasskeyRefusal;
use crate::api::PasskeyRow;
use crate::domain::account::Provider;
use crate::interface::design::{Group, SectionFooter, SectionHeader};

// Les messages ne s'affichent qu'après une cérémonie, donc dans le navigateur :
// côté serveur, ils seraient du code mort.
#[cfg(feature = "hydrate")]
const CANCELLED: &str = "Connexion annulée.";
#[cfg(feature = "hydrate")]
const UNSUPPORTED: &str = "Ce navigateur ne sait pas encore se servir des passkeys.";
#[cfg(feature = "hydrate")]
const REFUSED: &str = "Cette passkey n'est pas reconnue — elle a peut-être été retirée du compte.";
#[cfg(feature = "hydrate")]
const UNAVAILABLE: &str = "Le service ne répond pas. Réessayez dans un instant.";

/// Le navigateur sait-il faire des passkeys ? Faux au serveur, puis mesuré.
fn browser_supports_passkeys() -> RwSignal<bool> {
    let supported = RwSignal::new(false);
    Effect::new(move |_| supported.set(crate::interface::webauthn::supported()));
    supported
}

/// « Se connecter avec une passkey », sous les fournisseurs.
#[component]
pub fn PasskeySignIn() -> impl IntoView {
    let supported = browser_supports_passkeys();
    let message = RwSignal::new(None::<&'static str>);
    let busy = RwSignal::new(false);

    let sign_in = move |_| {
        #[cfg(feature = "hydrate")]
        leptos::task::spawn_local(async move {
            use crate::interface::webauthn::{get, sign_in_with, Ceremony};
            busy.set(true);
            message.set(None);
            let outcome: Result<(), &'static str> = async {
                let options = crate::api::passkey_sign_in_options()
                    .await
                    .map_err(|_| UNAVAILABLE)?
                    .map_err(|_| UNAVAILABLE)?;
                let credential = get(&options).await.map_err(|c| match c {
                    Ceremony::Unsupported => UNSUPPORTED,
                    Ceremony::Cancelled => CANCELLED,
                })?;
                match sign_in_with(&credential).await {
                    Ok(204) => Ok(()),
                    Ok(401) => Err(REFUSED),
                    _ => Err(UNAVAILABLE),
                }
            }
            .await;
            busy.set(false);
            match outcome {
                // La session est dans un cookie que seul le serveur lit : on
                // recharge pour qu'il rende la page du compte ouvert.
                Ok(()) => {
                    let _ = window().location().reload();
                }
                Err(text) => message.set(Some(text)),
            }
        });
    };

    move || {
        supported.get().then(|| {
            view! {
                <button
                    type="button"
                    on:click=sign_in
                    disabled=move || busy.get()
                    class="pressed hover-lift flex items-center justify-center gap-3 rounded-full border border-accent/60 px-6 py-3 text-center text-accent disabled:opacity-60"
                >
                    {crate::interface::lang::t("Se connecter avec une passkey")}
                </button>
                {move || {
                    message
                        .get()
                        .map(|text| {
                            view! {
                                <p role="alert" class="m-0 text-center text-sm text-emphasis">
                                    {text}
                                </p>
                            }
                        })
                }}
            }
        })
    }
}

/// « Passkeys » — celles du compte ouvert, et de quoi en ajouter ou en retirer.
#[component]
pub fn PasskeysSection() -> impl IntoView {
    let supported = browser_supports_passkeys();
    let list = Resource::new(|| (), |_| async { crate::api::my_passkeys().await });
    let message = RwSignal::new(None::<&'static str>);
    let sign_in_again = RwSignal::new(false);
    let busy = RwSignal::new(false);
    // Retirer se fait en deux gestes : l'identifiant attend sa confirmation.
    let pending = RwSignal::new(None::<String>);

    let add = move |_| {
        #[cfg(feature = "hydrate")]
        leptos::task::spawn_local(async move {
            use crate::interface::webauthn::{create, Ceremony};
            busy.set(true);
            message.set(None);
            let outcome: Result<(), Option<&'static str>> = async {
                let options = match crate::api::passkey_add_options().await {
                    Ok(Ok(options)) => options,
                    Ok(Err(PasskeyRefusal::SignInAgain)) => {
                        sign_in_again.set(true);
                        return Err(None);
                    }
                    _ => return Err(Some(UNAVAILABLE)),
                };
                let credential = create(&options).await.map_err(|c| {
                    Some(match c {
                        Ceremony::Unsupported => UNSUPPORTED,
                        Ceremony::Cancelled => "Ajout annulé.",
                    })
                })?;
                match crate::api::passkey_add(credential).await {
                    Ok(Ok(())) => Ok(()),
                    Ok(Err(PasskeyRefusal::SignInAgain)) => {
                        sign_in_again.set(true);
                        Err(None)
                    }
                    Ok(Err(PasskeyRefusal::Refused)) => Err(Some(
                        "Cette passkey n'a pas pu être ajoutée — elle l'est peut-être déjà.",
                    )),
                    _ => Err(Some(UNAVAILABLE)),
                }
            }
            .await;
            busy.set(false);
            match outcome {
                Ok(()) => {
                    sign_in_again.set(false);
                    message.set(Some("Passkey ajoutée."));
                    list.refetch();
                }
                Err(text) => message.set(text),
            }
        });
    };

    let remove = move |id: String| {
        #[cfg(feature = "hydrate")]
        leptos::task::spawn_local(async move {
            busy.set(true);
            let removed = matches!(crate::api::passkey_remove(id).await, Ok(Ok(())));
            busy.set(false);
            pending.set(None);
            if removed {
                message.set(Some("Passkey retirée."));
                list.refetch();
            } else {
                message.set(Some(UNAVAILABLE));
            }
        });
        #[cfg(not(feature = "hydrate"))]
        let _ = id;
    };

    let providers: Vec<Provider> = Provider::all()
        .into_iter()
        .filter(|f| crate::interface::public_account::available(*f))
        .collect();

    view! {
        <SectionHeader subdued=true>{crate::interface::lang::t("Passkeys")}</SectionHeader>
        <Group>
            <Transition fallback=|| ()>
                {move || Suspend::new(async move {
                    let rows: Vec<PasskeyRow> = list.await.ok().and_then(Result::ok).unwrap_or_default();
                    rows.into_iter()
                        .map(|row| {
                            let id = row.id.clone();
                            let confirm_id = row.id.clone();
                            let used = row
                                .used
                                .map(|u| format!(" · utilisée le {u}"))
                                .unwrap_or_default();
                            view! {
                                <li class="hover-lift ps-4">
                                    <div class="hairline flex items-center gap-3 border-b border-hairline/50 py-2.5 pe-4">
                                        <div class="min-w-0 flex-1">
                                            <div class="row-title text-ink">{row.name}</div>
                                            <div class="row-subtitle text-sm text-ink-soft">
                                                "Ajoutée le " {row.added} {used}
                                            </div>
                                        </div>
                                        {move || {
                                            if pending.get().as_deref() == Some(id.as_str()) {
                                                let confirm_id = confirm_id.clone();
                                                view! {
                                                    <button
                                                        type="button"
                                                        disabled=move || busy.get()
                                                        on:click=move |_| remove(confirm_id.clone())
                                                        class="pressed shrink-0 text-[var(--ont-danger)]"
                                                    >
                                                        {crate::interface::lang::t("Retirer définitivement")}
                                                    </button>
                                                    <button
                                                        type="button"
                                                        on:click=move |_| pending.set(None)
                                                        class="pressed shrink-0 text-ink-soft"
                                                    >
                                                        {crate::interface::lang::t("Annuler")}
                                                    </button>
                                                }
                                                    .into_any()
                                            } else {
                                                let id = id.clone();
                                                view! {
                                                    <button
                                                        type="button"
                                                        on:click=move |_| pending.set(Some(id.clone()))
                                                        class="pressed shrink-0 text-accent"
                                                    >
                                                        {crate::interface::lang::t("Retirer")}
                                                    </button>
                                                }
                                                    .into_any()
                                            }
                                        }}
                                    </div>
                                </li>
                            }
                        })
                        .collect_view()
                })}
            </Transition>
            {move || {
                supported
                    .get()
                    .then(|| {
                        view! {
                            <li class="hover-lift ps-4">
                                <button
                                    type="button"
                                    on:click=add
                                    disabled=move || busy.get()
                                    class="pressed--row flex w-full items-center py-2.5 pe-4 text-start text-accent disabled:opacity-60"
                                >
                                    {crate::interface::lang::t("Ajouter une passkey")}
                                </button>
                            </li>
                        }
                    })
            }}
        </Group>
        <SectionFooter>
            {move || {
                message
                    .get()
                    .map(|text| view! { <span role="status" class="mb-2 block text-ink">{text}</span> })
            }}
            {move || {
                sign_in_again
                    .get()
                    .then(|| {
                        let providers = providers.clone();
                        view! {
                            <span role="alert" class="mb-2 block text-emphasis">
                                {crate::interface::lang::t("Pour ajouter une passkey, reconnectez-vous d'abord — la connexion doit dater de moins de dix minutes. Puis touchez « Ajouter » à nouveau.")}
                            </span>
                            <span class="mb-2 flex flex-wrap gap-x-4 gap-y-1">
                                {providers
                                    .into_iter()
                                    .map(|f| {
                                        view! {
                                            <a rel="external" href=format!("/fr/compte/aller/{}?lang={}", f.key(), crate::interface::lang::current_lang().prefix())>
                                                "Avec " {f.name()}
                                            </a>
                                        }
                                    })
                                    .collect_view()}
                            </span>
                        }
                    })
            }}
            {crate::interface::lang::t("Une passkey vous connecte d'un regard ou d'un doigt — Face ID, Touch ID, ou le code de l'appareil —, sur ce site comme dans l'app. Elle s'ajoute au compte ouvert par Apple, Google ou GitHub, qui reste votre secours si vous la perdez.")}
        </SectionFooter>
    }
}
