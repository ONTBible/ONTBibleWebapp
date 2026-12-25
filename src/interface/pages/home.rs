use leptos::prelude::*;

use crate::api::verse_of_the_day;
use crate::interface::design::rich;
use crate::interface::design::{
    image, traverse, Block, Button, Comparison, DeviceShowcase, Door, FeatureCard, FeatureCards,
    Hero, LevelsLegend, Portrait, SectionTitle, Stats, VerseOfTheDayCard, INSIDE,
};
use crate::interface::head::Head;
use crate::interface::lang::{count, t, t_key, t_with};
use crate::interface::sample::{bereshit_1_1, SEGOND_1910, SEGOND_SOURCE};

/// L'accueil.
///
/// ## Le parti pris
///
/// Trois directions lui ont été soumises — une inscription monumentale, une
/// édition critique, un sanctuaire. Il a choisi la troisième, sur les trois
/// points qui la définissent : l'ouverture est un **lieu** où l'on entre, la
/// comparaison oppose un plan en retrait à un plan éclairé, et la profondeur
/// est partout plutôt que réservée à quelques moments.
///
/// L'ordre des sections découle de ce choix. On entre par le verset du jour —
/// ce qu'on est venu chercher — et l'explication vient après, quand on a une
/// raison de la lire. La version précédente ouvrait par la démonstration, ce
/// qui suppose un lecteur déjà convaincu qu'il y a quelque chose à démontrer.
#[component]
pub fn Home() -> impl IntoView {
    // `new_blocking` : le serveur attend la valeur et la pose dans le HTML.
    // Sans ça, la carte apparaîtrait après coup — absente pour un moteur de
    // recherche comme pour un lecteur sans JavaScript.
    let verse = Resource::new_blocking(|| (), |_| async { verse_of_the_day().await });

    view! {
        <Head
            // Le titre est une phrase, pas une étiquette — voir `Head`.
            // « La Bible ONT » seul ne portait aucun des mots par lesquels on
            // cherche ce projet : ni « bible ontologique », ni « ontologie
            // hébraïque ». Le nom y est deux fois, et ça ne se voit pas.
            title=t("La Bible ONT — la Bible depuis l'ontologie hébraïque")
            // Cent cinquante-deux signes, et c'est une borne et non un goût :
            // au-delà d'environ cent soixante, un moteur coupe au milieu d'un
            // mot et la dernière phrase disparaît. L'ancienne en faisait cent
            // soixante-treize, donc « c'est un Temple » — la phrase qui porte
            // tout le site — tombait hors du cadre.
            description=t("La restitution française du corpus hébreu et araméen antique, lue depuis l'ontologie hébraïque. Le cosmos hébreu n'est pas une usine : c'est un Temple.")
            path="/fr"
        />

        <Hero>
            <p class="text-sm uppercase tracking-caps text-accent">{t("Restitution")}</p>
            <h1 class="text-balance">{t("Le cosmos hébreu n'est pas une usine")}</h1>
            <p class="font-heading text-2xl text-accent">{t("C'est un Temple.")}</p>
            // **Two ways in** since the showcase and the webapp parted
            // (23 December 2026): the door, which stays the page's own gesture,
            // and the Bible itself, one click away — the way Notion and
            // YouVersion open on their product.
            <div class="flex flex-wrap justify-center gap-4">
                <Button
                    href=format!("#{INSIDE}")
                    principal=true
                    on_click=Callback::new(traverse(INSIDE))
                >
                    {t("Entrer")}
                </Button>
                <Button href=crate::domain::paths::bible(crate::domain::reading::Tree::Webapp)>
                    {t("Ouvrir la Bible")}
                </Button>
            </div>
        </Hero>

        // ── Le verset du jour, derrière le seuil ──────────────────────────
        //
        // Premier, et c'est délibéré : c'est ce qu'on vient chercher. Le
        // raisonnement suit, pour qui veut savoir d'où il sort.
        //
        // La porte l'**enveloppe** au lieu de le précéder. Le premier montage
        // la posait avant, avec un décor à elle : on ouvrait sur une image,
        // puis on arrivait sur le verset. La porte ne donnait sur rien.
        //
        // Elle ne le cache pas pour autant — il est ici, dans le HTML du
        // serveur, à sa place dans le document. Sans la porte, il est
        // simplement là.
        <Door id=INSIDE>
        <Block light=true>
            <SectionTitle number="I" title=t("Aujourd'hui") />

            <Suspense fallback=|| ()>
                {move || Suspend::new(async move {
                    // Une panne du verset du jour ne doit pas emporter la page :
                    // elle se tait, et le reste tient.
                    match verse.await {
                        Ok(Some(v)) => view! { <VerseOfTheDayCard verse=v /> }.into_any(),
                        _ => ().into_any(),
                    }
                })}
            </Suspense>

            <p class="mt-10 text-sm text-ink-soft">
                {t("Une fonction de la date, non un tirage : le site, l'application et son widget tombent sur le même verset le même matin, sans jamais se parler.")}
            </p>
        </Block>
        </Door>

        // ── Ce qu'on y fait ───────────────────────────────────────────────
        //
        // The showcase's « what is it for », after the verse and before the
        // argument: three doors into the reader, a word each (Gloire's review,
        // 23 December 2026).
        <Block wide=true>
            <SectionTitle number="II" title=t("Une Bible qu'on habite") />
            <FeatureCards>
                <FeatureCard title=t_key("Lire")>
                    {t("Le corpus hébreu et araméen, unité par unité. Les mots qui ne se traduisent pas restent debout. Ils sont en or. On les touche, et leur fiche s'ouvre.")}
                </FeatureCard>
                <FeatureCard title=t_key("Comprendre")>
                    {t("Chaque intraduisible a sa fiche. Sa racine. Ce qu'il porte. Chaque endroit où il paraît.")}
                </FeatureCard>
                <FeatureCard title=t_key("Garder")>
                    {t("On surligne. On note. On reprend où l'on était. Un seul compte, sur l'iPhone, l'iPad, le Mac et le web.")}
                </FeatureCard>
            </FeatureCards>
            <p class="mt-10 text-center">
                <Button href=crate::domain::paths::bible(crate::domain::reading::Tree::Webapp) principal=true>
                    {t("Ouvrir la Bible")}
                </Button>
            </p>
        </Block>

        // ── La démonstration ──────────────────────────────────────────────
        <Block wide=true>
            <SectionTitle number="III" title=t("Le même verset, deux mondes") />

            // La phrase commence par une lettre, et ce n'est pas un hasard :
            // `::first-letter` embarque la ponctuation qui précède, donc un
            // guillemet ouvrant se retrouverait dans la lettrine.
            <p class="drop-cap">
                {t("Créer suppose un atelier, de la matière, un avant et un après. Rien de tout cela n'est dans le verbe hébreu.")}
            </p>

            <Comparison
                cross_reference="Be-reʾshit 1:1"
                classic=crate::interface::lang::t(SEGOND_1910)
                source=crate::interface::lang::t(SEGOND_SOURCE)
                ont=bereshit_1_1()
            />

            <p class="mt-10">
                {rich(t("{{Baraʾ|baraʾ}} n'est pas un acte d'artisan. C'est un acte de roi : inaugurer un espace, attribuer des rôles, mettre en fonction. Le cosmos ne sort pas d'une usine — il est inauguré comme on inaugure un Temple."))}
            </p>
        </Block>

        // ── La clé de lecture ─────────────────────────────────────────────
        <Block light=true>
            <SectionTitle number="IV" title=t("Trois niveaux, jamais confondus") />
            <p>
                {t("Une restitution ne peut pas tout dire dans la même ligne. L'ONT sépare ce que l'hébreu dit, ce qu'il portait implicitement pour son lecteur, et ce qu'il dit littéralement.")}
            </p>
            <LevelsLegend />
            <p class="mt-10">
                <Button href=crate::domain::paths::lexicon(crate::interface::tree::current_tree())>{t("Les intraduisibles")}</Button>
            </p>
        </Block>

        // ── Partout ───────────────────────────────────────────────────────
        <Block wide=true>
            <SectionTitle number="V" title=t("Sur chaque écran") />
            <DeviceShowcase>
                <p>
                    {t("L'app sur l'iPhone, l'iPad et le Mac. La webapp dans n'importe quel navigateur. Le même texte, les mêmes marques, la même place.")}
                </p>
                <div class="mt-8 flex flex-wrap gap-4">
                    <Button href="/fr/app" principal=true>{t("Télécharger l'app")}</Button>
                    <Button href=crate::domain::paths::bible(crate::domain::reading::Tree::Webapp)>
                        {t("Ouvrir la webapp")}
                    </Button>
                </div>
            </DeviceShowcase>
        </Block>

        // ── L'état du chantier ────────────────────────────────────────────
        <Block light=true wide=true>
            <SectionTitle number="VI" title=t("Où en est la restitution") />
            <p>
                // **Le compte vient du pipeline**, il ne s'écrit pas ici.
                //
                // Il était en dur — « Trois livres » — alors que le vault en
                // porte cinq. Sur la phrase que le lecteur lit en premier.
                // `design/chiffres.rs` portait l'avertissement à quelques
                // lignes de là.
                //
                // Ce qui manquait n'était pas la règle mais le **moyen** :
                // `Stats` rend des chiffres dans une grille, ce qui est
                // juste pour un tableau de bord et faux au milieu d'une
                // phrase. Vingt lignes de `domain::numbers` le règlent.
                {t_with(
                    "{0} livres sur {1}. Le compte est public, et il est tenu par le pipeline lui-même — ces chiffres viennent du corpus, ils ne sont pas recopiés à la main.",
                    &[
                        count(env!("CORPUS_LIVRES_ECRITS").parse().unwrap_or(0), true),
                        count(env!("CORPUS_LIVRES").parse().unwrap_or(0), false),
                    ],
                )}
            </p>
            <Stats />
            <p class="mt-10 text-sm text-ink-soft">
                {t("Une unité verrouillée a été relue et validée : elle fait référence. Une unité qui ne l'est pas est un brouillon, et le dit.")}
            </p>
            <p class="mt-8">
                <Button href=crate::domain::paths::bible(crate::interface::tree::current_tree()) principal=true>{t("Entrer dans le corpus")}</Button>
            </p>
        </Block>

        // ── Qui écrit ─────────────────────────────────────────────────────
        <Block wide=true>
            <SectionTitle number="VII" title=t("Qui traduit") />
            // **`items-center` et non `items-end`.** L'alignement bas servait le
            // portrait découpé, qui se fond par le bas : son pied n'est pas une
            // ligne mais une disparition, et l'aligner sur le texte le posait
            // juste. Un cercle a un bord net et un centre — il se centre.
            //
            // Le `-ml-32` partait du même principe : laisser le découpé déborder
            // hors de la colonne. Un cercle qui déborde paraît mal cadré.
            <div class="md:grid md:grid-cols-[auto_1fr] md:items-center md:gap-10">
                // `max-w-[80%]` : la largeur est en `rem`, donc elle grandit avec le
                // texte ; à 1,6 × sur 320 px le cercle et sa lueur (−12 % de
                // chaque côté) sortaient de l’écran. 80 % de la colonne laisse la lueur
                // dedans, et ne mord jamais au corps par défaut. Pas au-delà de
                // `md` : la colonne y est une piste `auto`, que ce pourcentage
                // rétrécissait (320 → 256 px à 1280, mesuré).
                <div class="mx-auto w-52 max-w-[80%] md:mx-0 md:max-w-none md:w-64 lg:w-80">
                    // Le portrait **dessiné**, en cercle. C'est celui que
                    // l'auteur emploie dans l'app, et le site le reprend pour
                    // qu'un lecteur retrouve le même visage d'un bout à l'autre.
                    <Portrait
                        source=image("portrait-dessine-640.webp")
                        wide_source=image("portrait-dessine-1024.webp")
                        text="Gloire Bikouta"
                        rendered_width="(min-width: 64rem) 20rem, (min-width: 48rem) 16rem, 13rem"
                        circle=true
                    />
                </div>
                <div class="mt-8 md:mt-0 md:pb-4">
                    <p class="font-heading text-xl text-ink-strong">"Gloire Bikouta"</p>
                    <p class="mt-4">{t("Ni chercheur, ni chaire, ni juif du Second Temple.")}</p>
                    <p>
                        {t("Il ne fait pas une traduction de plus. Il restitue — et il laisse debout ce qui ne se traduit pas.")}
                    </p>
                    // Le lien vers la page de l'auteur reviendra avec elle.
                </div>
            </div>
        </Block>

        // ── Pour aller plus loin ──────────────────────────────────────────
        <Block>
            <div class="flex flex-col items-center gap-8 text-center">
                <p class="text-lg text-balance">
                    {t("L'ONT affirme, il ne polémique pas. Ce qu'elle refuse tient en cinq lignes.")}
                </p>
                <Button href=crate::domain::paths::bible(crate::domain::reading::Tree::Webapp) principal=true>
                    {t("Ouvrir la Bible")}
                </Button>
                <div class="flex flex-wrap justify-center gap-4">
                    <Button href="/fr/why">{t("Le pourquoi")}</Button>
                    <Button href="/fr/what-ont-is-not">{t("Ce que l'ONT n'est pas")}</Button>
                    // L'app n'était atteignable que par la navigation du haut.
                    // Or c'est en bas de l'accueil qu'on se trouve quand on a
                    // fini de lire, et c'est là qu'on emporte quelque chose.
                    <Button href="/fr/app">{t("L'application")}</Button>
                </div>
            </div>
        </Block>
    }
}
