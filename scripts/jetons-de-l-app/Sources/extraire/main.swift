import CoreText
import SwiftUI
import ONTKit
import ONTDesignSystem

// On demande à leur propre code ce que vaut chaque rôle, dans chaque thème.
// Rien n'est recopié : si une couleur bouge chez eux, cette sortie bouge.
func hexa(_ couleur: Color) -> String {
    let natif = NSColor(couleur).usingColorSpace(.sRGB) ?? .black
    let r = Int((natif.redComponent * 255).rounded())
    let v = Int((natif.greenComponent * 255).rounded())
    let b = Int((natif.blueComponent * 255).rounded())
    let a = natif.alphaComponent
    return a < 0.999
        ? String(format: "#%02X%02X%02X%02X", r, v, b, Int((a * 255).rounded()))
        : String(format: "#%02X%02X%02X", r, v, b)
}

let themes: [(String, ReadingTheme)] = [
    ("parchemin", .parchment), ("clair", .light),
    ("sombre", .dark), ("mystique", .mystique),
]

let roles: [(String, (ReadingTheme) -> Color)] = [
    ("background", ONTColors.background), ("ink", ONTColors.ink),
    ("inkStrong", ONTColors.inkStrong), ("inkSoft", ONTColors.inkSoft),
    ("accent", ONTColors.accent), ("accentuation", ONTColors.accentuation),
    ("shem", ONTColors.shem), ("renvoi", ONTColors.renvoi),
    ("surface", ONTColors.surface), ("separator", ONTColors.separator),
    ("brandInk", ONTColors.brandInk), ("onBrand", ONTColors.onBrand),
    ("onBrandAccent", ONTColors.onBrandAccent),
    ("accentSurSurlignage", ONTColors.accentSurSurlignage),
    ("danger", ONTColors.danger), ("dangerSurface", ONTColors.dangerSurface),
    ("succes", ONTColors.succes), ("succesSurface", ONTColors.succesSurface),
    ("avertissement", ONTColors.avertissement),
    ("avertissementSurface", ONTColors.avertissementSurface),
]

// Les cinq surlignages. Ils sont **fonction du thème** chez eux — c'est une
// correction qu'ils ont faite et que le site n'avait pas : leurs pastels
// avaient été choisis pour du parchemin, et posés sur une nuit ils enfonçaient
// tous les marquages. Leur palette de nuit tient 4,6:1 sur les deux fonds
// sombres, saturation conservée pour qu'on distingue encore « le bleu » du
// « rose » à travers cinq surlignages.
let surlignages: [(String, HighlightColor)] = [
    ("surlignage-or", .gold), ("surlignage-olive", .olive),
    ("surlignage-ciel", .sky), ("surlignage-rose", .rose),
    ("surlignage-violet", .violet),
]

for (nomTheme, theme) in themes {
    for (nomRole, fonction) in roles {
        print("\(nomTheme)\t\(nomRole)\t\(hexa(fonction(theme)))")
    }
    for (nomRole, couleur) in surlignages {
        print("\(nomTheme)\t\(nomRole)\t\(hexa(ONTColors.highlight(couleur, theme)))")
    }
}

// ── La typographie ───────────────────────────────────────────────────────────
//
// Ces lignes portent **trois** tabulations, les couleurs deux : le lecteur
// Python les trie là-dessus, et l'ancien lecteur les ignorait sans casser.
//
//     type  <rôle>  <propriété>  <valeur>
//
// `Font` est opaque en SwiftUI, mais `resolve(in:)` rend la `CTFont` que le
// système choisirait — nom PostScript, famille, taille, traits. C'est la même
// démarche que pour les couleurs : on n'analyse pas le source, on demande.

// Les fontes de l'app, inscrites pour ce seul processus. Sans elles, une fonte
// introuvable se résoudrait en fonte système, et l'on extrairait « Helvetica »
// pour Literata — une réponse bien formée et fausse. Le lecteur Python refuse
// donc toute famille qui n'est pas celle attendue.
let fontes = URL(fileURLWithPath: CommandLine.arguments.count > 1
    ? CommandLine.arguments[1] : "../../../ONTBibleApp/app/Resources/Fonts")
for fichier in (try? FileManager.default.contentsOfDirectory(at: fontes, includingPropertiesForKeys: nil)) ?? []
where fichier.pathExtension == "ttf" {
    CTFontManagerRegisterFontsForURL(fichier as CFURL, .process, nil)
}

// **Un corps de 100, et pas de 19.** La résolution arrondit la taille au point
// entier : demandée à 30,6, une fonte revient à 31. Au corps 100, l'arrondi
// coûte au plus 0,5 %, et la taille rendue **est** le rapport au corps.
let corps: CGFloat = 100
let contexte = EnvironmentValues().fontResolutionContext

