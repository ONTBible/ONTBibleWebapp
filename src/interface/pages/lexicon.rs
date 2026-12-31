use std::collections::BTreeMap;
use std::ops::Range;
use std::time::Duration;

use leptos::prelude::*;
use leptos_router::hooks::{use_navigate, use_query_map};
use leptos_router::location::Url;
use leptos_router::NavigateOptions;

use crate::api::{lexicon, LexiconSliceDto, SummaryDto};
use crate::domain::lexicon::{LanguageChoice, LexiconQuery, Scope, Start};
use crate::domain::register::index_letter;
use crate::interface::design::term_sheet::{open_over, provide_open_term, TermSheet};
use crate::interface::design::verse::composer;
use crate::interface::design::{
    extent, provide_preferences, transcribed, Group, LetterRail, LexiconFilter, PronunciationCard,
    ReadingPage, Row, SectionHeader, Unreadable,
};
use crate::interface::head::Head;
use crate::interface::lang::{href, t, t_with};

/// `/fr/lexicon` — every word and every name that has an entry.
///
/// ## The list is read slice by slice
///
/// Nearly nine thousand entries since the Greek lexicon (ONTBibleApp#1063):
/// drawn whole, the page would weigh several megabytes. The server sends a few
/// screens, the browser asks for the next ones as they come near, and the
/// reader sees the app's continuous list.
///
/// ## The address says what is shown
///
/// `?show=verbs&language=greek&letter=K` — the server draws that page, with or
/// without JavaScript, and a link to it opens on the same list.
///
/// ## An entry opens over the list
///
/// As in the app, and it matters more than it did: someone who has gone down to
/// `K` must find `K` again when the entry closes.
#[component]
pub fn Lexicon() -> impl IntoView {
    let parameters = use_query_map();
    let asked = Memo::new(move |_| {
        let parameters = parameters.read();
        let get = |name: &str| parameters.get(name).unwrap_or_default();
        read_query(
            &get("show"),
            &get("language"),
            &get("q"),
            &get("letter"),
            &get("from"),
        )
    });

    // The list on screen. It runs ahead of the address while the filter's sheet
    // is open, and follows it when Back or a link changes it.
    let query = RwSignal::new(asked.get_untracked());
    // What this page last wrote in the address: moving inside the list writes
    // it too, and must not have the list drawn again.
    let written = StoredValue::new(asked.get_untracked());
    Effect::new(move |_| {
        let asked = asked.get();
        if written.with_value(|written| *written != asked) {
            written.set_value(asked.clone());
            query.set(asked);
        }
    });
    let navigate = use_navigate();
    let write_address = Callback::new(move |shown: LexiconQuery| {
        written.set_value(shown.clone());
        navigate(
            &href(&address(&shown)),
            NavigateOptions {
                replace: true,
                scroll: false,
                ..Default::default()
            },
        );
    });
    let filter_closed = Callback::new(move |()| {
        let shown = query.get_untracked();
        if !written.with_value(|written| written.same_list(&shown)) {
            write_address.run(shown);
        }
    });

    let slice = Resource::new_blocking(move || query.get(), lexicon);
    // The entry reads the reader's settings, and opens over the list.
    let _preferences = provide_preferences();
    provide_open_term();

    view! {
        <Head
            title=t("Lexique hébreu, araméen et grec")
            description=t("Les mots et les noms propres de La Bible ONT, en hébreu, en araméen et en grec — ce qu'ils portent, et où le texte les emploie.")
            path=list_path()
        />

        <ReadingPage list=true title=t("Lexique")>
            <SearchField query write_address />
            // **Avant la première fiche, et c'est tout son propos.** La
            // translittération donne les lettres, pas les sons — et rien dans
            // sa graphie n'avertit quand on se trompe. Lue après coup, cette
            // feuille ne répare rien.
            <PronunciationCard />
            <LexiconFilter query on_closed=filter_closed />
            // `Transition`: the list on screen stays until the next one is there.
            <Transition fallback=|| ()>
                {move || Suspend::new(async move {
                    match slice.await {
                        Ok(slice) => {
                            view! { <EntryList slice query write_address /> }.into_any()
                        }
                        Err(_) => view! { <Unreadable /> }.into_any(),
                    }
                })}
            </Transition>
            <TermSheet />
        </ReadingPage>
    }
}

fn list_path() -> String {
    crate::domain::paths::lexicon(crate::interface::tree::current_tree())
}

