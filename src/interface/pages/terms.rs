use leptos::prelude::*;

use crate::interface::design::{rich, LegalPage};
use crate::interface::head::Head;
use crate::interface::lang::t;

/// Les conditions d'utilisation.
#[component]
pub fn Terms() -> impl IntoView {
    view! {
        <Head
            title=t("Conditions")
            description=t("Le site et l'application sont fournis tels quels. Le code est public ; le texte de la traduction reste la propriété de son auteur.")
            path="/fr/terms"
        />

        <LegalPage title=t("Conditions") updated=(2026, 8, 12)>
            <p>{rich(t("En utilisant le site `ontbible.com` ou l'application La Bible ONT, vous acceptez ce qui suit."))}</p>

            <h2>{t("Une traduction en cours")}</h2>
            <p>{rich(t("L'ONT n'est pas achevée. Une **unité verrouillée** a été relue et validée par son auteur : elle fait référence. Une unité qui ne l'est pas est un brouillon, et l'app le signale."))}</p>
            <p>{t("Un brouillon peut changer, y compris sur un terme. Ne le citez pas comme un texte établi.")}</p>

            <h2>{t("Fournis tels quels")}</h2>
            <p>{t("Le site et l'application sont fournis sans garantie d'aucune sorte, expresse ou implicite. L'auteur n'est pas responsable d'une perte de données ni d'un dommage découlant de leur usage. Vos annotations vous appartiennent : gardez-en une copie si elles comptent.")}</p>

            <h2>{t("Le code est ouvert, le texte ne l'est pas encore")}</h2>
            <p>{rich(t("Le code du site, de l'application et du pipeline est public sur [GitHub](https://github.com/ONTBible), avec sa licence."))}</p>
            <p>{rich(t("Le **texte de la traduction** est autre chose. Il est consultable publiquement, mais aucune licence ne l'ouvre à la redistribution ou à la modification : il reste la propriété de son auteur. Citez-le librement, avec son renvoi ; pour un autre usage, écrivez."))}</p>

            <h2>{t("Les fontes")}</h2>
            <p>{rich(t("Les caractères employés — EB Garamond, Jost, Literata, Spectral, Source Serif, Newsreader, et pour l'hébreu Ezra SIL, Cardo, Frank Ruhl Libre, David Libre, Libertinus Serif, Bellefair, Noto Sans Hebrew, Arimo, Alef, et pour le slavon Monomakh — sont diffusés sous [SIL Open Font License](https://openfontlicense.org). Leur texte de licence accompagne les fichiers, comme cette licence l'exige."))}</p>

            <h2>{t("Comptes et services tiers")}</h2>
            <p>{t("La connexion passe par Apple, Google ou GitHub. Vous pouvez révoquer l'autorisation à tout moment depuis les réglages du fournisseur concerné. La Bible ONT n'est affiliée à aucun d'eux.")}</p>
            <p>{t("Un compte peut être fermé sans préavis en cas d'usage manifestement abusif — sollicitation automatisée du serveur, tentative d'atteinte au service.")}</p>

            <h2>{t("Droit applicable")}</h2>
            <p>{t("Droit français.")}</p>

            <h2>{t("Contact")}</h2>
            <p>{rich(t("[contact@ontbible.com](mailto:contact@ontbible.com)"))}</p>
        </LegalPage>
    }
}