// La couleur d'un style se rapporte au **nom** du rôle qui la rend : un rôle
// vaut dans les quatre thèmes, une valeur dans un seul. Une teinte de rôle
// sous un alpha s'écrit `rôle/alpha` — l'hébreu est l'encre à 85 %.
//
// **Le rôle doit correspondre dans les quatre thèmes, pas dans un seul.** En
// parchemin, `ink` et `inkStrong` ont la même valeur : un relevé sur ce seul
// thème rendait `ink` pour le titre d'unité, qui est `inkStrong`. Deux rôles
// qui se confondent dans un cas se départagent dans un autre.
func roleDeLaCouleur(_ style: (ONTTypography) -> ONTTextStyle) -> String {
    func couleurs(_ t: (String, ReadingTheme)) -> NSColor {
        let typo = ONTTypography(size: corps, theme: t.1, face: .literata)
        return NSColor(style(typo).color).usingColorSpace(.sRGB) ?? .black
    }
    let alpha = couleurs(themes[0]).alphaComponent
    for (nom, fonction) in roles where themes.allSatisfy({ t in
        hexa(Color(nsColor: couleurs(t).withAlphaComponent(1)))
            == hexa(Color(nsColor: (NSColor(fonction(t.1)).usingColorSpace(.sRGB) ?? .black).withAlphaComponent(1)))
    }) {
        return alpha < 0.999 ? "\(nom)/\(String(format: "%.2f", alpha))" : nom
    }
    return "?"
}

func decrire(_ nom: String, _ style: @escaping (ONTTypography) -> ONTTextStyle) {
    let typo = ONTTypography(size: corps, theme: .parchment, face: .literata)
    let ct = style(typo).font.resolve(in: contexte).ctFont
    let postscript = CTFontCopyPostScriptName(ct) as String
    let famille = CTFontCopyFamilyName(ct) as String
    let italique = CTFontGetSymbolicTraits(ct).contains(.traitItalic)
    // La graisse se lit dans le nom de la coupe : les fichiers embarqués sont
    // des coupes figées, et leur trait CoreText (0, 0,3) ne se convertit pas
    // exactement en échelle CSS.
    let graisse = postscript.hasSuffix("SemiBold") ? 600
        : postscript.hasSuffix("Bold") ? 700
        : postscript.hasSuffix("Medium") ? 500 : 400
    print("type\t\(nom)\tfamille\t\(famille)")
    print("type\t\(nom)\tgraisse\t\(graisse)")
    print("type\t\(nom)\titalique\t\(italique)")
    print("type\t\(nom)\techelle\t\(String(format: "%.2f", CTFontGetSize(ct) / corps))")
    print("type\t\(nom)\tcouleur\t\(roleDeLaCouleur(style))")
}

let styles: [(String, (ONTTypography) -> ONTTextStyle)] = [
    ("display", \.display), ("heading", \.heading),
    ("corpus", \.corpus), ("term", \.term), ("shem", \.shem),
    ("renvoi", \.renvoi), ("accentuation", \.accentuation),
    ("gloss", \.gloss), ("translit", \.translit),
    ("hebrew", \.hebrew), ("hebrewSmall", \.hebrewSmall),
    ("verseNumber", \.verseNumber), ("apparatus", \.apparatus),
]
for (nom, style) in styles { decrire(nom, style) }
let typo = ONTTypography(size: corps, theme: .parchment, face: .literata)
print("type\tverseNumber\tdecalage\t\(String(format: "%.2f", typo.verseBaselineOffset / corps))")

// ── Les rayons, les largeurs, les espacements ────────────────────────────────
//
// Des points. Un point d'iOS vaut un pixel CSS : les deux sont des unités
// logiques, indépendantes de la densité de l'écran.
let rayons: [(String, CGFloat)] = [
    ("highlight", ONTRadius.highlight), ("block", ONTRadius.block),
    ("hero", ONTRadius.hero), ("card", ONTRadius.card),
    ("feuille", ONTRadius.feuille), ("barreDActions", ONTRadius.barreDActions),
    ("pastilleDeCouleur", ONTRadius.pastilleDeCouleur), ("rangee", ONTRadius.rangee),
    ("pied", ONTRadius.pied), ("outil", ONTRadius.outil), ("refus", ONTRadius.refus),
]
for (nom, valeur) in rayons { print("rayon\t\(nom)\tpx\t\(Int(valeur))") }

let largeurs: [(String, CGFloat)] = [
    ("readingWidth", ONTLayout.readingWidth), ("pageWidth", ONTLayout.pageWidth),
    ("cardWidth", ONTLayout.cardWidth),
]
for (nom, valeur) in largeurs { print("largeur\t\(nom)\tpx\t\(Int(valeur))") }

// `ONTSpacing` est fait de `@ScaledMetric` : hors d'une vue, ils rendent leur
// valeur de base — celle du réglage par défaut, exactement ce qu'on porte. La
// mise à l'échelle, le site la fait lui-même par le `rem`.
let espaces = MainActor.assumeIsolated { () -> [(String, CGFloat)] in
    let s = ONTSpacing()
    return [("xs", s.xs), ("s", s.s), ("m", s.m), ("l", s.l),
            ("page", s.page), ("xl", s.xl), ("xxl", s.xxl)]
}
for (nom, valeur) in espaces { print("espace\t\(nom)\tpx\t\(Int(valeur))") }