fn read_query(show: &str, language: &str, search: &str, letter: &str, from: &str) -> LexiconQuery {
    LexiconQuery {
        scope: Scope::from_key(show),
        language: LanguageChoice::from_key(language),
        search: search.to_owned(),
        start: match (letter.chars().next(), from.parse()) {
            (Some(letter), _) => Start::Letter(letter),
            (None, Ok(rank)) => Start::Rank(rank),
            (None, Err(_)) => Start::default(),
        },
    }
}

/// The address of a list: only what differs from the whole lexicon.
fn address(query: &LexiconQuery) -> String {
    let mut parameters = Vec::new();
    if query.scope != Scope::default() {
        parameters.push(format!("show={}", query.scope.key()));
    }
    if query.language != LanguageChoice::default() {
        parameters.push(format!("language={}", query.language.key()));
    }
    if !query.search.trim().is_empty() {
        parameters.push(format!("q={}", Url::escape(query.search.trim())));
    }
    match query.start {
        Start::Letter(letter) => {
            parameters.push(format!("letter={}", Url::escape(&letter.to_string())))
        }
        Start::Rank(0) => {}
        Start::Rank(rank) => parameters.push(format!("from={rank}")),
    }
    if parameters.is_empty() {
        list_path()
    } else {
        format!("{}?{}", list_path(), parameters.join("&"))
    }
}

/// How long the reader must stop typing before the list is asked for again.
const TYPING_PAUSE: Duration = Duration::from_millis(220);

/// The app's `.searchable`: it filters this list, in place. A real form, so
/// that it also works without JavaScript.
#[component]
fn SearchField(
    query: RwSignal<LexiconQuery>,
    write_address: Callback<LexiconQuery>,
) -> impl IntoView {
    let shown = query.get_untracked();
    let typed = StoredValue::new(shown.search.clone());
    let apply = move |text: String| {
        typed.set_value(text.clone());
        set_timeout(
            move || {
                // Only the last keystroke asks.
                if typed.try_with_value(|last| *last == text) != Some(true)
                    || query.with_untracked(|query| query.search == text)
                {
                    return;
                }
                query.update(|query| {
                    query.search = text;
                    query.start = Start::default();
                });
                write_address.run(query.get_untracked());
            },
            TYPING_PAUSE,
        );
    };

    view! {
        <form
            method="get"
            action=href(&list_path())
            role="search"
            class="mb-5"
            on:submit=|event| event.prevent_default()
        >
            {(shown.scope != Scope::default())
                .then(|| view! { <input type="hidden" name="show" value=shown.scope.key() /> })}
            {(shown.language != LanguageChoice::default())
                .then(|| {
                    view! { <input type="hidden" name="language" value=shown.language.key() /> }
                })}
            <label class="block">
                <span class="sr-only">{t("Rechercher dans le lexique")}</span>
                <input
                    type="search"
                    name="q"
                    value=shown.search
                    autocomplete="off"
                    autocapitalize="none"
                    spellcheck="false"
                    placeholder=t("Un terme, un mot français, de l'hébreu…")
                    class="glass w-full rounded-full px-5 py-3 text-base text-ink placeholder:text-ink-soft/70 focus:outline focus:outline-2 focus:outline-accent"
                    on:input=move |event| apply(event_target_value(&event))
                />
            </label>
        </form>
    }
}

/// How close to the end of what is drawn, in screens, the next slice is asked.
const AHEAD: f64 = 2.5;

/// Under twenty entries a rail saves nothing: scrolling does as well.
const RAIL_FROM: usize = 20;

