// Retired 23 December 2026 with the edition — was in src/interface/app.rs,
// inside <Routes>. The webapp twins stayed.

                    <Route
                        path=(StaticSegment("fr"), StaticSegment("reader"), StaticSegment("bible"))
                        view=Read
                        ssr=SsrMode::Async
                    />
                    // **Avant celle du livre, et l'ordre compte.** Sans quoi
                    // `/fr/liseuse/bible/partie` ressemble à un livre nommé
                    // « partie ». Aucun identifiant de livre n'est un mot
                    // français — ce sont des translittérations de l'hébreu.
                    <Route
                        path=(
                            StaticSegment("fr"),
                            StaticSegment("reader"),
                            StaticSegment("bible"),
                            StaticSegment("part"),
                            ParamSegment("partie"),
                        )
                        view=Part
                        ssr=SsrMode::Async
                    />
                    <Route
                        path=(
                            StaticSegment("fr"),
                            StaticSegment("reader"),
                            StaticSegment("bible"),
                            ParamSegment("livre"),
                        )
                        view=Book
                        ssr=SsrMode::Async
                    />
                    // La route des liens partagés depuis l'app. Voir
                    // `interface::association`.
                    <Route
                        path=(
                            StaticSegment("fr"),
                            StaticSegment("reader"),
                            StaticSegment("bible"),
                            ParamSegment("livre"),
                            ParamSegment("unite"),
                        )
                        view=Passage
                        ssr=SsrMode::Async
                    />
                    <Route
                        path=(StaticSegment("fr"), StaticSegment("reader"), StaticSegment("qahal"))
                        view=Qahal
                        ssr=SsrMode::Async
                    />
                    <Route
                        path=(StaticSegment("fr"), StaticSegment("reader"), StaticSegment("chuqqot"))
                        view=Chuqqot
                        ssr=SsrMode::Async
                    />
                    // Le compte, et les réglages qui en dépendent. Les trois
                    // routes qui *agissent* — aller, retour, partir — restent
                    // dans `main.rs`, hors des arbres : elles écrivent des
                    // cookies, et `/fr/compte/retour` est l'adresse déclarée
                    // chez Google et GitHub.
                    <Route
                        path=(
                            StaticSegment("fr"),
                            StaticSegment("reader"),
                            StaticSegment("account"),
                            StaticSegment("reading"),
                        )
                        view=Settings
                        ssr=SsrMode::Async
                    />
                    <Route
                        path=(StaticSegment("fr"), StaticSegment("reader"), StaticSegment("account"))
                        view=Account
                    />
                    <Route
                        path=(
                            StaticSegment("fr"),
                            StaticSegment("reader"),
                            StaticSegment("account"),
                            StaticSegment("highlights"),
                        )
                        view=Highlights
                        ssr=SsrMode::Async
                    />
                    <Route
                        path=(
                            StaticSegment("fr"),
                            StaticSegment("reader"),
                            StaticSegment("account"),
                            StaticSegment("profile"),
                        )
                        view=Profile
                        ssr=SsrMode::Async
                    />
                    <Route
                        path=(
                            StaticSegment("fr"),
                            StaticSegment("reader"),
                            StaticSegment("search"),
                        )
                        view=Search
                        ssr=SsrMode::Async
                    />
                    // `pronunciation` avant le lemme, même piège que `part`.
                    <Route
                        path=(
                            StaticSegment("fr"),
                            StaticSegment("reader"),
                            StaticSegment("lexicon"),
                            StaticSegment("pronunciation"),
                        )
                        view=Pronunciation
                        ssr=SsrMode::Async
                    />
                    <Route
                        path=(
                            StaticSegment("fr"),
                            StaticSegment("reader"),
                            StaticSegment("lexicon"),
                            ParamSegment("lemme"),
                        )
                        view=Entry
                        ssr=SsrMode::Async
                    />
                    <Route
                        path=(StaticSegment("fr"), StaticSegment("reader"), StaticSegment("lexicon"))
                        view=Lexicon
                        ssr=SsrMode::Async
                    />

                    // ── L'arbre « webapp » ───────────────────────────────────
                    //
                    // Le jumeau du bloc ci-dessus, segment pour segment. La
                    // symétrie est éprouvée, pas confiée à la relecture.
