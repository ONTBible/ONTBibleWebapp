//! **The addresses a sheet writes over a page, kept from the router.**
//!
//! Not to be confused with `history`, next door, which counts the site's
//! screens behind the current one.
//!
//! ## Why a gate
//!
//! The account sheet writes its state into the address bar — `/account`,
//! `/account/profile` — over whatever page is behind it: a chapter, the
//! lexicon. It does so with `history.pushState`, which notifies no one, so the
//! router keeps believing it is on the chapter, and the chapter stays.
//!
//! Coming back is another matter. Back fires `popstate`, and the router listens
//! to it: landing on `/account` from `/account/profile`, it would mount the
//! account route — and the chapter behind the sheet would become the Bible.
//!
//! So a listener is installed **before the router's** — in `hydrate()`, before
//! `hydrate_body` — and listeners on one target run in the order they were
//! added. When the address lands inside the scope of a mounted sheet, it stops
//! the event there (`stopImmediatePropagation`) and hands the address to that
//! sheet. Every other `popstate` goes through untouched.
//!
//! ## The marker on each entry
//!
//! Every entry a sheet writes carries `{ ontSheet: depth, ontSheetOver: bool }`:
//! how many of its entries lead up to this one, and whether a page of the site
//! lies beneath the first. Closing reads it — `history.go(-depth)` when there
//! is a page beneath, a replacing navigation when the reader arrived straight
//! on the sheet's address. The marker survives a reload, which a counter in
//! memory would not.

/// Whether `path` is `root` or one of its sub-addresses.
///
/// A prefix alone would be wrong: `/fr/webapp/accounts` starts with
/// `/fr/webapp/account` and is not one of its addresses.
pub fn within(path: &str, root: &str) -> bool {
    let path = path.trim_end_matches('/');
    let root = root.trim_end_matches('/');
    path == root
        || path
            .strip_prefix(root)
            .is_some_and(|rest| rest.starts_with('/'))
}

#[cfg(feature = "hydrate")]
pub use browser::*;

#[cfg(feature = "hydrate")]
mod browser {
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;

    use wasm_bindgen::closure::Closure;
    use wasm_bindgen::{JsCast, JsValue};

    struct Scope {
        id: u64,
        root: String,
        on_pop: Rc<dyn Fn(String)>,
    }

    thread_local! {
        static SCOPES: RefCell<Vec<Scope>> = const { RefCell::new(Vec::new()) };
        static NEXT_ID: Cell<u64> = const { Cell::new(0) };
    }

    const DEPTH: &str = "ontSheet";
    const OVER: &str = "ontSheetOver";

    /// **To call before the router exists** — that is the whole point.
    pub fn install() {
        let Some(window) = web_sys::window() else {
            return;
        };
        let gate = Closure::<dyn FnMut(web_sys::Event)>::new(move |event: web_sys::Event| {
            let Some(path) = current_path() else {
                return;
            };
            // The innermost sheet wins, should two ever be nested.
            let handler = SCOPES.with_borrow(|scopes| {
                scopes
                    .iter()
                    .rev()
                    .find(|scope| super::within(&path, &scope.root))
                    .map(|scope| scope.on_pop.clone())
            });
            if let Some(handler) = handler {
                event.stop_immediate_propagation();
                handler(path);
            }
        });
        let _ = window.add_event_listener_with_callback("popstate", gate.as_ref().unchecked_ref());
        gate.forget();
    }

    /// A sheet that owns the addresses under `root`, for as long as it is
    /// mounted. Returns what `unregister` takes back.
    pub fn register(root: String, on_pop: Rc<dyn Fn(String)>) -> u64 {
        let id = NEXT_ID.with(|next| {
            let id = next.get();
            next.set(id + 1);
            id
        });
        SCOPES.with_borrow_mut(|scopes| scopes.push(Scope { id, root, on_pop }));
        id
    }

    pub fn unregister(id: u64) {
        SCOPES.with_borrow_mut(|scopes| scopes.retain(|scope| scope.id != id));
    }

    pub fn current_path() -> Option<String> {
        web_sys::window()?.location().pathname().ok()
    }

    fn history() -> Option<web_sys::History> {
        web_sys::window()?.history().ok()
    }

    /// The current entry's marker: `(depth, over a page)`.
    pub fn marker() -> Option<(u32, bool)> {
        let state = history()?.state().ok()?;
        if !state.is_object() {
            return None;
        }
        let depth = js_sys::Reflect::get(&state, &JsValue::from_str(DEPTH))
            .ok()?
            .as_f64()?;
        let over = js_sys::Reflect::get(&state, &JsValue::from_str(OVER))
            .ok()
            .and_then(|value| value.as_bool())
            .unwrap_or(false);
        Some((depth as u32, over))
    }

    /// The marker, added to whatever the entry already carries — the router
    /// may have put its own state there, and it is not ours to drop.
    fn state(base: Option<JsValue>, depth: u32, over: bool) -> JsValue {
        let object = js_sys::Object::new();
        if let Some(base) = base.filter(JsValue::is_object) {
            let _ = js_sys::Object::assign(&object, base.unchecked_ref());
        }
        let _ = js_sys::Reflect::set(
            &object,
            &JsValue::from_str(DEPTH),
            &JsValue::from_f64(depth as f64),
        );
        let _ = js_sys::Reflect::set(&object, &JsValue::from_str(OVER), &JsValue::from_bool(over));
        object.into()
    }

    /// A new entry, which the router will never hear of. Without an address,
    /// it repeats the current one — the term sheet's case: the entry exists
    /// only so that Back has something to take away.
    pub fn push(url: Option<&str>, depth: u32, over: bool) {
        if let Some(history) = history() {
            let _ = history.push_state_with_url(&state(None, depth, over), "", url);
        }
    }

    /// The current entry, marked in place — and re-addressed when `url` is
    /// given.
    pub fn mark(url: Option<&str>, depth: u32, over: bool) {
        if let Some(history) = history() {
            let base = history.state().ok();
            let _ = history.replace_state_with_url(&state(base, depth, over), "", url);
        }
    }

    pub fn go(delta: i32) {
        if let Some(history) = history() {
            let _ = history.go_with_delta(delta);
        }
    }

    /// **One screen up**, the way the app's ‹ does it.
    ///
    /// When the screen below is an entry of ours, Back is the way: the gate
    /// hands its address to the sheet, and the browser's own Back button and
    /// this ‹ stay one gesture. When it is not — the reader arrived straight on
    /// `/account/profile` — there is no entry to go back to, and going back
    /// would leave the site: the entry is re-addressed in place instead.
    pub fn go_up(parent: &str, then: impl FnOnce(String)) {
        match marker() {
            Some((depth, _)) if depth >= 2 => go(-1),
            other => {
                mark(Some(parent), 1, other.is_some_and(|(_, over)| over));
                then(parent.to_string());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::within;

    #[test]
    fn a_scope_holds_its_root_and_its_sub_addresses_only() {
        let root = "/fr/webapp/account";
        assert!(within(root, root));
        assert!(within("/fr/webapp/account/", root));
        assert!(within("/fr/webapp/account/profile", root));
        assert!(within("/fr/webapp/account/profile/", root));
        assert!(
            !within("/fr/webapp/accounts", root),
            "a prefix is not a scope"
        );
        assert!(!within("/fr/webapp/bible", root));
        assert!(!within("/fr/webapp", root));
        assert!(!within("/fr/reader/account", root));
    }
}