/// The list of one query: the slice the server drew, then the ones around it.
#[component]
fn EntryList(
    slice: LexiconSliceDto,
    query: RwSignal<LexiconQuery>,
    write_address: Callback<LexiconQuery>,
) -> impl IntoView {
    let LexiconSliceDto {
        letters,
        start,
        total,
        rows,
    } = slice;
    // Kept for this list: `query` may already be asking for the next one.
    let shown = StoredValue::new(query.get_untracked());
    let searching = shown.with_value(|query| !query.search.trim().is_empty());

    if total == 0 {
        let message = if searching {
            t_with(
                "Aucune fiche pour « {0} ».",
                &[shown.with_value(|query| query.search.trim().to_owned())],
            )
        } else {
            t("Aucune fiche sous ce filtre.").to_owned()
        };
        return view! { <p class="mt-4 text-ink-soft text-pretty">{message}</p> }.into_any();
    }

    let first = RwSignal::new(start);
    let rows = RwSignal::new(rows);
    let end = move || first.get() + rows.with(Vec::len);
    let list = NodeRef::<leptos::html::Div>::new();
    let loading = StoredValue::new(false);
    // One more at each jump: a slice asked for before it belongs nowhere now.
    let jumps = StoredValue::new(0_u32);

    // The letters drawn, and where each one's rows are.
    let sections = Memo::new(move |_| rows.with(|rows| sections_of(rows)));

    let from_rank = move |rank: usize| {
        shown.with_value(|query| LexiconQuery {
            start: Start::Rank(rank),
            ..query.clone()
        })
    };
    let load_after = move || {
        let next = first.get_untracked() + rows.with_untracked(Vec::len);
        if loading.get_value() || next >= total {
            return;
        }
        loading.set_value(true);
        let jump = jumps.get_value();
        leptos::task::spawn_local(async move {
            let answer = lexicon(from_rank(next)).await;
            // The list may have gone, or jumped, while the server answered.
            if jumps.try_get_value() != Some(jump) {
                return;
            }
            if let Ok(slice) = answer {
                rows.try_update(|rows| rows.extend(slice.rows));
            }
            loading.try_set_value(false);
        });
    };
    let load_before = move || {
        let current = first.get_untracked();
        if loading.get_value() || current == 0 {
            return;
        }
        loading.set_value(true);
        let jump = jumps.get_value();
        leptos::task::spawn_local(async move {
            let start = current.saturating_sub(crate::api::LEXICON_SLICE);
            let answer = lexicon(from_rank(start)).await;
            if jumps.try_get_value() != Some(jump) {
                return;
            }
            if let (Ok(slice), Some(list)) = (answer, list.try_get_untracked().flatten()) {
                let before = extent(&list).height;
                rows.try_update(|rows| {
                    let kept = slice.rows.into_iter().take(current - start);
                    rows.splice(0..0, kept);
                });
                first.try_set(start);
                // What was on screen stays there: the page moves by what was
                // added above it.
                request_animation_frame(move || {
                    keep_in_place(extent(&list).height - before);
                });
            }
            loading.try_set_value(false);
        });
    };

    // The next slices, as the reader comes near them. Upwards only when he goes
    // up: right after a jump to a letter, the top of the list is on screen.
    let last_position = StoredValue::new(0.0_f64);
    let watch = move || {
        let Some(list) = list.try_get_untracked().flatten() else {
            return;
        };
        let (position, height) = (window_position(), window_height());
        let going_up = position < last_position.get_value();
        last_position.set_value(position);
        let bounds = extent(&list);
        if bounds.bottom() < height * (1.0 + AHEAD) {
            load_after();
        } else if going_up && bounds.top > -height * AHEAD {
            load_before();
        }
    };
    let scrolling = window_event_listener(leptos::ev::scroll, move |_| watch());
    on_cleanup(move || scrolling.remove());
    // One slice may not reach past the screen: look again after each.
    Effect::new(move |_| {
        rows.track();
        request_animation_frame(watch);
    });

    // Brings a letter's first row to the top, once it is drawn.
    let show_letter = move |letter: char| {
        request_animation_frame(move || {
            #[cfg(feature = "hydrate")]
            if let Some(section) = document().get_element_by_id(&section_id(letter)) {
                show_at_top(&section);
            }
            #[cfg(not(feature = "hydrate"))]
            let _ = letter;
            // Arriving is not going up: nothing to load above yet.
            last_position.try_set_value(window_position());
        });
    };

    // The letter being fetched. The thumb goes faster than the network: only
    // the letter it is on when an answer comes back is worth drawing.
    let wanted = StoredValue::new(None::<char>);
    let fetch_letter = move |letter: char| {
        let fetching = wanted.with_value(Option::is_some);
        wanted.set_value(Some(letter));
        if fetching {
            return;
        }
        leptos::task::spawn_local(async move {
            while let Some(letter) = wanted.try_get_value().flatten() {
                let start = Start::Letter(letter);
                let answer = lexicon(shown.with_value(|query| LexiconQuery {
                    start,
                    ..query.clone()
                }))
                .await;
                if wanted.try_get_value().flatten() != Some(letter) {
                    continue;
                }
                wanted.set_value(None);
                if let Ok(slice) = answer {
                    jumps.update_value(|jumps| *jumps += 1);
                    loading.set_value(false);
                    first.set(slice.start);
                    rows.set(slice.rows);
                    show_letter(letter);
                }
            }
        });
    };
    let jump = move |letter: char| {
        // The first section drawn may lack its beginning.
        let whole = sections.with_untracked(|sections| {
            sections
                .get(&letter)
                .is_some_and(|rows| rows.start > 0 || first.get_untracked() == 0)
        });
        if whole {
            wanted.set_value(None);
            show_letter(letter);
        } else {
            fetch_letter(letter);
        }
    };
    // Once the thumb has settled: Safari refuses more than a hundred addresses
    // in thirty seconds.
    let settle = move |letter: char| {
        write_address.run(shown.with_value(|query| LexiconQuery {
            start: Start::Letter(letter),
            ..query.clone()
        }));
    };
    // Arrived by a letter.
    Effect::new(move |previous: Option<()>| {
        if let (None, Start::Letter(letter)) = (previous, shown.with_value(|query| query.start)) {
            show_letter(letter);
        }
    });

    let has_rail = !searching && letters.len() > 1 && total >= RAIL_FROM;
    let previous_page = move || {
        let first = first.get();
        (first > 0).then(|| from_rank(first.saturating_sub(crate::api::LEXICON_SLICE)))
    };
    let next_page = move || {
        let end = end();
        (end < total).then(|| from_rank(end))
    };

    view! {
        {has_rail
            .then(|| {
                view! {
                    <LetterRail
                        letters
                        href=move |letter| {
                            href(
                                &shown
                                    .with_value(|query| {
                                        address(
                                            &LexiconQuery {
                                                start: Start::Letter(letter),
                                                ..query.clone()
                                            },
                                        )
                                    }),
                            )
                        }
                        on_letter=jump
                        on_settled=settle
                    />
                }
            })}
        // The list steps back for the rail, which lies over it.
        <div class="list-without-chevron" class=("max-sm:pe-3", has_rail)>
            <MoreLink page=Signal::derive(previous_page) label=t("Fiches précédentes") on_more=move |_| load_before() />
            <div node_ref=list>
                <For each=move || sections.get().into_keys() key=|letter| *letter let:letter>
                    <div id=section_id(letter) class="mb-6 scroll-mt-6">
                        <SectionHeader>{letter.to_string()}</SectionHeader>
                        <Group>
                            <For
                                each=move || {
                                    let range = sections
                                        .with(|sections| sections.get(&letter).cloned())
                                        .unwrap_or_default();
                                    rows.with(|rows| rows.get(range).map(<[_]>::to_vec))
                                        .unwrap_or_default()
                                }
                                key=|entry| entry.lemma.clone()
                                let:entry
                            >
                                <EntryRow entry />
                            </For>
                        </Group>
                    </div>
                </For>
            </div>
            <MoreLink page=Signal::derive(next_page) label=t("Fiches suivantes") on_more=move |_| load_after() />
        </div>
    }
    .into_any()
}

