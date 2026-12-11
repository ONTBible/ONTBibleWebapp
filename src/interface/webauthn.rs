//! Les cérémonies WebAuthn, côté navigateur — la seule part des passkeys qui
//! s'exécute chez le lecteur.
//!
//! Le navigateur reçoit les options du backend **en JSON**, telles quelles, et
//! lui rend la réponse de l'authentificateur en JSON aussi : c'est la forme que
//! `PublicKeyCredential.parseCreationOptionsFromJSON` lit et que `toJSON()`
//! écrit. Le site ne déchiffre rien entre les deux, et ne vérifie rien : seul
//! le backend vérifie.
//!
//! La clé privée ne quitte jamais l'appareil ; ce module ne fait que lui
//! demander de signer.

/// Ce que la page dit quand une cérémonie n'aboutit pas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ceremony {
    /// Le navigateur ne sait pas faire de passkeys — ou pas sous cette forme.
    Unsupported,
    /// Le lecteur a fermé la fenêtre, ou l'appareil a refusé.
    Cancelled,
}

#[cfg(feature = "hydrate")]
mod browser {
    use super::Ceremony;
    use js_sys::{Function, Object, Reflect, JSON};
    use wasm_bindgen::{JsCast, JsValue};
    use wasm_bindgen_futures::JsFuture;

    fn public_key_credential() -> Option<JsValue> {
        let global = js_sys::global();
        Reflect::get(&global, &JsValue::from_str("PublicKeyCredential"))
            .ok()
            .filter(|v| !v.is_undefined())
    }

    fn static_fn(name: &str) -> Option<Function> {
        let class = public_key_credential()?;
        Reflect::get(&class, &JsValue::from_str(name))
            .ok()?
            .dyn_into::<Function>()
            .ok()
    }

    /// Le navigateur lit-il les options en JSON ? Safari 18.4, Chrome 129,
    /// Firefox 119 et au-delà.
    pub fn supported() -> bool {
        static_fn("parseCreationOptionsFromJSON").is_some()
            && static_fn("parseRequestOptionsFromJSON").is_some()
    }

    async fn ceremony(parse: &str, method: &str, options_json: &str) -> Result<String, Ceremony> {
        let parse = static_fn(parse).ok_or(Ceremony::Unsupported)?;
        let options = JSON::parse(options_json).map_err(|_| Ceremony::Unsupported)?;
        let public_key = parse
            .call1(&JsValue::NULL, &options)
            .map_err(|_| Ceremony::Unsupported)?;

        let request = Object::new();
        Reflect::set(&request, &JsValue::from_str("publicKey"), &public_key)
            .map_err(|_| Ceremony::Unsupported)?;

        let credentials = Reflect::get(
            &web_sys::window().ok_or(Ceremony::Unsupported)?.navigator(),
            &JsValue::from_str("credentials"),
        )
        .map_err(|_| Ceremony::Unsupported)?;
        let call = Reflect::get(&credentials, &JsValue::from_str(method))
            .ok()
            .and_then(|f| f.dyn_into::<Function>().ok())
            .ok_or(Ceremony::Unsupported)?;
        let promise = call
            .call1(&credentials, &request)
            .map_err(|_| Ceremony::Cancelled)?
            .dyn_into::<js_sys::Promise>()
            .map_err(|_| Ceremony::Unsupported)?;

        // Le lecteur ferme la fenêtre, touche « Annuler », ou l'appareil n'a
        // aucune passkey de ce site : la promesse est rejetée.
        let credential = JsFuture::from(promise)
            .await
            .map_err(|_| Ceremony::Cancelled)?;
        let to_json = Reflect::get(&credential, &JsValue::from_str("toJSON"))
            .ok()
            .and_then(|f| f.dyn_into::<Function>().ok())
            .ok_or(Ceremony::Unsupported)?;
        let serialized = to_json
            .call0(&credential)
            .map_err(|_| Ceremony::Unsupported)?;
        JSON::stringify(&serialized)
            .map(String::from)
            .map_err(|_| Ceremony::Unsupported)
    }

    pub async fn create(options_json: &str) -> Result<String, Ceremony> {
        ceremony("parseCreationOptionsFromJSON", "create", options_json).await
    }

    pub async fn get(options_json: &str) -> Result<String, Ceremony> {
        ceremony("parseRequestOptionsFromJSON", "get", options_json).await
    }

    /// Envoie la réponse de l'authentificateur à `/fr/compte/passkey`, qui pose
    /// la session, et rend le statut. En JSON, et depuis la page : le
    /// navigateur pose l'origine, que la route exige.
    pub async fn sign_in_with(credential: &str) -> Result<u16, Ceremony> {
        let window = web_sys::window().ok_or(Ceremony::Unsupported)?;
        let headers = Object::new();
        Reflect::set(
            &headers,
            &JsValue::from_str("content-type"),
            &JsValue::from_str("application/json"),
        )
        .map_err(|_| Ceremony::Unsupported)?;
        let init = Object::new();
        for (key, value) in [
            ("method", JsValue::from_str("POST")),
            ("credentials", JsValue::from_str("same-origin")),
            ("body", JsValue::from_str(credential)),
            ("headers", headers.into()),
        ] {
            Reflect::set(&init, &JsValue::from_str(key), &value)
                .map_err(|_| Ceremony::Unsupported)?;
        }
        let fetch = Reflect::get(&window, &JsValue::from_str("fetch"))
            .ok()
            .and_then(|f| f.dyn_into::<Function>().ok())
            .ok_or(Ceremony::Unsupported)?;
        let promise = fetch
            .call2(&window, &JsValue::from_str("/fr/compte/passkey"), &init)
            .map_err(|_| Ceremony::Cancelled)?
            .dyn_into::<js_sys::Promise>()
            .map_err(|_| Ceremony::Unsupported)?;
        let response = JsFuture::from(promise)
            .await
            .map_err(|_| Ceremony::Cancelled)?;
        Reflect::get(&response, &JsValue::from_str("status"))
            .ok()
            .and_then(|s| s.as_f64())
            .map(|s| s as u16)
            .ok_or(Ceremony::Unsupported)
    }
}

#[cfg(feature = "hydrate")]
pub use browser::{create, get, sign_in_with, supported};

/// Côté serveur, aucune passkey : le bouton ne se rend qu'après l'hydratation.
#[cfg(not(feature = "hydrate"))]
pub fn supported() -> bool {
    false
}