fn section_id(letter: char) -> String {
    format!("lettre-{letter}")
}

/// The rows of each letter. They follow each other, so a range says it all.
fn sections_of(rows: &[SummaryDto]) -> BTreeMap<char, Range<usize>> {
    let mut sections = BTreeMap::<char, Range<usize>>::new();
    for (rank, row) in rows.iter().enumerate() {
        sections
            .entry(index_letter(&row.title))
            .and_modify(|range| range.end = rank + 1)
            .or_insert(rank..rank + 1);
    }
    sections
}

/// The way to the rest of the list when nothing loads it by itself: without
/// JavaScript, or after a network failure.
#[component]
fn MoreLink(
    page: Signal<Option<LexiconQuery>>,
    label: &'static str,
    #[prop(into)] on_more: Callback<()>,
) -> impl IntoView {
    move || {
        page.get().map(|page| {
            view! {
                <p class="my-4 text-center">
                    <a
                        href=href(&address(&page))
                        class="text-sm text-ink-soft underline"
                        on:click=move |event| {
                            event.prevent_default();
                            on_more.run(());
                        }
                    >
                        {label}
                    </a>
                </p>
            }
        })
    }
}

#[component]
fn EntryRow(entry: SummaryDto) -> impl IntoView {
    let SummaryDto {
        occurrences,
        lemma,
        title,
        hebrew,
        greek,
        slavonic,
        rendering,
        marked,
        is_name,
    } = entry;
    let path = crate::domain::paths::entry(crate::interface::tree::current_tree(), &lemma);
    // La teinte suit l'**espèce**, et ce n'est pas une décoration : l'or promet
    // un intraduisible, la teinte du Shem un nom propre. Un mot traduit, hébreu
    // ou grec, reste en encre — comme dans l'app.
    let tint = match (is_name, marked) {
        // Marked comes first: a name of YHWH is a name, and gold all the same.
        (_, true) => "hebrew-latin text-accent",
        (true, false) => "hebrew-latin text-shem",
        (false, false) => "hebrew-latin text-ink",
    };
    let repeats_title = rendering == title;
    // A title may carry French quotes (« avec ») that must not wrap alone.
    let (title, rendering) = (composer(&title), composer(&rendering));

    view! {
        <Row
            path=Some(path)
            title=Box::new(move || {
                view! { <span class=tint>{transcribed(&title)}</span> }.into_any()
            })
            subtitle=Box::new(move || {
                (!rendering.is_empty() && !repeats_title)
                    .then(|| view! { <span>{rendering}</span> })
                    .into_any()
            })
            // **L'écriture d'origine est la valeur, pas une suite du titre** :
            // collées, deux écritures de sens opposés ne se lisent ni l'une ni
            // l'autre. Le compte est dans la même fente, comme dans l'app.
            value=Box::new(move || {
                view! {
                    <span class="flex items-baseline gap-3">
                        {match greek {
                            Some(greek) => {
                                view! {
                                    <span aria-hidden="true" lang="grc" class="font-names text-[1.05em]">
                                        {greek}
                                    </span>
                                }
                                    .into_any()
                            }
                            None if slavonic.is_some() => {
                                view! {
                                    <span aria-hidden="true" lang="cu" class="font-slavonic text-[1.05em]">
                                        {slavonic}
                                    </span>
                                }
                                    .into_any()
                            }
                            None => {
                                view! {
                                    <span
                                        aria-hidden="true"
                                        dir="rtl"
                                        lang="he"
                                        class="font-hebrew text-[1.05em]"
                                    >
                                        {hebrew}
                                    </span>
                                }
                                    .into_any()
                            }
                        }}
                        // Rien quand il vaut zéro : un « 0 » se lirait comme
                        // un reproche fait au mot.
                        {(occurrences > 0)
                            .then(|| {
                                view! {
                                    <span class="tabular-figures min-w-7 text-end text-[length:var(--ont-ui-caption2-size)] text-ink-soft/70">
                                        {occurrences}
                                    </span>
                                }
                            })}
                    </span>
                }
                    .into_any()
            })
            on:click=open_over(lemma)
        />
    }
}

fn window_position() -> f64 {
    window().scroll_y().unwrap_or_default()
}

fn window_height() -> f64 {
    window()
        .inner_height()
        .ok()
        .and_then(|height| height.as_f64())
        .unwrap_or_default()
}

/// Moves the page by `distance` at once — `html` scrolls smoothly otherwise.
fn keep_in_place(distance: f64) {
    #[cfg(feature = "hydrate")]
    {
        let options = web_sys::ScrollToOptions::new();
        options.set_top(distance);
        options.set_behavior(web_sys::ScrollBehavior::Instant);
        window().scroll_by_with_scroll_to_options(&options);
    }
    #[cfg(not(feature = "hydrate"))]
    let _ = distance;
}

/// A jump through an index is instant: animated, the thumb goes faster than
/// the list, and one aims at a letter already passed.
#[cfg(feature = "hydrate")]
fn show_at_top(section: &web_sys::Element) {
    /// Room for the letter to breathe under the edge of the screen.
    const MARGIN: f64 = 24.0;
    keep_in_place(extent(section).top - MARGIN);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::lexicon::SourceLanguage;

    fn row(title: &str) -> SummaryDto {
        SummaryDto {
            occurrences: 0,
            lemma: title.into(),
            title: title.into(),
            hebrew: String::new(),
            greek: None,
            slavonic: None,
            rendering: String::new(),
            marked: false,
            is_name: false,
        }
    }

    #[test]
    fn each_letter_knows_its_rows() {
        let rows = ["ʾadam", "agapē", "genos", "ʿanah"].map(row);
        let sections = sections_of(&rows[..3]);
        assert_eq!(sections[&'A'], 0..2);
        assert_eq!(sections[&'G'], 2..3);
        assert!(sections_of(&[]).is_empty());
    }

    /// A shared address opens on the list it was copied from.
    #[test]
    fn an_address_comes_back_as_the_same_query() {
        let query = LexiconQuery {
            scope: Scope::Verbs,
            language: LanguageChoice::Only(SourceLanguage::Greek),
            search: String::new(),
            start: Start::Letter('K'),
        };
        assert_eq!(read_query("verbs", "greek", "", "K", ""), query);
        assert_eq!(read_query("", "", "", "", "240").start, Start::Rank(240));
        assert_eq!(read_query("", "", "", "", ""), LexiconQuery::default());
        assert_eq!(
            read_query("nonsense", "elvish", "", "", "x"),
            LexiconQuery::default()
        );
    }
}
