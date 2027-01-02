// Écrit par `scripts/porter-les-chaines.py` — ne pas modifier à la main.
//
// Une entrée par phrase française citée par `t("…")`, triée pour la
// recherche dichotomique. Ordre des colonnes : en, es, de, he, ja, zh-Hans.

pub(crate) static ENTRIES: &[(&str, [&str; 6])] = &[
    // site
    ("**Sous-titres** et **audiodescription** : l'application ne porte ni vidéo ni audio. Ces deux cases restent vides parce qu'elles ne s'appliquent pas, et non parce qu'il manque quelque chose.", [
        "**Captions** and **Audio Descriptions**: the app carries no video and no audio. These two boxes stay empty because they do not apply, not because something is missing.",
        "**Subtítulos** y **Audiodescripción**: la aplicación no contiene ni vídeo ni audio. Estas dos casillas quedan vacías porque no se aplican, no porque falte algo.",
        "**Untertitel** und **Audiobeschreibungen**: Die App enthält weder Video noch Audio. Diese beiden Felder bleiben leer, weil sie nicht zutreffen, und nicht, weil etwas fehlt.",
        "**כתוביות** ו**תיאור קולי**: באפליקציה אין וידאו ואין שמע. שתי התיבות האלה נשארות ריקות כי הן לא רלוונטיות, ולא כי משהו חסר.",
        "**字幕**と**オーディオディスクリプション**：このアプリには動画も音声もありません。この2つの項目が空欄なのは該当しないからで、何かが欠けているからではありません。",
        "**字幕**和**音频描述**：本应用不含视频，也不含音频。这两项留空，是因为它们不适用，而不是因为缺了什么。",
    ]),
    // site
    ("**sept fontes de lecture** : une fonte n'est pas un goût quand on lit mal — l'œil qui bute sur une romane à fort contraste ne bute pas sur une linéale", [
        "**seven reading typefaces**: a typeface is not a matter of taste when you read poorly — an eye that stumbles on a high-contrast serif does not stumble on a sans-serif",
        "**siete tipografías de lectura**: una tipografía no es cuestión de gusto cuando se lee mal — el ojo que tropieza con una romana de alto contraste no tropieza con una de palo seco",
        "**sieben Leseschriften**: Eine Schrift ist keine Geschmacksfrage, wenn man schlecht liest — ein Auge, das an einer kontrastreichen Antiqua hängen bleibt, bleibt an einer Grotesk nicht hängen",
        "**שבעה גופני קריאה**: כשקוראים בקושי, גופן הוא לא עניין של טעם — עין שנתקלת בקושי בגופן סריפי עם ניגוד חזק לא נתקלת בו בגופן ללא סריפים",
        "**7種類の読書用フォント**：読むことが困難なとき、フォントは好みの問題ではありません——コントラストの強いセリフ体でつまずく目も、サンセリフ体ではつまずきません",
        "**七种阅读字体**：对阅读困难的人来说，字体不是品味问题——在高对比度衬线体上磕绊的眼睛，在无衬线体上不会磕绊",
    ]),
    // site
    (", les trois niveaux, et les mêmes réglages de lecture.", [
        ", the three levels, and the same reading settings.",
        ", los tres niveles, y los mismos ajustes de lectura.",
        ", die drei Ebenen und dieselben Leseeinstellungen.",
        ", שלוש הרמות, ואותן הגדרות קריאה.",
        "、三つの層、そして同じ読書設定。",
        "、三个层次，以及相同的阅读设置。",
    ]),
    // site
    (". La traduction est en cours.", [
        ". The translation is in progress.",
        ". La traducción está en curso.",
        ". Die Übersetzung ist im Gange.",
        ". התרגום בעבודה.",
        "されています。翻訳は進行中です。",
        "。翻译仍在进行中。",
    ]),
    // site
    ("175 av.", [
        "175 BCE",
        "175 a. C.",
        "175 v. Chr.",
        "175 לפנה״ס",
        "前175年",
        "公元前175年",
    ]),
    // site
    ("312 av.", [
        "312 BCE",
        "312 a. C.",
        "312 v. Chr.",
        "312 לפנה״ס",
        "前312年",
        "公元前312年",
    ]),
    // site
    ("332 av.", [
        "332 BCE",
        "332 a. C.",
        "332 v. Chr.",
        "332 לפנה״ס",
        "前332年",
        "公元前332年",
    ]),
    // site
    ("586 av.", [
        "586 BCE",
        "586 a. C.",
        "586 v. Chr.",
        "586 לפנה״ס",
        "前586年",
        "公元前586年",
    ]),
    // site
    ("==Yəhūdāh== tombe, le Temple brûle, la population lettrée part en exil. L'araméen s'installe comme langue parlée. Pour la première fois, la langue du texte cesse d'être la langue de tous les jours : l'hébreu devient une langue qu'on apprend.", [
        "==Yəhūdāh== falls, the Temple burns, the literate population goes into exile. Aramaic settles in as the spoken language. For the first time, the language of the text stops being the everyday language: Hebrew becomes a language one learns.",
        "==Yəhūdāh== cae, el Templo arde, la población letrada parte al exilio. El arameo se instala como lengua hablada. Por primera vez, la lengua del texto deja de ser la lengua de todos los días: el hebreo se convierte en una lengua que se aprende.",
        "==Yəhūdāh== fällt, der Tempel brennt, die gebildete Bevölkerung geht ins Exil. Das Aramäische setzt sich als gesprochene Sprache durch. Zum ersten Mal hört die Sprache des Textes auf, die Alltagssprache zu sein: Das Hebräische wird eine Sprache, die man lernt.",
        "ממלכת ==יהודה== נופלת, המקדש עולה באש, האוכלוסייה המשכילה יוצאת לגלות. הארמית מתבססת כשפה המדוברת. לראשונה, שפת הכתוב חדלה להיות שפת היומיום: העברית נעשית שפה שלומדים.",
        "==Yəhūdāh==（イェ˘フーダー）は倒れ、神殿は燃え、読み書きのできる人々は捕囚として去ります。アラム語が話し言葉として根づきます。初めて、本文の言語が日常の言語ではなくなります。ヘブライ語は学ぶ言語になります。",
        "==Yəhūdāh==（耶胡¯达¯°） 陷落，圣殿被焚，有学识的人被流放。阿拉米语作为口语扎下根来。文本的语言第一次不再是日常的语言：希伯来语成了一门要学的语言。",
    ]),
    // site
    ("Accessibilité", [
        "Accessibility",
        "Accesibilidad",
        "Barrierefreiheit",
        "נגישות",
        "アクセシビリティ",
        "无障碍",
    ]),
    // site
    ("Accueil", [
        "Home",
        "Inicio",
        "Startseite",
        "דף הבית",
        "ホーム",
        "首页",
    ]),
    // app
    ("Administration", [
        "Administration",
        "Administración",
        "Verwaltung",
        "ניהול",
        "管理",
        "管理",
    ]),
    // site
    ("Ajouter une passkey", [
        "Add a passkey",
        "Añadir una llave de acceso",
        "Passkey hinzufügen",
        "הוספת מפתח גישה",
        "パスキーを追加",
        "添加通行密钥",
    ]),
    // app
    ("Ajouter votre nom", [
        "Add your name",
        "Añadir su nombre",
        "Namen hinzufügen",
        "הוספת שם",
        "名前を追加",
        "添加您的名字",
    ]),
    // site
    ("Alexandre, et le grec comme langue du monde", [
        "Alexander, and Greek as the language of the world",
        "Alejandro, y el griego como lengua del mundo",
        "Alexander, und das Griechische als Sprache der Welt",
        "אלכסנדר, והיוונית כשפת העולם",
        "アレクサンドロス、そして世界の言語としてのギリシア語",
        "亚历山大，以及作为世界语言的希腊语",
    ]),
    // site
    ("Aller à une lettre", [
        "Go to a letter",
        "Ir a una letra",
        "Zu einem Buchstaben springen",
        "מעבר לאות",
        "文字へ移動",
        "跳到字母",
    ]),
    // app
    ("Allumé, les livres portent le nom qu'on leur connaît — « Apocalypse », « la Loi », « Chapitre 7 ». Éteint, ils portent ce que leur nom hébreu veut dire : « le machazeh de Yohanan », « la Fondation », « Parashah 7 ».\n\nL'écart entre les deux n'est pas une nuance de traduction. La torah est l'instruction qui vise ; le grec l'a rendue par nomos, le code qui contraint, et le français en a hérité « la Loi ».\n\nCe réglage est une béquille, et il est allumé pour qu'on puisse marcher avant de savoir. En l'éteignant, des mots apparaissent que vous n'avez peut-être jamais lus — parashah, la division que le scribe hébreu traçait en laissant un blanc, mille ans avant qu'on numérote des chapitres.", [
        "On, books bear the names they are known by — “Revelation”, “the Law”, “Chapter 7”. Off, they bear what their Hebrew name means: “the machazeh of Yohanan”, “the Foundation”, “Parashah 7”.\n\nThe gap between the two is not a nuance of translation. The torah is the instruction that aims; Greek rendered it as nomos, the code that constrains, and English inherited “the Law”.\n\nThis setting is a crutch, and it is on so that you can walk before you know. Turn it off, and words appear that you may never have read — parashah, the division the Hebrew scribe marked by leaving a blank, a thousand years before anyone numbered chapters.",
        "Activado, los libros llevan el nombre por el que se los conoce: «Apocalipsis», «la Ley», «Capítulo 7». Desactivado, llevan lo que su nombre hebreo quiere decir: «el machazeh de Yohanan», «la Fundación», «Parashah 7».\n\nLa distancia entre ambos no es un matiz de traducción. La torah es la instrucción que apunta; el griego la vertió como nomos, el código que constriñe, y el español heredó de ahí «la Ley».\n\nEste ajuste es una muleta, y está activado para que se pueda caminar antes de saber. Al desactivarlo aparecen palabras que quizá nunca haya leído: parashah, la división que el escriba hebreo trazaba dejando un espacio en blanco, mil años antes de que se numeraran los capítulos.",
        "Eingeschaltet tragen die Bücher die Namen, unter denen man sie kennt – „Offenbarung“, „das Gesetz“, „Kapitel 7“. Ausgeschaltet tragen sie, was ihr hebräischer Name bedeutet: „der Machazeh des Yohanan“, „die Gründung“, „Parashah 7“.\n\nDer Abstand zwischen beiden ist keine Nuance der Übersetzung. Die Torah ist die Weisung, die ein Ziel hat; das Griechische gab sie mit nomos wieder, dem Gesetz, das zwingt, und das Deutsche erbte daraus „das Gesetz“.\n\nDiese Einstellung ist eine Krücke, und sie ist eingeschaltet, damit man gehen kann, bevor man weiß. Schalten Sie sie aus, erscheinen Wörter, die Sie vielleicht nie gelesen haben – parashah, die Gliederung, die der hebräische Schreiber durch eine Lücke markierte, tausend Jahre bevor man Kapitel nummerierte.",
        "כשההגדרה מופעלת, הספרים נושאים את השמות שבהם הם מוכרים — ״ההתגלות״, ״החוק״, ״פרק 7״. כשהיא כבויה, הם נושאים את מה ששמם העברי אומר: ״מחזה יוחנן״, ״היסוד״, ״פרשה 7״.\n\nהפער בין השניים אינו דקות של תרגום. התורה היא ההוראה המכוונת; היוונית תרגמה אותה nomos, החוק הכופה, וממנה ירשו השפות את ״החוק״.\n\nההגדרה הזאת היא קב, והיא מופעלת כדי שאפשר יהיה ללכת לפני שיודעים. כשמכבים אותה, מופיעות מילים שאולי מעולם לא נקראו — פרשה, החלוקה שהסופר העברי סימן בהשארת רווח, אלף שנה לפני שמספרו פרקים.",
        "オンにすると、書物は一般に知られた名前で表示されます――「ヨハネの黙示録」「律法」「第7章」。オフにすると、ヘブライ語の名前が意味するものが表示されます――「ヨハナンのマハゼー」「基礎」「パラシャー 7」。\n\n両者の隔たりは、訳語の微妙な違いではありません。トーラーとは目指すところを持つ教えです。ギリシア語はそれをノモス、つまり縛る掟と訳し、日本語は「律法」を受け継ぎました。\n\nこの設定は松葉杖のようなもので、知る前に歩けるようオンになっています。オフにすると、読んだことのないかもしれない言葉が現れます――パラシャー、章に番号が振られる千年前、ヘブライの書記が余白を残して記した区切りです。",
        "开启时，书卷使用人们熟知的名称——“启示录”“律法”“第7章”。关闭时，显示其希伯来名称的本义——“约哈南的马哈泽”“根基”“第7帕拉沙”。\n\n两者之间的差距并非翻译上的细微差别。妥拉是有所指向的教导；希腊语将其译为诺莫斯，即约束人的法典，中文则由此承袭了“律法”。\n\n这个设置是一根拐杖，它默认开启，好让人在明白之前也能行走。关闭它，便会出现您也许从未读过的词——帕拉沙，即希伯来文士以空白标出的段落划分，比给章节编号早了一千年。",
    ]),
    // app
    ("Annuler", [
        "Cancel",
        "Cancelar",
        "Abbrechen",
        "ביטול",
        "キャンセル",
        "取消",
    ]),
    // app
    ("Araméen", [
        "Aramaic",
        "Arameo",
        "Aramäisch",
        "ארמית",
        "アラム語",
        "亚兰文",
    ]),
    // site
    ("Assistance", [
        "Support",
        "Asistencia",
        "Hilfe",
        "תמיכה",
        "サポート",
        "帮助",
    ]),
    // site
    ("Au commencement, Dieu créa les cieux et la terre.", [
        "In the beginning God created the heaven and the earth.",
        "En el principio crió Dios los cielos y la tierra.",
        "Am Anfang schuf Gott Himmel und Erde.",
        "בְּרֵאשִׁית בָּרָא אֱלֹהִים אֵת הַשָּׁמַיִם וְאֵת הָאָרֶץ׃",
        "はじめに神は天と地とを創造された。",
        "起初，神创造天地。",
    ]),
    // site
    ("Au {{Shəʾōl|sheʾol}}, les morts sont morts. Dans l'Hadès grec, les âmes des morts sont vivantes. D'un trait de plume, des morts sont devenus des vivants — et le lieu du silence est devenu, par le latin *infernus*, un lieu de tourment. On descend au {{Shəʾōl|sheʾol}} ; on ne s'en envole pas.", [
        "In {{Shəʾōl|sheʾol}}, the dead are dead. In the Greek Hades, the souls of the dead are alive. With a stroke of the pen, the dead became the living — and the place of silence became, through the Latin *infernus*, a place of torment. One goes down to {{Shəʾōl|sheʾol}}; one does not fly away from it.",
        "En el {{Shəʾōl|sheʾol}}, los muertos están muertos. En el Hades griego, las almas de los muertos están vivas. De un plumazo, unos muertos se convirtieron en vivos — y el lugar del silencio se convirtió, por el latín *infernus*, en un lugar de tormento. Se desciende al {{Shəʾōl|sheʾol}}; no se sale volando de él.",
        "Im {{Shəʾōl|sheʾol}} sind die Toten tot. Im griechischen Hades sind die Seelen der Toten lebendig. Mit einem Federstrich wurden Tote zu Lebenden — und der Ort der Stille wurde, über das lateinische *infernus*, zu einem Ort der Qual. In den {{Shəʾōl|sheʾol}} steigt man hinab; man fliegt nicht aus ihm davon.",
        "ב־{{Shəʾōl|sheʾol}} (<<שְׁאוֹל>>), המתים מתים. בהאדס היווני, נפשות המתים חיות. במחי עט, מתים נעשו חיים – ומקום הדממה נעשה, דרך ה־*infernus* הלטיני, מקום של ייסורים. יורדים אל ה־{{Shəʾōl|sheʾol}} (<<שְׁאוֹל>>); משם לא ממריאים.",
        "{{Shəʾōl|sheʾol}}（シェ˘オーㇽ゚）では、死者は死んでいます。ギリシアのハデスでは、死者の魂は生きています。ペンの一振りで、死者は生きた者になりました — そして沈黙の場所は、ラテン語の*infernus*を通って、責め苦の場所になりました。人は{{Shəʾōl|sheʾol}}（シェ˘オーㇽ゚）に下ります。そこから飛び立つのではありません。",
        "在 {{Shəʾōl|sheʾol}}（舍奥¯勒） 里，死人是死的。在希腊的哈得斯里，死人的灵魂是活的。一笔之间，死人成了活人——而沉默之地经由拉丁语的 *infernus*，成了受苦之地。人下到 {{Shəʾōl|sheʾol}}（舍奥¯勒）；人不从那里飞走。",
    ]),
    // site
    ("Aucun cookie. Aucun traceur. Aucune mesure d'audience. Aucun service tiers n'est appelé depuis vos pages : les fontes et les images sont servies par ce domaine, pas par un réseau de diffusion.", [
        "No cookies. No trackers. No audience measurement. No third-party service is called from your pages: fonts and images are served by this domain, not by a content delivery network.",
        "Ninguna cookie. Ningún rastreador. Ninguna medición de audiencia. Sus páginas no llaman a ningún servicio de terceros: las fuentes y las imágenes las sirve este dominio, no una red de distribución de contenidos.",
        "Keine Cookies. Keine Tracker. Keine Reichweitenmessung. Ihre Seiten rufen keinen Drittdienst auf: Schriften und Bilder liefert diese Domain, kein Content-Delivery-Netzwerk.",
        "אין עוגיות. אין מעקב. אין מדידת קהל. שום שירות צד שלישי אינו נקרא מן הדפים שלכם: הגופנים והתמונות מוגשים מהדומיין הזה, לא מרשת הפצת תוכן.",
        "Cookieは使いません。トラッカーも使いません。アクセス解析もしません。ページから第三者のサービスを呼び出すことはありません。フォントと画像はこのドメインから配信され、コンテンツ配信ネットワークは使いません。",
        "没有 Cookie。没有追踪器。没有访问统计。您浏览的页面不会调用任何第三方服务：字体和图片由本域名提供，而不是由内容分发网络提供。",
    ]),
    // site
    ("Aucun délai de réponse. Ce projet est porté par une personne, et annoncer une permanence serait une promesse qu'un mois chargé briserait. Tout ce qui arrive est lu.", [
        "No guaranteed response time. One person carries this project, and announcing set hours would make a promise that a busy month would break. Everything that comes in is read.",
        "Ningún plazo de respuesta. Este proyecto lo lleva una sola persona, y anunciar un horario de atención sería una promesa que un mes cargado rompería. Todo lo que llega se lee.",
        "Keine Antwortfrist. Dieses Projekt trägt eine einzige Person, und feste Sprechzeiten anzukündigen wäre ein Versprechen, das ein voller Monat brechen würde. Alles, was ankommt, wird gelesen.",
        "אין התחייבות לזמן מענה. את הפרויקט הזה נושא אדם אחד, והכרזה על זמינות קבועה הייתה הבטחה שחודש עמוס היה מפר. כל מה שמגיע נקרא.",
        "返信期限はお約束しません。このプロジェクトは一人で運営しており、常時対応をうたえば、忙しい月には破られる約束になります。届いたものはすべて読みます。",
        "不承诺回复时限。这个项目由一个人承担，宣称随时有人值守，就是许下一个忙碌的月份便会打破的承诺。收到的每一封都会读。",
    ]),
    // site
    ("Aucune catégorie théologique protestante ou catholique, aucune catégorie philosophique grecque, aucune catégorie morale moderne n'entre dans une glose. Chacune se fonde exclusivement sur la sémantique hébraïque, le contexte proche-oriental et la logique fonctionnelle du cosmos. Et la règle a un corollaire opératoire : si une explication exige une catégorie extérieure, c'est le signal qu'elle est fausse.", [
        "No Protestant or Catholic theological category, no Greek philosophical category, no modern moral category enters a gloss. Each one rests exclusively on Hebrew semantics, the Near Eastern context and the functional logic of the cosmos. And the rule has an operational corollary: if an explanation requires an outside category, that is the signal it is wrong.",
        "Ninguna categoría teológica protestante o católica, ninguna categoría filosófica griega, ninguna categoría moral moderna entra en una glosa. Cada una se funda exclusivamente en la semántica hebrea, el contexto del Próximo Oriente y la lógica funcional del cosmos. Y la regla tiene un corolario operativo: si una explicación exige una categoría exterior, es la señal de que es falsa.",
        "Keine protestantische oder katholische theologische Kategorie, keine griechische philosophische Kategorie, keine moderne moralische Kategorie kommt in eine Glosse. Jede stützt sich ausschließlich auf die hebräische Semantik, den altorientalischen Kontext und die funktionale Logik des Kosmos. Und die Regel hat eine praktische Folgerung: Verlangt eine Erklärung eine äußere Kategorie, ist das das Zeichen, dass sie falsch ist.",
        "שום קטגוריה תאולוגית פרוטסטנטית או קתולית, שום קטגוריה פילוסופית יוונית, שום קטגוריה מוסרית מודרנית אינה נכנסת לביאור. כל ביאור נשען אך ורק על הסמנטיקה העברית, על ההקשר של המזרח הקדום ועל ההיגיון של התפקידים בקוסמוס. ולכלל יש נגזרת מעשית: אם הסבר דורש קטגוריה חיצונית, זה הסימן שהוא שגוי.",
        "プロテスタントやカトリックの神学の範疇、ギリシア哲学の範疇、現代の道徳の範疇は、どれも注解に入りません。どの注解も、ヘブライ語の意味論、古代オリエントの文脈、宇宙の機能的な論理だけに基づいています。そしてこの規則には実用的な系があります。ある説明が外の範疇を必要とするなら、それはその説明が誤っているしるしです。",
        "任何新教或天主教的神学范畴、任何希腊哲学范畴、任何现代道德范畴，都不进入注解。每条注解都只以希伯来语义、近东语境和宇宙的功能逻辑为根据。这条规则有一个实用的推论：一个解释若需要一个外来范畴，那就说明它错了。",
    ]),
    // site
    ("Aucune couleur n'est écrite en blanc ou noir en dur, et rien dans la configuration ne force le thème clair : l'application suit le système. La liseuse propose en plus quatre peaux — parchemin, clair, sombre, mystique.", [
        "No color is hard-coded as white or black, and nothing in the configuration forces the light theme: the app follows the system. The reading view also offers four themes — Parchment, Light, Dark, Mystique.",
        "Ningún color está fijado en blanco o negro en el código, y nada en la configuración fuerza el tema claro: la aplicación sigue al sistema. La vista de lectura ofrece además cuatro temas — Pergamino, Claro, Oscuro, Mystique.",
        "Keine Farbe ist fest als Weiß oder Schwarz hinterlegt, und nichts in der Konfiguration erzwingt das helle Design: Die App folgt dem System. Die Leseansicht bietet zusätzlich vier Designs — Pergament, Hell, Dunkel, Mystique.",
        "אף צבע לא מוגדר בקוד כלבן או כשחור, ושום דבר בתצורה לא כופה את ערכת הנושא הבהירה: האפליקציה עוקבת אחרי המערכת. בנוסף, תצוגת הקריאה מציעה ארבע ערכות מראה — קלף, בהיר, כהה, Mystique.",
        "白や黒をハードコードした色はひとつもなく、設定で明るいテーマを強制する箇所もありません。アプリはシステムの設定に従います。さらにリーダーでは、羊皮紙、ライト、ダーク、Mystiqueの4つのスキンを選べます。",
        "没有任何颜色被硬编码为白色或黑色，配置中也没有任何地方强制使用浅色主题：应用跟随系统设置。阅读器另外提供四种外观——羊皮纸、浅色、深色、Mystique。",
    ]),
    // site
    ("Aucune fiche pour « {0} ».", [
        "No entry for “{0}”.",
        "Ninguna ficha para «{0}».",
        "Kein Eintrag für „{0}“.",
        "אין ערך עבור ”{0}“.",
        "「{0}」に当てはまる項目はありません。",
        "没有与“{0}”相符的词条。",
    ]),
    // site
    ("Aucune fiche sous ce filtre.", [
        "No entry under this filter.",
        "Ninguna ficha con este filtro.",
        "Kein Eintrag unter diesem Filter.",
        "אין ערכים במסנן הזה.",
        "この絞り込みに当てはまる項目はありません。",
        "此筛选条件下没有词条。",
    ]),
    // site
    ("Aucune influence extérieure", [
        "No outside influence",
        "Ninguna influencia exterior",
        "Kein äußerer Einfluss",
        "שום השפעה מבחוץ",
        "外からの影響はいっさいない",
        "不受任何外来影响",
    ]),
    // site
    ("Aujourd'hui", [
        "Today",
        "Hoy",
        "Heute",
        "היום",
        "今日",
        "今天",
    ]),
    // site
    ("Avant le 13 août 2026, ces textes étaient dans le corpus, pas encore sur le site.", [
        "Before 13 August 2026, these texts were in the corpus, not yet on the website.",
        "Antes del 13 de agosto de 2026, estos textos estaban en el corpus, todavía no en el sitio.",
        "Vor dem 13. August 2026 standen diese Texte im Korpus, noch nicht auf der Website.",
        "לפני 13 באוגוסט 2026 הטקסטים האלה היו בקורפוס, עדיין לא באתר.",
        "2026年8月13日より前、これらの本文は公開データにはありましたが、まだサイトにはありませんでした。",
        "2026 年 8 月 13 日之前，这些经文已在语料中，但尚未上线网站。",
    ]),
    // app
    ("Bible", [
        "Bible",
        "Biblia",
        "Bibel",
        "תנ״ך",
        "聖書",
        "圣经",
    ]),
    // app
    ("Bio", [
        "Bio",
        "Biografía",
        "Bio",
        "ביוגרפיה",
        "自己紹介",
        "简介",
    ]),
    // site
    ("Brouillon", [
        "Draft",
        "Borrador",
        "Entwurf",
        "טיוטה",
        "草稿",
        "草稿",
    ]),
    // site
    ("Bêta publique", [
        "Public beta",
        "Beta pública",
        "Öffentliche Beta",
        "בטא ציבורית",
        "公開ベータ",
        "公开测试",
    ]),
    // site
    ("C'est aussi pourquoi les écarts sont écrits ici plutôt que tus : il est le premier à les rencontrer.", [
        "It is also why the gaps are written here rather than kept quiet: he is the first to run into them.",
        "Por eso también las carencias se escriben aquí en lugar de callarse: él es el primero en toparse con ellas.",
        "Deshalb werden die Lücken auch hier aufgeschrieben, statt verschwiegen zu werden: Er stößt als Erster auf sie.",
        "זו גם הסיבה שהפערים כתובים כאן ולא מוסתרים: הוא הראשון שנתקל בהם.",
        "不足をここに書き、黙っておかないのもそのためです。最初にそれにぶつかるのは作者自身だからです。",
        "这也是为什么这些差距写在这里，而不是闭口不提：他是第一个碰到它们的人。",
    ]),
    // site
    ("C'est ce qui aide le plus. La traduction est en cours, et une paire d'yeux de plus vaut mieux qu'une relecture de plus.", [
        "This helps the most. The translation is in progress, and one more pair of eyes is worth more than one more proofreading pass.",
        "Es lo que más ayuda. La traducción está en curso, y un par de ojos más vale más que una relectura más.",
        "Das hilft am meisten. Die Übersetzung ist im Gange, und ein weiteres Paar Augen ist mehr wert als ein weiterer Korrekturdurchgang.",
        "זה מה שעוזר הכי הרבה. התרגום בעבודה, וזוג עיניים נוסף שווה יותר מעוד הגהה.",
        "これがいちばん助かります。翻訳は進行中で、校正をもう一度重ねるより、もう一組の目のほうが役に立ちます。",
        "这是最有帮助的。翻译仍在进行中，多一双眼睛胜过多一次校对。",
    ]),
    // site
    ("C'est le mécanisme, et il n'a rien de violent : on garde le texte, on garde les fêtes, on garde le Temple — et l'on change la façon de penser ce qu'on garde. Voilà pourquoi la chose ne s'est vue de personne. Il n'y a pas eu de rupture à dater. Il y a eu une traduction, puis une école, puis un vocabulaire, puis un cadre.", [
        "That is the mechanism, and there is nothing violent about it: you keep the text, you keep the feasts, you keep the Temple — and you change the way you think about what you keep. That is why no one saw it happen. There was no rupture to date. There was a translation, then a school, then a vocabulary, then a frame.",
        "Ese es el mecanismo, y no tiene nada de violento: se conserva el texto, se conservan las fiestas, se conserva el Templo — y se cambia la manera de pensar lo que se conserva. Por eso nadie lo vio. No hubo ruptura que fechar. Hubo una traducción, luego una escuela, luego un vocabulario, luego un marco.",
        "Das ist der Mechanismus, und er hat nichts Gewaltsames: Man behält den Text, man behält die Feste, man behält den Tempel — und man ändert die Art, wie man das Behaltene denkt. Deshalb hat es niemand gesehen. Es gab keinen Bruch zu datieren. Es gab eine Übersetzung, dann eine Schule, dann einen Wortschatz, dann einen Rahmen.",
        "זה המנגנון, ואין בו שום אלימות: שומרים את הכתוב, שומרים את החגים, שומרים את המקדש – ומשנים את הדרך לחשוב על מה ששומרים. לכן איש לא ראה את הדבר. לא היה שבר שאפשר לתארך. היה תרגום, אחר כך בית ספר, אחר כך אוצר מילים, אחר כך מסגרת.",
        "これが仕組みであり、そこに暴力的なところは何もありません。本文は残し、祭りは残し、神殿は残す — そして残したものを考える仕方を変えるのです。だから誰にも見えなかったのです。年代を定められる断絶はありませんでした。一つの翻訳があり、次に学校が、次に語彙が、次に枠組みがありました。",
        "机制就是这样，毫无暴力可言：保留文本，保留节期，保留圣殿——却改变了思考所保留之物的方式。所以没有人看见这件事。没有可以断代的决裂。先有一个译本，然后是一种教育，然后是一套词汇，然后是一个框架。",
    ]),
    // site
    ("C'est le reproche le plus fréquent, et il est légitime : laisser des mots en hébreu ressemble à de l'obscurantisme, ou à une façon de se rendre intéressant. La réponse tient en une observation.", [
        "It is the most frequent objection, and it is legitimate: leaving words in Hebrew looks like obscurantism, or like a way of making oneself interesting. The answer fits in one observation.",
        "Es el reproche más frecuente, y es legítimo: dejar palabras en hebreo parece oscurantismo, o una manera de hacerse el interesante. La respuesta cabe en una observación.",
        "Es ist der häufigste Vorwurf, und er ist berechtigt: Wörter auf Hebräisch stehen zu lassen sieht nach Obskurantismus aus oder nach einem Mittel, sich interessant zu machen. Die Antwort passt in eine Beobachtung.",
        "זו הביקורת הנפוצה ביותר, והיא לגיטימית: להשאיר בתרגום מילים בעברית נראה כמו ערפול מכוון, או כמו דרך לעשות רושם. התשובה נשענת על הבחנה אחת.",
        "これは最もよく聞かれる非難で、もっともなものです。語をヘブライ語のまま残すのは、蒙昧主義か、気を引くためのやり方に見えます。答えは一つの観察に尽きます。",
        "这是最常听到的批评，也是正当的：把词留在希伯来语里，看上去像蒙昧主义，或是故弄玄虚。回答只需一个观察。",
    ]),
    // site
    ("C'est pourquoi la fiche Mac porte **une case de moins** : le serveur d'Apple rend huit attributs pour le Mac et neuf pour l'iPhone et l'iPad. La case du texte agrandi n'y existe pas. **Ce n'est pas un manque de l'application**, et ce n'est pas nous qui le disons : c'est ce que répond son interface de publication.", [
        "That is why the Mac listing has **one box fewer**: Apple's server returns eight attributes for the Mac and nine for iPhone and iPad. The Larger Text box does not exist there. **This is not a shortcoming of the app**, and we are not the ones saying so: it is what its publishing interface returns.",
        "Por eso la ficha de Mac tiene **una casilla menos**: el servidor de Apple devuelve ocho atributos para Mac y nueve para iPhone y iPad. La casilla de Texto más grande no existe allí. **No es una carencia de la aplicación**, y no somos nosotros quienes lo decimos: es lo que responde su interfaz de publicación.",
        "Deshalb hat die Mac-Seite **ein Feld weniger**: Apples Server liefert acht Attribute für den Mac und neun für iPhone und iPad. Das Feld „Größerer Text“ gibt es dort nicht. **Das ist kein Mangel der App**, und nicht wir sagen das: Es ist die Antwort ihrer Veröffentlichungsschnittstelle.",
        "לכן בדף של Mac יש **תיבה אחת פחות**: השרת של Apple מחזיר שמונה מאפיינים ל־Mac ותשעה ל־iPhone ול־iPad. התיבה של טקסט גדול יותר לא קיימת שם. **זה לא חיסרון של האפליקציה**, ולא אנחנו אומרים את זה: זו התשובה של ממשק הפרסום עצמו.",
        "そのため、Mac版のページには**項目が1つ少なく**なっています。Appleのサーバーは、Mac向けに8つ、iPhoneとiPad向けに9つの属性を返します。Macには「さらに大きな文字」の項目がありません。**アプリに欠けているわけではありません**。そう言っているのは私たちではなく、公開用インターフェイスそのものの回答です。",
        "因此，Mac 版页面**少一项**：Apple 的服务器为 Mac 返回八个属性，为 iPhone 和 iPad 返回九个。那里根本没有“更大字体”这一项。**这不是应用的缺失**，也不是我们这么说：这是其发布接口给出的答复。",
    ]),
    // site
    ("C'est pourquoi une réalité qui fonctionne autrement mérite un nom à elle. Nommer, dans ce cadre, n'est pas une commodité de vocabulaire — c'est le geste qui fait exister.", [
        "That is why a reality that works differently deserves a name of its own. Naming, in this frame, is not a convenience of vocabulary — it is the gesture that brings into existence.",
        "Por eso una realidad que funciona de otro modo merece un nombre propio. Nombrar, en este marco, no es una comodidad de vocabulario — es el gesto que hace existir.",
        "Deshalb verdient eine Wirklichkeit, die anders funktioniert, einen eigenen Namen. Benennen ist in diesem Rahmen keine Bequemlichkeit des Wortschatzes — es ist die Geste, die existieren lässt.",
        "לכן מציאות שפועלת אחרת ראויה לשם משלה. לקרוא בשם, במסגרת הזאת, אינו נוחות של אוצר מילים – זו התנועה שמביאה לקיום.",
        "だから、別の仕方で働く現実には、それ自身の名がふさわしいのです。この枠組みで名づけることは、語彙の便宜ではありません — 存在させる行為です。",
        "所以，一个以别样方式运作的实在，配得上一个属于它自己的名字。在这个框架里，命名不是词汇上的方便——是使之存在的动作。",
    ]),
    // site
    ("C'est très exactement ce que le français ne sait pas faire. {{Řūaḥ|ruaḥ}} est souffle, vent et esprit — non pas tour à tour selon le passage, mais les trois *ensemble*, indissociablement. Quand le texte dit que le {{Řūaḥ|ruaḥ}} d'{{ʾĔlohīm|ʾelohim}} couvait la face des eaux, il dit un vent qui souffle et une présence qui agit, dans le même mot et sans les distinguer. Le traducteur doit choisir. Choisir, ici, c'est amputer.", [
        "This is exactly what English cannot do. {{Řūaḥ|ruaḥ}} is breath, wind and spirit — not by turns depending on the passage, but all three *together*, inseparably. When the text says that the {{Řūaḥ|ruaḥ}} of {{ʾĔlohīm|ʾelohim}} was brooding over the face of the waters, it says a wind that blows and a presence that acts, in the same word and without distinguishing them. The translator has to choose. To choose, here, is to amputate.",
        "Es exactamente lo que el español no sabe hacer. {{Řūaḥ|ruaḥ}} es aliento, viento y espíritu — no por turnos según el pasaje, sino los tres *juntos*, indisociablemente. Cuando el texto dice que el {{Řūaḥ|ruaḥ}} de {{ʾĔlohīm|ʾelohim}} incubaba sobre la faz de las aguas, dice un viento que sopla y una presencia que actúa, en la misma palabra y sin distinguirlos. El traductor tiene que elegir. Elegir, aquí, es amputar.",
        "Genau das kann das Deutsche nicht. {{Řūaḥ|ruaḥ}} ist Atem, Wind und Geist — nicht abwechselnd je nach Stelle, sondern alle drei *zugleich*, untrennbar. Wenn der Text sagt, dass der {{Řūaḥ|ruaḥ}} von {{ʾĔlohīm|ʾelohim}} über der Fläche der Wasser brütete, sagt er einen Wind, der weht, und eine Gegenwart, die wirkt, im selben Wort und ohne sie zu unterscheiden. Der Übersetzer muss wählen. Wählen heißt hier amputieren.",
        "זה בדיוק מה שהצרפתית אינה יודעת לעשות. {{Řūaḥ|ruaḥ}} (<<רוּחַ>>) היא נשימה, רוח נושבת ונוכחות פועלת – לא לסירוגין לפי הקטע, אלא שלושתן *יחד*, בלי הפרדה. כשהכתוב אומר שה־{{Řūaḥ|ruaḥ}} (<<רוּחַ>>) של {{ʾĔlohīm|ʾelohim}} (<<אֱלֹהִים>>) מרחפת על פני המים, הוא אומר רוח שנושבת ונוכחות שפועלת, באותה מילה ובלי להבחין ביניהן. המתרגם חייב לבחור. לבחור, כאן, פירושו לקטוע.",
        "これこそ日本語にできないことです。{{Řūaḥ|ruaḥ}}（ルーァʿㇵ）は息であり、風であり、霊です — 箇所によって交互にではなく、三つが*同時に*、切り離せずに。本文が{{ʾĔlohīm|ʾelohim}}（エ˘ロ゚ヒーㇺ）の{{Řūaḥ|ruaḥ}}（ルーァʿㇵ）が水の面の上で羽ばたくように動いていたと言うとき、それは吹く風と働いているものとを、一つの語で、区別せずに言っています。訳す人は選ばなければなりません。ここで選ぶとは、切り落とすことです。",
        "这恰恰是中文做不到的。{{Řūaḥ|ruaḥ}}（噜¯娅合） 是气息、风和灵——不是依经文轮流是其中一个，而是三者*同时*，不可分离。文本说 {{ʾĔlohīm|ʾelohim}}（艾˘罗熙¯姆） 的 {{Řūaḥ|ruaḥ}}（噜¯娅合） 孵育在水面上时，它说的是一阵吹着的风和一个行动着的临在，在同一个词里，不加区分。译者必须选。在这里，选择就是截肢。",
    ]),
    // site
    ("C'est un Temple.", [
        "It is a Temple.",
        "Es un Templo.",
        "Er ist ein Tempel.",
        "הוא מקדש.",
        "それは神殿だ。",
        "它是圣殿。",
    ]),
    // site
    ("C'est une question grecque. Elle a un âge, un lieu, des auteurs. Et elle a laissé ses mots dans notre langue, si profondément qu'on les prend pour des outils neutres. *Substance* — ce qui se tient dessous, le socle qui reste quand tout le reste change. *Essence* — ce que la chose est en elle-même. *Matière* et *forme*. *Âme* et *corps*, deux substances de nature différente logées l'une dans l'autre.", [
        "It is a Greek question. It has an age, a place, authors. And it has left its words in our language, so deeply that we take them for neutral tools. *Substance* — what stands underneath, the base that remains when everything else changes. *Essence* — what the thing is in itself. *Matter* and *form*. *Soul* and *body*, two substances of different natures lodged one inside the other.",
        "Es una pregunta griega. Tiene una edad, un lugar, unos autores. Y ha dejado sus palabras en nuestra lengua, tan hondo que las tomamos por herramientas neutras. *Sustancia* — lo que está debajo, el zócalo que permanece cuando todo lo demás cambia. *Esencia* — lo que la cosa es en sí misma. *Materia* y *forma*. *Alma* y *cuerpo*, dos sustancias de naturaleza distinta alojadas la una en la otra.",
        "Es ist eine griechische Frage. Sie hat ein Alter, einen Ort, Urheber. Und sie hat ihre Wörter in unserer Sprache hinterlassen, so tief, dass wir sie für neutrale Werkzeuge halten. *Substanz* — das, was darunter steht, der Sockel, der bleibt, wenn sich alles andere ändert. *Essenz* — das, was das Ding an sich selbst ist. *Materie* und *Form*. *Seele* und *Leib*, zwei Substanzen verschiedener Natur, die eine in der anderen untergebracht.",
        "זו שאלה יוונית. יש לה גיל, מקום, מחברים. והיא נסעה עם השפה: מילותיה הגיעו גם אל העברית, דרך תרגומי הפילוסופיה בימי הביניים, רובם מערבית – מילים ישנות קיבלו שם משמעות חדשה – ונטמעו בה עמוק כל כך שמתייחסים אליהן ככלים ניטרליים. *סובסטנציה* – בעברית של הפילוסופים \"עצם\", בלטינית \"מה שעומד מתחת\", הבסיס שנשאר כשכל השאר משתנה. *מהות* – מה שהדבר הוא כשלעצמו. *חומר* ו*צורה*. *גוף* ו*נפש*, שתי סובסטנציות שונות בטבען, האחת שוכנת בתוך השנייה.",
        "これはギリシアの問いです。年代があり、場所があり、書き手がいます。そしてこの問いは私たちの言葉に語を残しました。あまりに深く入り込んだので、中立な道具だと思われているほどです。*実体* — 下に立つもの、ほかのすべてが変わっても残る土台。*本質* — そのもの自体が何であるか。*質料*と*形相*。*魂*と*体*、本性の異なる二つの実体が、一方が他方の中に宿っている。",
        "这是一个希腊的问题。它有年代，有地点，有作者。它把它的词语留在了我们的语言里，留得那么深，以致我们把它们当成中立的工具。*实体*——立于下面的东西，其余一切都变了还留下的底座。*本质*——事物本身是什么。*质料*和*形式*。*灵魂*和*身体*，两种本性不同的实体，一个住在另一个里面。",
    ]),
    // site
    ("Car une ontologie n'est pas une opinion sur le monde. C'est ce qui décide quelles opinions sont seulement *formulables*. Elle se tient en amont du vrai et du faux : elle fixe ce qui compte comme une chose, comme un événement, comme une cause — et ce qui, dit dans ses termes, n'a tout simplement aucun sens.", [
        "For an ontology is not an opinion about the world. It is what decides which opinions are even *formulable*. It stands upstream of true and false: it fixes what counts as a thing, as an event, as a cause — and what, said in its terms, simply makes no sense at all.",
        "Porque una ontología no es una opinión sobre el mundo. Es lo que decide qué opiniones son siquiera *formulables*. Se sitúa antes de lo verdadero y lo falso: fija lo que cuenta como una cosa, como un acontecimiento, como una causa — y lo que, dicho en sus términos, sencillamente no tiene ningún sentido.",
        "Denn eine Ontologie ist keine Meinung über die Welt. Sie entscheidet, welche Meinungen überhaupt *formulierbar* sind. Sie steht vor Wahr und Falsch: Sie legt fest, was als Ding, als Ereignis, als Ursache gilt — und was, in ihren Begriffen gesagt, schlicht keinen Sinn ergibt.",
        "כי אונטולוגיה אינה דעה על העולם. היא מה שקובע אילו דעות בכלל *אפשר לנסח*. היא עומדת לפני האמת והשקר: היא קובעת מה נחשב לדבר, לאירוע, לסיבה – ומה, כשאומרים אותו במונחיה, פשוט אין לו שום מובן.",
        "存在論は、世界についての意見ではないからです。どの意見が*言葉にできる*かを決めるものです。真と偽より手前にあって、何が一つのもの、一つの出来事、一つの原因として数えられるかを定めます — そして、その言葉で言うと、まったく意味をなさないものも。",
        "因为本体论不是对世界的一种看法。它决定哪些看法*说得出来*。它站在真与假的上游：它规定什么算一个事物、一个事件、一个原因——以及什么用它的话说出来，根本毫无意义。",
    ]),
    // site
    ("Ce document dit ce qui est collecté, pourquoi, où c'est conservé et comment le faire effacer. Il vaut pour le site `ontbible.com` et pour l'application La Bible ONT.", [
        "This document says what is collected, why, where it is stored, and how to have it erased. It applies to the `ontbible.com` site and to the ONT Bible app.",
        "Este documento dice qué se recopila, por qué, dónde se conserva y cómo hacerlo borrar. Se aplica al sitio `ontbible.com` y a la aplicación La Biblia ONT.",
        "Dieses Dokument sagt, was erhoben wird, warum, wo es gespeichert wird und wie Sie es löschen lassen. Es gilt für die Website `ontbible.com` und für die ONT-Bibel-App.",
        "מסמך זה מפרט מה נאסף, מדוע, היכן הוא נשמר ואיך למחוק אותו. הוא חל על האתר `ontbible.com` ועל האפליקציה התנ״ך ONT.",
        "この文書は、何を収集するのか、なぜか、どこに保存するのか、どうすれば削除できるのかを説明します。サイト `ontbible.com` とアプリ「ONT聖書」に適用されます。",
        "本文件说明收集哪些数据、为什么收集、保存在哪里，以及如何删除。它适用于网站 `ontbible.com` 和 ONT圣经应用。",
    ]),
    // site
    ("Ce livre n'a pas encore été restitué.", [
        "This book has not been restored yet.",
        "Este libro aún no ha sido restituido.",
        "Dieses Buch ist noch nicht wiederhergestellt.",
        "הספר הזה עוד לא שוחזר.",
        "この書はまだ復元されていません。",
        "此书尚未复原。",
    ]),
    // site
    ("Ce livre n'est pas encore là", [
        "This book is not here yet",
        "Este libro aún no está aquí",
        "Dieses Buch ist noch nicht da",
        "הספר הזה עוד לא כאן",
        "この書はまだありません",
        "此书尚未上线",
    ]),
    // site
    ("Ce n'est pas de la nostalgie, et ce n'est pas une croyance qu'on demande d'adopter. C'est ce qui rend le travail possible. La mécanique est encore là, intacte et vérifiable : la parole qui accomplit, le {{Shém|shem}} qui charge celui qui le porte, la racine de trois lettres qui tient un champ entier de sens. On ne ressuscite pas une langue perdue — on lit ce qui reste, et ce qui reste suffit.", [
        "This is not nostalgia, and it is not a belief we ask you to adopt. It is what makes the work possible. The mechanics are still there, intact and verifiable: the speech that accomplishes, the {{Shém|shem}} that charges the one who bears it, the three-letter root that holds a whole field of meaning. One does not resurrect a lost language — one reads what remains, and what remains is enough.",
        "No es nostalgia, y no es una creencia que se le pida adoptar. Es lo que hace posible el trabajo. La mecánica sigue ahí, intacta y verificable: la palabra que cumple, el {{Shém|shem}} que carga a quien lo lleva, la raíz de tres letras que sostiene todo un campo de sentido. No se resucita una lengua perdida — se lee lo que queda, y lo que queda basta.",
        "Das ist keine Nostalgie, und es ist kein Glaube, den Sie annehmen sollen. Es ist das, was die Arbeit möglich macht. Die Mechanik ist noch da, unversehrt und überprüfbar: das Wort, das vollbringt, der {{Shém|shem}}, der den, der ihn trägt, in die Pflicht nimmt, die Wurzel aus drei Buchstaben, die ein ganzes Bedeutungsfeld hält. Man erweckt keine verlorene Sprache wieder — man liest, was bleibt, und was bleibt, genügt.",
        "אין זו נוסטלגיה, ואין זו אמונה שמבקשים לאמץ. זה מה שמאפשר את העבודה. המכניקה עדיין שם, שלמה וניתנת לבדיקה: הדיבור שעושה את מה שהוא אומר, ה־{{Shém|shem}} (<<שֵׁם>>) שמטיל משימה על מי שנושא אותו, השורש בן שלוש האותיות שמחזיק שדה משמעות שלם. את השפה שאבדה לא מחיים – קוראים את מה שנשאר, ומה שנשאר מספיק.",
        "これは郷愁ではありません。受け入れるよう求められる信仰でもありません。この仕事を可能にしているものです。仕組みはまだそこにあり、損なわれず、確かめることができます。成し遂げる言葉、それを担う者に務めを負わせる{{Shém|shem}}（シェーㇺ）、意味の場を丸ごと保つ三文字の語根。失われた言語をよみがえらせるのではありません — 残っているものを読むのです。そして残っているもので足ります。",
        "这不是怀旧，也不是要人接受的一种信仰。这是让这项工作成为可能的东西。机制还在那里，完好，可以查证：成就所说之事的话语，把担子放在承载者身上的 {{Shém|shem}}（谢姆），撑起一整个意义场的三字母词根。我们不是复活一种失传的语言——我们读留下来的，而留下来的就够了。",
    ]),
    // site
    ("Ce n'est pas une imposition de théologie moderne sur le texte ancien.", [
        "It is not an imposition of modern theology on the ancient text.",
        "No es una imposición de teología moderna sobre el texto antiguo.",
        "Sie zwingt dem alten Text keine moderne Theologie auf.",
        "אין זו כפייה של תאולוגיה מודרנית על הטקסט העתיק.",
        "古代の本文に現代の神学を押しつけるものではない。",
        "它不是把现代神学强加于古代文本。",
    ]),
    // site
    ("Ce n'est pas une intuition isolée. C'est le paradigme du Temple cosmique, documenté dans tout le Proche-Orient ancien, et travaillé notamment par John H. Walton dans *The Lost World of Genesis One*. Plusieurs récits d'inauguration de temples de la région suivent une structure voisine ; Walton y lit sept jours, l'installation des fonctions, puis la venue de la divinité qui y prend son repos. Le septième jour n'est pas une récupération après l'effort — c'est l'entrée en résidence.", [
        "This is not an isolated intuition. It is the paradigm of the cosmic Temple, documented throughout the ancient Near East, and developed notably by John H. Walton in *The Lost World of Genesis One*. Several temple inauguration accounts of the region follow a similar structure; Walton reads in them seven days, the installation of functions, then the coming of the deity who takes up rest there. The seventh day is not recovery after effort — it is the entry into residence.",
        "No es una intuición aislada. Es el paradigma del Templo cósmico, documentado en todo el Próximo Oriente antiguo, y trabajado en particular por John H. Walton en *The Lost World of Genesis One*. Varios relatos de inauguración de templos de la región siguen una estructura cercana; Walton lee en ellos siete días, la instalación de las funciones, luego la llegada de la divinidad que toma allí su reposo. El séptimo día no es una recuperación tras el esfuerzo — es la entrada en residencia.",
        "Das ist keine vereinzelte Intuition. Es ist das Paradigma des kosmischen Tempels, im ganzen Alten Orient belegt und namentlich von John H. Walton in *The Lost World of Genesis One* erarbeitet. Mehrere Berichte von Tempeleinweihungen der Region folgen einer ähnlichen Struktur; Walton liest darin sieben Tage, die Einsetzung der Funktionen, dann das Kommen der Gottheit, die dort ihre Ruhe nimmt. Der siebte Tag ist keine Erholung nach der Anstrengung — er ist der Einzug in die Residenz.",
        "אין זו אינטואיציה בודדת. זו הפרדיגמה של המקדש הקוסמי, המתועדת בכל המזרח הקדום, ושנחקרה בין היתר בידי ג'ון ה. וולטון ב־*The Lost World of Genesis One*. כמה מסיפורי חנוכת המקדשים באזור הולכים לפי מבנה קרוב; וולטון קורא בהם שבעה ימים, הצבת התפקידים, ואחר כך בואה של האלוהות, שמוצאת בו מנוחה. היום השביעי אינו התאוששות אחרי מאמץ – זו הכניסה לשכון בו.",
        "これは孤立した直観ではありません。宇宙の神殿という範型で、古代オリエント全域で記録されており、とりわけJohn H. Waltonが*The Lost World of Genesis One*で論じています。この地域の神殿奉献の物語のいくつかは、よく似た構造に従います。Waltonはそこに、七日間、機能の設置、そして神がそこに来て休むこと。七日目は労働の後の回復ではありません — 住まいに入ることです。",
        "这不是一个孤立的直觉。这是宇宙圣殿的范式，在整个古代近东都有记录，John H. Walton 在 *The Lost World of Genesis One* 中尤其作了阐述。这一地区的若干圣殿落成记述遵循相近的结构；Walton 从中读出七天，功能的设立，然后神明降临，在其中安息。第七天不是劳累之后的恢复——而是入住。",
    ]),
    // site
    ("Ce n'est pas une panne. {0} livres sur {1} sont traduits, et une unité qui n'a pas été relue le dit — c'est délibéré. Le sommaire du [corpus]({2}) montre ce qui se lit aujourd'hui.", [
        "This is not an outage. {0} of {1} books are translated, and a unit that has not been reviewed says so — this is deliberate. The table of contents of the [corpus]({2}) shows what can be read today.",
        "No es una avería. {0} de {1} libros están traducidos, y una unidad que no ha sido revisada lo indica — es deliberado. El índice del [corpus]({2}) muestra lo que se puede leer hoy.",
        "Das ist keine Störung. {0} von {1} Büchern sind übersetzt, und eine Einheit, die nicht geprüft wurde, sagt es — das ist gewollt. Das Inhaltsverzeichnis des [Korpus]({2}) zeigt, was sich heute lesen lässt.",
        "זו אינה תקלה. {0} ספרים מתוך {1} תורגמו, ויחידה שלא עברה הגהה אומרת זאת — זה מכוון. תוכן העניינים של [הכתבים]({2}) מראה מה אפשר לקרוא היום.",
        "不具合ではありません。{1}書のうち{0}書が翻訳済みで、まだ校閲されていない単位にはそう表示されます。これは意図的です。[書物]({2})の目次で、いま読めるものを確認できます。",
        "这不是故障。{1}卷书中已译出{0}卷，尚未校阅的单元会注明这一点——这是有意为之。[语料]({2})目录列出了现在可以读的内容。",
    ]),
    // site
    ("Ce n'est pas une paraphrase libre.", [
        "It is not a free paraphrase.",
        "No es una paráfrasis libre.",
        "Sie ist keine freie Paraphrase.",
        "אין זו פרפרזה חופשית.",
        "自由な言い換えではない。",
        "它不是随意的意译改写。",
    ]),
    // site
    ("Ce n'est pas une réfutation d'autres traductions. L'ONT affirme, il ne polémique pas.", [
        "It is not a refutation of other translations. The ONT states its case; it does not argue.",
        "No es una refutación de otras traducciones. La ONT expone, no polemiza.",
        "Sie ist keine Widerlegung anderer Übersetzungen. Die ONT sagt, was sie sagt; sie polemisiert nicht.",
        "אין זו הפרכה של תרגומים אחרים. ONT אומר את דבריו, ואינו מתפלמס.",
        "他の翻訳への反駁ではない。ONTは述べる。論争はしない。",
        "它不是对其他译本的驳斥。ONT只作陈述，不作论争。",
    ]),
    // site
    ("Ce n'est pas une traduction confessionnelle — ni protestante, ni catholique, ni juive.", [
        "It is not a confessional translation — neither Protestant, nor Catholic, nor Jewish.",
        "No es una traducción confesional — ni protestante, ni católica, ni judía.",
        "Sie ist keine konfessionelle Übersetzung — weder evangelisch noch katholisch noch jüdisch.",
        "אין זה תרגום של זרם דתי מסוים — לא פרוטסטנטי, לא קתולי ולא יהודי.",
        "宗派の翻訳ではない——プロテスタントのものでも、カトリックのものでも、ユダヤ教のものでもない。",
        "它不是宗派译本——既非新教的，也非天主教的，也非犹太教的。",
    ]),
    // site
    ("Ce n'est pas une traduction littéraliste mot à mot.", [
        "It is not a word-for-word literalist translation.",
        "No es una traducción literalista palabra por palabra.",
        "Sie ist keine wörtliche Übersetzung Wort für Wort.",
        "אין זה תרגום מילולי מילה במילה.",
        "一語一語の逐語訳ではない。",
        "它不是逐字逐句的字面直译。",
    ]),
    // site
    ("Ce ne sont pas des nuances de traduction. Dans chaque cas, le mot d'arrivée porte une ontologie que le mot de départ n'a pas — et c'est le mot d'arrivée que nous avons hérité.", [
        "These are not nuances of translation. In each case, the word of arrival carries an ontology that the word of departure does not have — and it is the word of arrival that we have inherited.",
        "No son matices de traducción. En cada caso, la palabra de llegada lleva una ontología que la palabra de partida no tiene — y es la palabra de llegada la que hemos heredado.",
        "Das sind keine Übersetzungsnuancen. In jedem Fall trägt das Zielwort eine Ontologie, die das Ausgangswort nicht hat — und geerbt haben wir das Zielwort.",
        "אין אלה דקויות של תרגום. בכל אחד מן המקרים, מילת היעד נושאת אונטולוגיה שאין במילת המקור – ומילת היעד היא שעברה בירושה.",
        "これは訳のニュアンスの問題ではありません。どの場合も、行き着いた語は、出発の語が持たない存在論を担っています — そして私たちが受け継いだのは、行き着いた語のほうです。",
        "这些不是翻译上的细微差别。每一个例子里，到达的词都带着一种出发的词所没有的本体论——而我们继承下来的，正是到达的词。",
    ]),
    // site
    ("Ce passage n'a pas encore été restitué.", [
        "This passage has not been restored yet.",
        "Este pasaje aún no ha sido restituido.",
        "Diese Stelle ist noch nicht wiederhergestellt.",
        "הקטע הזה עוד לא שוחזר.",
        "この箇所はまだ復元されていません。",
        "这段经文尚未复原。",
    ]),
    // site
    ("Ce passage n'est pas encore là", [
        "This passage is not here yet",
        "Este pasaje aún no está aquí",
        "Diese Stelle ist noch nicht da",
        "הקטע הזה עוד לא כאן",
        "この箇所はまだありません",
        "这段经文尚未上线",
    ]),
    // site
    ("Ce qu'on ne promet pas", [
        "What we do not promise",
        "Lo que no prometemos",
        "Was wir nicht versprechen",
        "מה שאיננו מבטיחים",
        "お約束しないこと",
        "我们不承诺的事",
    ]),
    // site
    ("Ce que ce verset vous dit…", [
        "What this verse tells you…",
        "Lo que este versículo le dice…",
        "Was dieser Vers Ihnen sagt …",
        "מה הפסוק הזה אומר לך…",
        "この節があなたに語ること…",
        "这节经文对您说了什么…",
    ]),
    // site
    ("Ce que l'ONT n'est pas", [
        "What the ONT is not",
        "Lo que la ONT no es",
        "Was die ONT nicht ist",
        "מה ONT איננו",
        "ONTではないもの",
        "ONT 不是什么",
    ]),
    // site
    ("Ce que l'app fait, et que le site ne fait pas", [
        "What the app does, and the site doesn't",
        "Lo que la app hace, y el sitio no",
        "Was die App kann und die Website nicht",
        "מה שהאפליקציה עושה, והאתר לא",
        "アプリにできて、サイトにできないこと",
        "应用能做而网站不能做的",
    ]),
    // site
    ("Ce que l'application et le site tiennent, ce qui est en cours, et les deux écarts mesurés — avec leurs chiffres.", [
        "What the app and the site deliver, what is in progress, and the two measured gaps — with their figures.",
        "Lo que la aplicación y el sitio cumplen, lo que está en curso y las dos carencias medidas — con sus cifras.",
        "Was App und Website einhalten, was in Arbeit ist, und die zwei gemessenen Lücken — mit ihren Zahlen.",
        "מה שהאפליקציה והאתר עומדים בו, מה שנמצא בעבודה, ושני הפערים שנמדדו — עם המספרים שלהם.",
        "アプリとサイトが満たしていること、対応中のこと、そして測定した2つの不足——その数値とともに。",
        "应用和网站已经做到的、正在进行的，以及测得的两处差距——附上数据。",
    ]),
    // site
    ("Ce que l'arbre propose n'est donc pas un supplément de connaissances. C'est une autre manière de connaître : se placer *au-dessus* de l'ordre pour le juger de façon autonome, au lieu d'y participer. Séparer, catégoriser, statuer depuis une position surplombante.", [
        "What the tree offers is therefore not an addition of knowledge. It is another way of knowing: placing oneself *above* the order to judge it autonomously, instead of taking part in it. Separating, categorizing, ruling from an overhanging position.",
        "Lo que el árbol propone no es, pues, un suplemento de conocimientos. Es otra manera de conocer: situarse *por encima* del orden para juzgarlo de forma autónoma, en lugar de participar en él. Separar, categorizar, dictaminar desde una posición dominante.",
        "Was der Baum anbietet, ist also kein Mehr an Kenntnissen. Es ist eine andere Art zu erkennen: sich *über* die Ordnung zu stellen, um sie eigenmächtig zu beurteilen, statt an ihr teilzuhaben. Trennen, kategorisieren, von einer überragenden Position aus entscheiden.",
        "מה שהעץ מציע אינו אפוא תוספת ידע. זו דרך אחרת לדעת: לעמוד *מעל* הסדר כדי לשפוט אותו באופן עצמאי, במקום להשתתף בו. להפריד, לסווג, לפסוק מעמדה של מי שמשקיף מלמעלה.",
        "だから木が差し出すのは、知識の上乗せではありません。もう一つの知り方です。秩序に参与する代わりに、自分だけで裁くために、秩序の*上*に身を置くこと。上に立つ位置から、切り分け、範疇に分け、判定すること。",
        "所以那棵树提供的不是多一些知识。而是另一种认识方式：把自己放在秩序*之上*，自主地评判它，而不是参与其中。从居高临下的位置去分隔、归类、裁定。",
    ]),
    // site
    ("Ce que l'hébreu dit directement. Rien d'ajouté.", [
        "What the Hebrew says directly. Nothing added.",
        "Lo que el hebreo dice directamente. Nada añadido.",
        "Was das Hebräische unmittelbar sagt. Nichts hinzugefügt.",
        "מה שהעברית אומרת ישירות. דבר לא נוסף.",
        "ヘブライ語がそのまま語ること。何も足していません。",
        "希伯来文直接说出的。不添一字。",
    ]),
    // app
    ("Ce que le Qahal a retenu", [
        "What the Qahal kept",
        "Lo que el Qahal retuvo",
        "Was der Qahal festgehalten hat",
        "מה שהקהל שמר",
        "カハルが選んだもの",
        "卡哈尔所留存的",
    ]),
    // site
    ("Ce que le champ sémantique hébreu portait pour son lecteur, et que le français perd. Elle explicite l'implicite ; elle n'invente pas.", [
        "What the Hebrew semantic field carried for its reader, and French loses. It makes the implicit explicit; it does not invent.",
        "Lo que el campo semántico hebreo llevaba para su lector, y que el francés pierde. Hace explícito lo implícito; no inventa.",
        "Was das hebräische Bedeutungsfeld für seinen Leser trug und was das Französische verliert. Sie macht das Mitgemeinte ausdrücklich; sie erfindet nichts.",
        "מה שהשדה הסמנטי העברי נשא לקוראו, והצרפתית מאבדת. הביאור מפרש את המשתמע; הוא אינו ממציא.",
        "ヘブライ語の意味の広がりが読み手に運んでいたもので、フランス語では失われるもの。暗黙のものを明らかにするだけで、何も作り出しません。",
        "希伯来语义场为其读者所承载、而法语丢失的内容。注解把隐含的说明白，不作任何杜撰。",
    ]),
    // app
    ("Ce que le corpus en fait", [
        "What the corpus makes of it",
        "Lo que el corpus hace de ello",
        "Was das Korpus daraus macht",
        "מה הקורפוס עושה בזה",
        "本文全体での用い方",
        "语料中的用法",
    ]),
    // app
    ("Ce que le mot dit", [
        "What the word says",
        "Lo que dice la palabra",
        "Was das Wort sagt",
        "מה המילה אומרת",
        "この語が語ること",
        "这个词说了什么",
    ]),
    // site
    ("Ce que le mot « ontologie » attrape", [
        "What the word “ontology” catches",
        "Lo que atrapa la palabra «ontología»",
        "Was das Wort „Ontologie“ erfasst",
        "מה המילה \"אונטולוגיה\" תופסת",
        "「存在論」という言葉がとらえるもの",
        "“本体论”这个词抓住的是什么",
    ]),
    // app
    ("Ce que le pluriel dit", [
        "What the plural says",
        "Lo que dice el plural",
        "Was der Plural sagt",
        "מה צורת הרבים אומרת",
        "複数形が語ること",
        "复数说了什么",
    ]),
    // site
    ("Ce que le site et l'app collectent, et ce qu'ils ne collectent pas. Aucun traceur sur le site ; sur l'app, le strict nécessaire à la synchronisation.", [
        "What the site and the app collect, and what they do not. No trackers on the site; in the app, the bare minimum needed for sync.",
        "Lo que el sitio y la aplicación recopilan, y lo que no. Ningún rastreador en el sitio; en la aplicación, lo estrictamente necesario para la sincronización.",
        "Was Website und App erheben und was nicht. Keine Tracker auf der Website; in der App nur das für die Synchronisierung unbedingt Nötige.",
        "מה האתר והאפליקציה אוספים, ומה הם אינם אוספים. אין מעקב באתר; באפליקציה — רק ההכרחי לסנכרון.",
        "サイトとアプリが収集するもの、収集しないもの。サイトにトラッカーはなく、アプリでは同期に必要な最小限だけです。",
        "网站和应用收集什么，不收集什么。网站没有任何追踪器；应用只收集同步所必需的数据。",
    ]),
    // app
    ("Ce que le texte en fait", [
        "What the text makes of it",
        "Lo que el texto hace de ello",
        "Was der Text daraus macht",
        "מה הטקסט עושה בזה",
        "本文での用い方",
        "经文中的用法",
    ]),
    // site
    ("Ce que vous avez marqué", [
        "What you have marked",
        "Lo que ha marcado",
        "Was Sie markiert haben",
        "מה שסימנתם",
        "マークしたもの",
        "您标记的内容",
    ]),
    // site
    ("Ce que vous surlignez dans une Bible peut révéler vos convictions religieuses. L'article 9 du RGPD range cette information parmi les données sensibles, et l'app est conçue en conséquence :", [
        "What you highlight in a Bible can reveal your religious beliefs. Article 9 of the GDPR classes this information as sensitive data, and the app is designed accordingly:",
        "Lo que usted resalta en una Biblia puede revelar sus convicciones religiosas. El artículo 9 del RGPD clasifica esta información entre los datos sensibles, y la aplicación está diseñada en consecuencia:",
        "Was Sie in einer Bibel markieren, kann Ihre religiösen Überzeugungen offenbaren. Artikel 9 der DSGVO zählt diese Information zu den sensiblen Daten, und die App ist entsprechend gebaut:",
        "מה שאתם מסמנים בתנ״ך עלול לחשוף את אמונותיכם הדתיות. סעיף 9 של התקנה הכללית להגנת מידע (GDPR) מונה מידע זה בין הנתונים הרגישים, והאפליקציה תוכננה בהתאם:",
        "聖書のどこにマーカーを引くかは、あなたの宗教的信条を明かしうる情報です。GDPR（EU一般データ保護規則）第9条はこの情報をセンシティブデータに分類しており、アプリはそれを踏まえて設計されています：",
        "您在圣经中划的重点，可能透露您的宗教信仰。GDPR（《通用数据保护条例》）第9条将此类信息列为敏感数据，本应用正是据此设计的：",
    ]),
    // site
    ("Ce qui a changé dans le corpus public : livres parus, texte corrigé, fiches du lexique.", [
        "What changed in the public corpus: books published, text corrected, lexicon entries.",
        "Lo que ha cambiado en el corpus público: libros publicados, texto corregido, fichas del léxico.",
        "Was sich im öffentlichen Korpus geändert hat: erschienene Bücher, korrigierter Text, Lexikoneinträge.",
        "מה השתנה בקורפוס הציבורי: ספרים שהתפרסמו, תיקוני טקסט וערכי מילון.",
        "公開されている本文の変更点：公開された書、本文の訂正、辞典の項目。",
        "公开语料的变化：新发布的书卷、经文订正、词典词条。",
    ]),
    // site
    ("Ce qui avait changé, c'était le cadre. Et le cadre n'est pas ce qu'on lit — c'est ce avec quoi on lit.", [
        "What had changed was the frame. And the frame is not what you read — it is what you read with.",
        "Lo que había cambiado era el marco. Y el marco no es lo que se lee — es aquello con lo que se lee.",
        "Was sich geändert hatte, war der Rahmen. Und der Rahmen ist nicht, was man liest — er ist das, womit man liest.",
        "מה שהשתנה היה המסגרת. והמסגרת אינה מה שקוראים – היא מה שקוראים בעזרתו.",
        "変わったのは枠組みでした。そして枠組みとは、読むものではありません — それを通して読むものです。",
        "变了的是框架。而框架不是我们读的东西——是我们用来读的东西。",
    ]),
    // site
    ("Ce qui change dans l'application et dans le texte : sur l'App Store, dans le corpus public et chez les bêta-testeurs.", [
        "What changes in the app and in the text: on the App Store, in the public corpus and for beta testers.",
        "Lo que cambia en la app y en el texto: en el App Store, en el corpus público y para los probadores beta.",
        "Was sich in App und Text ändert: im App Store, im öffentlichen Korpus und bei den Betatestern.",
        "מה משתנה באפליקציה ובטקסט: ב־App Store, בקורפוס הציבורי ואצל בודקי הבטא.",
        "アプリと本文の変更点。App Store、公開本文、ベータテスター向けに分けて掲載します。",
        "应用与经文的变化：分为 App Store、公开语料和测试版用户三部分。",
    ]),
    // site
    ("Ce qui distingue l'humain n'est pas une substance immatérielle logée en lui. C'est une charge : il est le vice-roi du cosmos, et il en répond.", [
        "What sets the human apart is not an immaterial substance lodged within. It is a charge: he is the viceroy of the cosmos, and he answers for it.",
        "Lo que distingue al humano no es una sustancia inmaterial alojada en él. Es un cargo: es el virrey del cosmos, y responde de él.",
        "Was den Menschen unterscheidet, ist keine in ihm untergebrachte immaterielle Substanz. Es ist ein Auftrag: Er ist der Vizekönig des Kosmos, und er steht für ihn ein.",
        "מה שמייחד את האדם אינו סובסטנציה לא־חומרית ששוכנת בו. זו משימה: הוא משנה למלך של הקוסמוס, והוא נושא באחריות עליו.",
        "人を分かつものは、その内に宿る非物質の実体ではありません。務めです。人は宇宙の副王であり、その責めを負うのです。",
        "人的独特之处不是住在他里面的一种非物质实体。而是一份职责：他是宇宙的副王，要为它负责。",
    ]),
    // site
    ("Ce qui distingue l'être humain", [
        "What sets the human being apart",
        "Lo que distingue al ser humano",
        "Was den Menschen unterscheidet",
        "מה מייחד את האדם",
        "人を他から分かつもの",
        "人与众不同之处",
    ]),
    // site
    ("Ce qui entre dans le corpus", [
        "What enters the corpus",
        "Lo que entra en el corpus",
        "Was ins Korpus kommt",
        "מה נכנס לכתבים",
        "書物に入るもの",
        "什么能进入经书",
    ]),
    // site
    ("Ce qui est synchronisé", [
        "What is synced",
        "Lo que se sincroniza",
        "Was synchronisiert wird",
        "מה מסונכרן",
        "同期されるもの",
        "同步的内容",
    ]),
    // site
    ("Ce qui manque, le texte va le donner : des limites, des séparations, des rôles — et des noms.", [
        "What is missing, the text will give: limits, separations, roles — and names.",
        "Lo que falta, el texto lo va a dar: límites, separaciones, papeles — y nombres.",
        "Was fehlt, wird der Text geben: Grenzen, Scheidungen, Rollen — und Namen.",
        "את מה שחסר הכתוב עומד לתת: גבולות, הבדלות, תפקידים – ושמות.",
        "欠けているものを、本文はこれから与えます。境界、区別、役割 — そして名を。",
        "缺少的，文本接下来会给：界限、分隔、角色——还有名字。",
    ]),
    // site
    ("Ce qui manquera : la lecture hors ligne, le widget et les notifications du verset du jour. Le reste y est — ", [
        "What will be missing: offline reading, the widget and the notifications of the verse of the day. The rest is there — ",
        "Lo que faltará: la lectura sin conexión, el widget y las notificaciones del versículo del día. Lo demás está ahí — ",
        "Was fehlen wird: das Lesen offline, das Widget und die Mitteilungen zum Vers des Tages. Der Rest ist da — ",
        "מה שיחסר: קריאה בלי חיבור, הווידג׳ט וההתראות של הפסוק היומי. כל השאר נמצא – ",
        "足りないもの：オフラインでの読書、ウィジェット、今日の一節の通知。それ以外はそろっています — ",
        "会缺少的：离线阅读、小组件和每日经文的通知。其余都在——",
    ]),
    // site
    ("Ce réglage est **fermé par défaut**. Tant qu'il l'est, rien ne quitte votre appareil : vous êtes prévenu d'un livre, d'un chapitre ou d'un terme qui paraît à la prochaine ouverture de l'app, ou lorsque iOS la réveille.", [
        "This setting is **off by default**. As long as it is off, nothing leaves your device: you learn of a newly published book, chapter or term the next time you open the app, or when iOS wakes it.",
        "Este ajuste está **desactivado por defecto**. Mientras lo esté, nada sale de su dispositivo: se le avisa de un libro, un capítulo o un término publicado la próxima vez que abre la aplicación, o cuando iOS la despierta.",
        "Diese Einstellung ist **standardmäßig aus**. Solange sie aus ist, verlässt nichts Ihr Gerät: Sie erfahren von einem neu erschienenen Buch, Kapitel oder Begriff beim nächsten Öffnen der App oder wenn iOS sie aufweckt.",
        "הגדרה זו **כבויה כברירת מחדל**. כל עוד היא כבויה, דבר אינו יוצא מהמכשיר שלכם: אתם מקבלים הודעה על ספר, פרק או מונח שמתפרסם בפתיחה הבאה של האפליקציה, או כש־iOS מעירה אותה.",
        "この設定は**初期状態ではオフ**です。オフのあいだは、端末の外には何も出ません。新しく公開された書・章・用語は、次にアプリを開いたとき、またはiOSがアプリを起動したときにお知らせします。",
        "此设置**默认关闭**。只要它处于关闭状态，任何数据都不会离开您的设备：有新的书卷、章节或词条发布时，您会在下次打开应用时，或在 iOS 唤醒应用时收到提示。",
    ]),
    // site
    ("Ce site", [
        "This site",
        "Este sitio",
        "Diese Website",
        "האתר הזה",
        "このサイト",
        "本网站",
    ]),
    // site
    ("Ce terme n'a pas de fiche", [
        "This term has no entry",
        "Este término no tiene ficha",
        "Dieser Begriff hat keinen Eintrag",
        "למונח הזה אין ערך",
        "この語には項目がありません",
        "此词没有词条",
    ]),
    // site
    ("Ce terme n'a pas de fiche dans le lexique.", [
        "This term has no entry in the lexicon.",
        "Este término no tiene ficha en el léxico.",
        "Dieser Begriff hat keinen Eintrag im Lexikon.",
        "למונח הזה אין ערך במילון.",
        "この語には辞典の項目がありません。",
        "此词在词典中没有词条。",
    ]),
    // site
    ("Ce texte ne se lit pas d'où vous êtes", [
        "This text cannot be read from where you stand",
        "Este texto no se lee desde donde usted está",
        "Dieser Text lässt sich nicht von dort lesen, wo Sie stehen",
        "את הכתוב הזה אי אפשר לקרוא מן המקום שבו אתם עומדים",
        "この本文は、あなたの立つ場所からは読めない",
        "这篇文本，不能从你所站的地方去读",
    ]),
    // site
    ("Ce vocabulaire décide d'avance ce qu'une chose peut être. Il pose qu'il y a un dessous stable, et que la fonction n'en est qu'un accident. Il pose que l'être précède le rôle.", [
        "This vocabulary decides in advance what a thing can be. It posits that there is a stable underneath, and that function is merely an accident of it. It posits that being precedes role.",
        "Este vocabulario decide de antemano lo que una cosa puede ser. Plantea que hay un debajo estable, y que la función no es más que un accidente suyo. Plantea que el ser precede al papel.",
        "Dieser Wortschatz entscheidet im Voraus, was ein Ding sein kann. Er legt fest, dass es ein stabiles Darunter gibt und dass die Funktion nur ein Akzidens davon ist. Er legt fest, dass das Sein der Rolle vorausgeht.",
        "אוצר המילים הזה מכריע מראש מה דבר יכול להיות. הוא מניח שיש מתחת משהו יציב, ושהתפקיד אינו אלא מקרה שלו. הוא מניח שההוויה קודמת לתפקיד.",
        "この語彙は、ものが何でありうるかを前もって決めてしまいます。安定した下層があり、機能はその偶有的なものにすぎない、と置きます。存在が役割に先立つ、と置くのです。",
        "这套词汇事先就决定了一个事物能是什么。它设定有一个稳定的底层，而功能只是它的一个偶性。它设定存在先于角色。",
    ]),
    // site
    ("Ces catégories ne sont **pas** déclarées, et c'est volontaire : la barre d'Apple est que *toutes* les tâches principales passent avec la fonctionnalité. Les nôtres sont lire un verset, chercher, ouvrir la fiche d'un mot, surligner.", [
        "These categories are **not** declared, and that is deliberate: Apple's bar is that *all* main tasks work with the feature. Ours are reading a verse, searching, opening a word's entry, highlighting.",
        "Estas categorías **no** están declaradas, y es deliberado: el listón de Apple es que *todas* las tareas principales funcionen con la característica. Las nuestras son leer un versículo, buscar, abrir la ficha de una palabra, resaltar.",
        "Diese Kategorien sind **nicht** deklariert, und das ist Absicht: Apples Maßstab ist, dass *alle* Hauptaufgaben mit der Funktion gelingen. Unsere sind: einen Vers lesen, suchen, den Eintrag eines Wortes öffnen, markieren.",
        "הקטגוריות האלה **לא** מוצהרות, וזה מכוון: הרף של Apple הוא ש*כל* המשימות העיקריות יעבדו עם התכונה. המשימות שלנו הן קריאת פסוק, חיפוש, פתיחת הערך של מילה, הדגשה.",
        "これらのカテゴリは**申告していません**。意図的です。Appleの基準では、*すべての*主要なタスクがその機能で行えなければなりません。私たちの主要なタスクは、聖句を読む、検索する、単語の項目を開く、ハイライトすることです。",
        "这些类别**没有**申报，这是有意的：Apple 的标准是，*所有*主要任务都能借助该功能完成。我们的主要任务是阅读语料、搜索、打开词条、高亮标注。",
    ]),
    // site
    ("Ces données sont conservées en France, sur des serveurs situés dans la région `eu-west-3` (Paris). Elles ne quittent pas l'Union européenne et ne sont ni vendues, ni partagées, ni analysées.", [
        "This data is stored in France, on servers located in the `eu-west-3` region (Paris). It does not leave the European Union and is not sold, shared or analyzed.",
        "Estos datos se conservan en Francia, en servidores situados en la región `eu-west-3` (París). No salen de la Unión Europea y no se venden, ni se comparten, ni se analizan.",
        "Diese Daten werden in Frankreich gespeichert, auf Servern in der Region `eu-west-3` (Paris). Sie verlassen die Europäische Union nicht und werden weder verkauft noch weitergegeben noch ausgewertet.",
        "נתונים אלה נשמרים בצרפת, בשרתים הממוקמים באזור `eu-west-3` (פריז). הם אינם יוצאים מהאיחוד האירופי, ואינם נמכרים, משותפים או מנותחים.",
        "これらのデータはフランス国内、`eu-west-3` リージョン（パリ）にあるサーバーに保存されます。欧州連合の外に出ることはなく、販売も共有も分析もされません。",
        "这些数据保存在法国，位于 `eu-west-3` 区域（巴黎）的服务器上。数据不会离开欧盟，也不会被出售、共享或分析。",
    ]),
    // site
    ("Ces fonctions demandent un serveur. La lecture, elle, ne demande aucun compte.", [
        "These features need a server. Reading needs no account.",
        "Estas funciones necesitan un servidor. La lectura no necesita ninguna cuenta.",
        "Diese Funktionen brauchen einen Server. Das Lesen braucht kein Konto.",
        "התכונות האלה דורשות שרת. הקריאה אינה דורשת חשבון.",
        "これらの機能にはサーバーが必要です。読むことにアカウントは要りません。",
        "这些功能需要服务器。阅读则无需任何账户。",
    ]),
    // site
    ("Cette feuille expliquera comment se prononce ce qui est écrit. Elle n'est pas encore publiée.", [
        "This sheet will explain how what is written is pronounced. It is not published yet.",
        "Esta hoja explicará cómo se pronuncia lo que está escrito. Aún no está publicada.",
        "Dieses Blatt wird erklären, wie das Geschriebene ausgesprochen wird. Es ist noch nicht veröffentlicht.",
        "הדף הזה יסביר איך הוגים את מה שכתוב. הוא עוד לא פורסם.",
        "このシートは、書かれたものの発音を説明します。まだ公開されていません。",
        "这一页将说明所写文字如何发音。尚未发布。",
    ]),
    // site
    ("Cette langue porte un nom : la ==Lāshōn ha-Qodèsh== <<לְשׁוֹן הַקֹּדֶשׁ>> — la langue consacrée, mise à part, celle du sanctuaire. Et il faut être exact sur ce que nous tenons : l'hébreu du corpus n'est pas elle. Il en est le meilleur *vestige* — ce qui nous en est parvenu, et le témoin le plus complet dont on dispose.", [
        "This language has a name: the ==Lāshōn ha-Qodèsh== <<לְשׁוֹן הַקֹּדֶשׁ>> — the consecrated language, set apart, the language of the sanctuary. And we must be exact about what we hold: the Hebrew of the corpus is not it. It is its best *vestige* — what has come down to us of it, and the most complete witness we have.",
        "Esta lengua tiene un nombre: la ==Lāshōn ha-Qodèsh== <<לְשׁוֹן הַקֹּדֶשׁ>> — la lengua consagrada, apartada, la del santuario. Y hay que ser exactos sobre lo que tenemos: el hebreo del corpus no es ella. Es su mejor *vestigio* — lo que nos ha llegado de ella, y el testigo más completo del que disponemos.",
        "Diese Sprache hat einen Namen: die ==Lāshōn ha-Qodèsh== <<לְשׁוֹן הַקֹּדֶשׁ>> — die geweihte, ausgesonderte Sprache, die des Heiligtums. Und wir müssen genau sein in dem, was wir in Händen halten: Das Hebräische des Korpus ist nicht sie. Es ist ihr bestes *Überbleibsel* — das, was uns von ihr erreicht hat, und der vollständigste Zeuge, über den wir verfügen.",
        "לשפה הזאת יש שם: ==לשון הקודש== <<לְשׁוֹן הַקֹּדֶשׁ>> – השפה המקודשת, המובדלת, שפת המקדש. ויש לדייק במה שבידינו: העברית של הכתבים אינה היא. היא *השריד* הטוב ביותר שלה – מה שהגיע אלינו ממנה, והעד השלם ביותר שיש.",
        "この言語には名があります：==Lāshōn ha-Qodèsh==（ラ゚ーショーン・ハ＝ʿコデㇱ） <<לְשׁוֹן הַקֹּדֶשׁ>> — 聖別された言語、取り分けられた言語、聖所の言語です。そして私たちが手にしているものについて、正確でなければなりません。書物のヘブライ語は、それそのものではありません。その最良の*名残*です — 私たちに届いたもの、手元にある最も完全な証人です。",
        "这种语言有一个名字：==Lāshōn ha-Qodèsh==（拉¯硕¯恩·哈-廓戴什） <<לְשׁוֹן הַקֹּדֶשׁ>>——归给圣所、单独分出来的语言。而对于我们手里有的东西，必须说得准确：经书里的希伯来语并不是它。它是它最好的*遗存*——传到我们手里的，是我们拥有的最完整的见证。",
    ]),
    // site
    ("Cette page dit ce qui est **mesuré**, ce qui est en cours, et ce qui ne tient pas encore. Elle ne promet rien qu'on n'ait vérifié — une page d'accessibilité qui exagère trompe exactement les gens qui en dépendent.", [
        "This page states what is **measured**, what is in progress, and what does not hold yet. It promises nothing that has not been verified — an accessibility page that exaggerates misleads exactly the people who depend on it.",
        "Esta página dice lo que está **medido**, lo que está en curso y lo que todavía no se cumple. No promete nada que no se haya verificado — una página de accesibilidad que exagera engaña precisamente a quienes dependen de ella.",
        "Diese Seite sagt, was **gemessen** ist, was in Arbeit ist und was noch nicht hält. Sie verspricht nichts, was nicht geprüft wurde — eine Barrierefreiheitsseite, die übertreibt, täuscht genau die Menschen, die auf sie angewiesen sind.",
        "הדף הזה אומר מה **נמדד**, מה נמצא בעבודה, ומה עוד לא עומד בדרישות. הוא לא מבטיח דבר שלא נבדק — דף נגישות שמגזים מטעה בדיוק את האנשים שתלויים בו.",
        "このページでは、**測定済み**のこと、対応中のこと、まだ満たしていないことを記します。検証していないことは何も約束しません——誇張したアクセシビリティのページは、それを頼りにする人々をまさに欺くことになります。",
        "本页说明哪些已经**测量**过，哪些正在进行，哪些尚未达到。凡未经验证的，一概不作承诺——夸大其词的无障碍页面，恰恰欺骗了依赖它的人。",
    ]),
    // site
    ("Cette page n'existe pas", [
        "This page does not exist",
        "Esta página no existe",
        "Diese Seite gibt es nicht",
        "הדף הזה אינו קיים",
        "このページは存在しません",
        "此页面不存在",
    ]),
    // site
    ("Cette page n'existe pas.", [
        "This page does not exist.",
        "Esta página no existe.",
        "Diese Seite gibt es nicht.",
        "הדף הזה אינו קיים.",
        "このページは存在しません。",
        "此页面不存在。",
    ]),
    // site
    ("Cette partie du corpus n'existe pas.", [
        "This part of the corpus does not exist.",
        "Esta parte del corpus no existe.",
        "Diesen Teil des Korpus gibt es nicht.",
        "החלק הזה של הקורפוס אינו קיים.",
        "コーパスのこの部分は存在しません。",
        "语料的这一部分不存在。",
    ]),
    // site
    ("Cette partie n'existe pas", [
        "This part does not exist",
        "Esta parte no existe",
        "Diesen Teil gibt es nicht",
        "החלק הזה אינו קיים",
        "この部分は存在しません",
        "这一部分不存在",
    ]),
    // site
    ("Cette phrase paraît absurde en français. Le texte, lui, l'écrit noir sur blanc, dès le deuxième verset de ==Bə-řéʾshīth== — le livre que le français appelle la Genèse :", [
        "This sentence seems absurd in English. The text, for its part, writes it in black and white, from the second verse of ==Bə-řéʾshīth== — the book English calls Genesis:",
        "Esta frase parece absurda en español. El texto, en cambio, la escribe negro sobre blanco, desde el segundo versículo de ==Bə-řéʾshīth== — el libro que el español llama Génesis:",
        "Dieser Satz wirkt im Deutschen absurd. Der Text dagegen schreibt ihn schwarz auf weiß, schon im zweiten Vers von ==Bə-řéʾshīth== — dem Buch, das im Deutschen Genesis oder das erste Buch Mose heißt:",
        "בצרפתית המשפט הזה נשמע אבסורדי. הכתוב, לעומת זאת, כותב אותו שחור על גבי לבן, כבר בפסוק השני של ==בראשית== – ספר בראשית, שבצרפתית נקרא בשם יווני, Genèse:",
        "この文は日本語では不条理に聞こえます。本文のほうは、==Bə-řéʾshīth==（ベ˘＝レーʾシーㇲ゚） — 日本語の聖書が「創世記」と呼ぶ書 — の第2節で、もうそれをはっきり書いています：",
        "这句话在中文里听起来很荒谬。文本却白纸黑字写着，就在 ==Bə-řéʾshīth==（伯-嘞′席¯思）——中文圣经称为“创世记”的那卷书——的第二节：",
    ]),
    // site
    ("Cette traduction est donnée pour vous aider à lire. Seule la version française fait foi.", [
        "This translation is provided to help you read. Only the French version is legally binding.",
        "Esta traducción se ofrece para ayudarle a leer. Solo la versión francesa tiene validez jurídica.",
        "Diese Übersetzung soll Ihnen das Lesen erleichtern. Maßgeblich ist allein die französische Fassung.",
        "תרגום זה ניתן כדי לסייע בקריאה. רק הנוסח הצרפתי מחייב.",
        "この翻訳は読解の助けとして提供しています。正本はフランス語版のみです。",
        "本译文仅供阅读参考，一切以法文版本为准。",
    ]),
    // site
    ("Chaque intraduisible a sa fiche. Sa racine. Ce qu'il porte. Chaque endroit où il paraît.", [
        "Each untranslatable has its entry. Its root. What it carries. Every place where it appears.",
        "Cada intraducible tiene su ficha. Su raíz. Lo que lleva. Cada lugar donde aparece.",
        "Jedes Unübersetzbare hat seinen Eintrag. Seine Wurzel. Was es trägt. Jede Stelle, an der es erscheint.",
        "לכל מילה שאינה ניתנת לתרגום יש ערך. השורש שלה. מה שהיא נושאת. כל מקום שבו היא מופיעה.",
        "訳せない語には、それぞれ項目があります。その語根。それが担うもの。それが現れるすべての箇所。",
        "每个不可译的词都有自己的词条。它的词根。它所承载的。它出现的每一处。",
    ]),
    // site
    ("Chercher", [
        "Search",
        "Buscar",
        "Suchen",
        "חיפוש",
        "検索",
        "搜索",
    ]),
    // site
    ("Chercher un mot dans La Bible ONT — dans le texte, dans les gloses, ou en hébreu. Les résultats mènent au verset.", [
        "Search for a word in ONT Bible — in the text, in the glosses, or in Hebrew. Results lead to the verse.",
        "Buscar una palabra en La Biblia ONT — en el texto, en las glosas o en hebreo. Los resultados llevan al versículo.",
        "Ein Wort in der ONT-Bibel suchen — im Text, in den Glossen oder auf Hebräisch. Die Treffer führen zum Vers.",
        "חיפוש מילה בהתנ״ך ONT — בטקסט, בביאורים או בעברית. התוצאות מובילות לפסוק.",
        "ONT聖書の中で語を検索 — 本文、注解、またはヘブライ語で。結果は該当の節へ導きます。",
        "在 ONT圣经 中查找词语——在正文、注解或希伯来文中。结果直达经节。",
    ]),
    // site
    ("Chez les bêta-testeurs", [
        "With beta testers",
        "Para los probadores de la beta",
        "Bei den Betatestern",
        "אצל בודקי הבטא",
        "ベータテスター向け",
        "测试版",
    ]),
    // site
    ("Cinq refus. Ils disent le projet aussi précisément que ce qu'il affirme.", [
        "Five refusals. They say what the project is as precisely as what it affirms.",
        "Cinco rechazos. Dicen el proyecto con tanta precisión como lo que afirma.",
        "Fünf Absagen. Sie sagen das Vorhaben so genau wie das, was es behauptet.",
        "חמישה סירובים. הם מגדירים את המיזם בדיוק כמו מה שהוא אומר.",
        "五つの拒否。それは、このプロジェクトが述べることと同じほど正確に、プロジェクトそのものを語る。",
        "五条拒绝。它们与这项工程所陈述的一样，准确地说明了它是什么。",
    ]),
    // app
    ("Clair", [
        "Light",
        "Claro",
        "Hell",
        "בהיר",
        "ライト",
        "浅色",
    ]),
    // app
    ("Comme l'interface", [
        "Same as Interface",
        "Igual que la interfaz",
        "Wie die Oberfläche",
        "כמו הממשק",
        "インターフェイスと同じ",
        "与界面相同",
    ]),
    // site
    ("Comment on restitue", [
        "How we restore",
        "Cómo se restituye",
        "Wie wir wiederherstellen",
        "איך משחזרים",
        "どう復元するか",
        "怎样复原",
    ]),
    // app
    ("Comment se prononce ce qui est écrit", [
        "How what is written is pronounced",
        "Cómo se pronuncia lo escrito",
        "Wie das Geschriebene ausgesprochen wird",
        "איך מבטאים את הכתוב",
        "書かれたものの発音",
        "书面文字如何发音",
    ]),
    // app
    ("Comment ça se prononce", [
        "How It's Pronounced",
        "Cómo se pronuncia",
        "Wie man es ausspricht",
        "איך מבטאים",
        "発音のしかた",
        "如何发音",
    ]),
    // site
    ("Comprendre", [
        "Understand",
        "Comprender",
        "Verstehen",
        "להבין",
        "理解する",
        "理解",
    ]),
    // app
    ("Compte", [
        "Account",
        "Cuenta",
        "Konto",
        "חשבון",
        "アカウント",
        "账户",
    ]),
    // site
    ("Comptes et services tiers", [
        "Accounts and third-party services",
        "Cuentas y servicios de terceros",
        "Konten und Drittdienste",
        "חשבונות ושירותי צד שלישי",
        "アカウントと第三者サービス",
        "账户与第三方服务",
    ]),
    // site
    ("Conditions", [
        "Terms",
        "Condiciones",
        "Bedingungen",
        "תנאים",
        "利用規約",
        "条款",
    ]),
    // site
    ("Confidentialité", [
        "Privacy",
        "Privacidad",
        "Datenschutz",
        "פרטיות",
        "プライバシー",
        "隐私",
    ]),
    // site
    ("Contact", [
        "Contact",
        "Contacto",
        "Kontakt",
        "יצירת קשר",
        "お問い合わせ",
        "联系方式",
    ]),
    // site
    ("Continuer avec {0}", [
        "Continue with {0}",
        "Continuar con {0}",
        "Weiter mit {0}",
        "המשך עם {0}",
        "{0}で続ける",
        "通过 {0} 继续",
    ]),
    // site
    ("Continuer sur le site", [
        "Continue on the site",
        "Seguir en el sitio",
        "Auf der Website bleiben",
        "להמשיך באתר",
        "サイトで続ける",
        "继续浏览网站",
    ]),
    // site
    ("Contraste suffisant", [
        "Sufficient Contrast",
        "Contraste suficiente",
        "Ausreichender Kontrast",
        "ניגודיות מספקת",
        "十分なコントラスト",
        "足够的对比度",
    ]),
    // site
    ("Contrôle vocal", [
        "Voice Control",
        "Control por voz",
        "Sprachsteuerung",
        "שליטה קולית",
        "音声コントロール",
        "语音控制",
    ]),
    // app
    ("Copier", [
        "Copy",
        "Copiar",
        "Kopieren",
        "העתקה",
        "コピー",
        "拷贝",
    ]),
    // app
    ("Corps", [
        "Body text",
        "Cuerpo del texto",
        "Fließtext",
        "גוף הטקסט",
        "本文",
        "正文",
    ]),
    // site
    ("Corps du texte", [
        "Body text",
        "Cuerpo del texto",
        "Fließtext",
        "גוף הטקסט",
        "本文",
        "正文",
    ]),
    // site
    ("Couper le réglage **l'efface de nos serveurs** : l'app le retire avant de se désabonner d'Apple. Désinstaller l'app suffit aussi — Apple nous signale l'appareil comme injoignable, et nous le supprimons.", [
        "Turning the setting off **erases the token from our servers**: the app removes it before unsubscribing from Apple. Uninstalling the app also works — Apple reports the device to us as unreachable, and we delete it.",
        "Desactivar el ajuste **borra el token de nuestros servidores**: la aplicación lo retira antes de darse de baja en Apple. Desinstalar la aplicación también basta — Apple nos señala el dispositivo como inalcanzable, y lo eliminamos.",
        "Wenn Sie die Einstellung ausschalten, **wird das Token von unseren Servern gelöscht**: Die App entfernt es, bevor sie sich bei Apple abmeldet. Auch die Deinstallation der App genügt — Apple meldet uns das Gerät als nicht erreichbar, und wir löschen es.",
        "כיבוי ההגדרה **מוחק את האסימון מהשרתים שלנו**: האפליקציה מסירה אותו לפני שהיא מבטלת את ההרשמה אצל Apple. גם הסרת האפליקציה מספיקה — Apple מדווחת לנו שהמכשיר אינו זמין, ואנחנו מוחקים אותו.",
        "設定をオフにすると、**トークンは私たちのサーバーから削除されます**。アプリはAppleへの登録を解除する前にトークンを削除します。アプリをアンインストールするだけでも足ります。Appleがその端末を到達不能と通知し、私たちがトークンを削除します。",
        "关闭此设置**会将令牌从我们的服务器上删除**：应用会先删除令牌，再向 Apple 取消订阅。卸载应用也同样有效——Apple 会告知我们该设备已无法送达，我们随即将其删除。",
    ]),
    // app
    ("Couper les mots", [
        "Hyphenate",
        "Dividir palabras",
        "Silbentrennung",
        "מקף מילים",
        "単語を分割",
        "断词",
    ]),
    // site
    ("Couper les mots resserre la justification et supprime les lézardes blanches d'une colonne étroite. Éteint par défaut : la césure hache les mots, et qui grossit le texte pour le voir se retrouve avec plus de coupures, pas moins.", [
        "Hyphenation tightens the justification and removes the white rivers of a narrow column. Off by default: it chops words, and whoever enlarges the text to see it ends up with more breaks, not fewer.",
        "Cortar las palabras ajusta la justificación y quita los ríos blancos de una columna estrecha. Apagado por defecto: el corte trocea las palabras, y quien agranda el texto para verlo acaba con más cortes, no con menos.",
        "Silbentrennung strafft den Blocksatz und tilgt die weißen Gassen einer schmalen Spalte. Standardmäßig aus: Sie zerhackt die Wörter, und wer den Text vergrößert, um ihn zu sehen, bekommt mehr Trennungen, nicht weniger.",
        "חיתוך מילים מהדק את היישור ומסלק את הנהרות הלבנים של טור צר. כבוי כברירת מחדל: החיתוך מקצץ את המילים, ומי שמגדיל את הטקסט כדי לראות אותו מקבל יותר חיתוכים, לא פחות.",
        "語の分割は両端揃えを引き締め、狭い段に生じる白い隙間を消します。初期設定ではオフです。分割は語を切り刻み、文字を大きくして読む人ほど、切れ目は減らずに増えるからです。",
        "断词能收紧两端对齐，消除窄栏里的白色缝隙。默认关闭：断词会把词切碎，而为了看清而放大文字的人，得到的断口只会更多，不会更少。",
    ]),
    // app
    ("Crédits", [
        "Credits",
        "Créditos",
        "Mitwirkende",
        "קרדיטים",
        "クレジット",
        "致谢",
    ]),
    // site
    ("Créer suppose un atelier, de la matière, un avant et un après. Rien de tout cela n'est dans le verbe hébreu.", [
        "Creating supposes a workshop, matter, a before and an after. None of this is in the Hebrew verb.",
        "Crear supone un taller, materia, un antes y un después. Nada de eso está en el verbo hebreo.",
        "Erschaffen setzt eine Werkstatt voraus, Stoff, ein Vorher und ein Nachher. Nichts davon steht im hebräischen Verb.",
        "„לברוא“ מניח בית מלאכה, חומר, לפני ואחרי. דבר מכל אלה אינו נמצא בפועל העברי.",
        "「創造する」は、工房と、材料と、前と後を前提にします。そのどれも、ヘブライ語の動詞にはありません。",
        "“创造”预设了一个作坊、材料、一个之前和一个之后。这些都不在希伯来文的动词里。",
    ]),
    // site
    ("Créer un compte sert à retrouver vos annotations sur un autre appareil. La connexion passe par Apple, Google ou GitHub. Nous recevons alors :", [
        "Creating an account lets you find your annotations on another device. Sign-in goes through Apple, Google or GitHub. We then receive:",
        "Crear una cuenta sirve para recuperar sus anotaciones en otro dispositivo. El inicio de sesión pasa por Apple, Google o GitHub. Recibimos entonces:",
        "Ein Konto dient dazu, Ihre Anmerkungen auf einem anderen Gerät wiederzufinden. Die Anmeldung läuft über Apple, Google oder GitHub. Wir erhalten dann:",
        "חשבון משמש כדי למצוא את ההערות שלכם במכשיר אחר. ההתחברות נעשית דרך Apple, Google או GitHub. אז אנחנו מקבלים:",
        "アカウントを作ると、ほかの端末でも書き込みを引き継げます。ログインはApple、Google、GitHubのいずれかを通じて行います。その際、私たちが受け取るのは次のものです：",
        "创建账户是为了在其他设备上找回您的批注。登录通过 Apple、Google 或 GitHub 进行。届时我们会收到：",
    ]),
    // site
    ("D'autres façons de se connecter arrivent.", [
        "Other ways to sign in are coming.",
        "Llegan otras formas de iniciar sesión.",
        "Weitere Anmeldewege kommen.",
        "דרכים נוספות להתחבר בדרך.",
        "他のサインイン方法も準備中です。",
        "更多登录方式即将推出。",
    ]),
    // site
    ("D'où cette page, et d'où son ordre. On ne peut pas juger une restitution depuis le cadre qu'elle défait. Le cadre vient donc en premier.", [
        "Hence this page, and hence its order. A restoration cannot be judged from the frame it undoes. So the frame comes first.",
        "De ahí esta página, y de ahí su orden. No se puede juzgar una restitución desde el marco que ella deshace. Por eso el marco va primero.",
        "Daher diese Seite, und daher ihre Reihenfolge. Man kann eine Wiederherstellung nicht aus dem Rahmen heraus beurteilen, den sie auflöst. Deshalb kommt der Rahmen zuerst.",
        "מכאן הדף הזה, ומכאן הסדר שלו. אי אפשר לשפוט שחזור מתוך המסגרת שהוא מפרק. לכן המסגרת באה ראשונה.",
        "だからこのページがあり、だからこの順序なのです。復元を、それが解体する枠組みから裁くことはできません。だから枠組みが最初に来ます。",
        "所以有这一页，所以它是这个顺序。一个复原，不能从它所拆解的框架去评判。所以框架放在最前面。",
    ]),
    // site
    ("D'où la conséquence, et elle est la raison d'être de tout ce projet. Ce qui sépare l'ONT des traductions n'est pas un désaccord d'interprétation. Deux lecteurs peuvent s'accorder sur chaque mot d'une phrase, sur sa grammaire et sur son contexte, et n'avoir pas lu la même chose — parce qu'ils ne mettent pas la même réalité sous le verbe être. Le désaccord est un étage en dessous de l'interprétation, et c'est pour cela que la discussion ordinaire ne l'atteint jamais.", [
        "Hence the consequence, and it is the reason this whole project exists. What separates the ONT from the translations is not a disagreement of interpretation. Two readers can agree on every word of a sentence, on its grammar and on its context, and not have read the same thing — because they do not put the same reality under the verb to be. The disagreement lies one floor below interpretation, and that is why ordinary discussion never reaches it.",
        "De ahí la consecuencia, y es la razón de ser de todo este proyecto. Lo que separa la ONT de las traducciones no es un desacuerdo de interpretación. Dos lectores pueden coincidir en cada palabra de una frase, en su gramática y en su contexto, y no haber leído lo mismo — porque no ponen la misma realidad bajo el verbo ser. El desacuerdo está un piso por debajo de la interpretación, y por eso la discusión ordinaria nunca lo alcanza.",
        "Daraus folgt etwas, und es ist der Daseinsgrund dieses ganzen Projekts. Was die ONT von den Übersetzungen trennt, ist kein Streit über die Auslegung. Zwei Leser können sich über jedes Wort eines Satzes einig sein, über seine Grammatik und seinen Kontext, und doch nicht dasselbe gelesen haben — weil sie nicht dieselbe Wirklichkeit unter das Verb sein legen. Der Streit liegt ein Stockwerk unter der Auslegung, und deshalb erreicht ihn die gewöhnliche Diskussion nie.",
        "ומכאן התוצאה, והיא סיבת הקיום של כל הפרויקט הזה. מה שמפריד בין ה־ONT לבין התרגומים אינו מחלוקת של פרשנות. שני קוראים יכולים להסכים על כל מילה במשפט, על הדקדוק שלו ועל ההקשר שלו, ולא לקרוא את אותו הדבר – כי הם אינם שמים את אותה מציאות מתחת לפועל \"להיות\". המחלוקת נמצאת קומה אחת מתחת לפרשנות, ולכן הדיון הרגיל אינו מגיע אליה לעולם.",
        "そこから帰結が出てきます。そしてそれが、このプロジェクト全体の存在理由です。ONTを他の翻訳から分けているのは、解釈の違いではありません。二人の読む人が、一つの文のすべての語、その文法、その文脈について一致していながら、同じものを読んでいないことがありえます — 「ある」という言葉の下に、同じ現実を置いていないからです。食い違いは解釈より一階下にあります。だから普通の議論は決してそこに届かないのです。",
        "由此得出一个结论，它就是这整个项目存在的理由。ONT 和其他译本的分别，不是解释上的分歧。两位读者可以在一句话的每个词、它的语法和语境上都意见一致，却没有读到同一样东西——因为他们在“存在”这个词底下放的不是同一个实在。分歧在解释的下一层，所以平常的讨论永远碰不到它。",
    ]),
    // app
    ("D'où nous le savons", [
        "How we know",
        "Cómo lo sabemos",
        "Woher wir das wissen",
        "מניין אנו יודעים זאת",
        "典拠",
        "依据",
    ]),
    // site
    ("Dans Chrome, le menu ⋮ propose **« Installer l'application »** — ou **« Ajouter à l'écran d'accueil »** selon la version. Firefox et Samsung Internet ont la même entrée.", [
        "In Chrome, the ⋮ menu offers **“Install app”** — or **“Add to Home screen”** depending on the version. Firefox and Samsung Internet have the same entry.",
        "En Chrome, el menú ⋮ ofrece **«Instalar aplicación»** — o **«Añadir a pantalla de inicio»** según la versión. Firefox y Samsung Internet tienen la misma entrada.",
        "In Chrome bietet das Menü ⋮ **„App installieren“** — oder je nach Version **„Zum Startbildschirm hinzufügen“**. Firefox und Samsung Internet haben denselben Eintrag.",
        "ב־Chrome, התפריט ⋮ מציע **„התקנת האפליקציה“** – או **„הוספה למסך הבית“**, לפי הגרסה. ל־Firefox ול־Samsung Internet יש אותה אפשרות.",
        "Chromeでは、⋮メニューに**「アプリをインストール」**、バージョンによっては**「ホーム画面に追加」**があります。FirefoxとSamsung Internetにも同じ項目があります。",
        "在 Chrome 里，⋮ 菜单提供**“安装应用”**——或者视版本而定，**“添加到主屏幕”**。Firefox 和 Samsung Internet 也有同样的选项。",
    ]),
    // site
    ("Dans le corpus", [
        "In the corpus",
        "En el corpus",
        "Im Korpus",
        "בקורפוס",
        "コーパスの中で",
        "在语料中",
    ]),
    // site
    ("Demandez à n'importe qui ce qui sépare l'homme de l'animal, et vous entendrez : l'âme. C'est une réponse grecque, et le texte dit exactement le contraire.", [
        "Ask anyone what separates man from the animal, and you will hear: the soul. That is a Greek answer, and the text says exactly the opposite.",
        "Pregunte a cualquiera qué separa al hombre del animal, y oirá: el alma. Es una respuesta griega, y el texto dice exactamente lo contrario.",
        "Fragen Sie irgendjemanden, was den Menschen vom Tier trennt, und Sie werden hören: die Seele. Das ist eine griechische Antwort, und der Text sagt genau das Gegenteil.",
        "שאלו כל אחד מה מבדיל בין האדם לבהמה, ותשמעו: הנשמה. זו תשובה יוונית, ובלשון המקרא הכתוב אומר בדיוק את ההפך.",
        "人と動物を分けるものは何かと誰かに尋ねれば、こう返ってくるでしょう：魂です。これはギリシアの答えであり、本文はまさにその逆を言っています。",
        "随便问一个人，人和动物的分别在哪里，你会听到：灵魂。这是一个希腊的答案，而文本说的恰恰相反。",
    ]),
    // site
    ("Dernière mise à jour :", [
        "Last updated:",
        "Última actualización:",
        "Zuletzt aktualisiert:",
        "עדכון אחרון:",
        "最終更新：",
        "最后更新：",
    ]),
    // app
    ("Dessinée pour la lecture longue à l'écran", [
        "Designed for long reading on screen",
        "Diseñada para la lectura larga en pantalla",
        "Für langes Lesen am Bildschirm entworfen",
        "עוצב לקריאה ארוכה במסך",
        "画面での長時間の閲読のためにデザイン",
        "为屏幕长时间阅读而设计",
    ]),
    // app
    ("Dessinée pour le texte biblique, teʿamim compris", [
        "Designed for the biblical text, teʿamim included",
        "Diseñada para el texto bíblico, teʿamim incluidos",
        "Für den biblischen Text gezeichnet, Teʿamim inbegriffen",
        "עוצב לטקסט המקראי, כולל טעמים",
        "聖書本文のために設計、テアミーム付き",
        "为圣经文本设计，含诵读符号",
    ]),
    // app
    ("Dessinée pour les philologues, teʿamim compris", [
        "Designed for philologists, teʿamim included",
        "Diseñada para filólogos, teʿamim incluidos",
        "Für Philologen gezeichnet, Teʿamim inbegriffen",
        "עוצב לפילולוגים, כולל טעמים",
        "文献学者のために設計、テアミーム付き",
        "为语文学家设计，含诵读符号",
    ]),
    // site
    ("Deux lettres au moins. Une seule ramènerait la moitié du corpus.", [
        "Two letters at least. A single one would bring back half the corpus.",
        "Dos letras como mínimo. Una sola traería la mitad del corpus.",
        "Mindestens zwei Buchstaben. Ein einziger brächte das halbe Korpus.",
        "לפחות שתי אותיות. אות אחת הייתה מחזירה חצי מהקורפוס.",
        "2文字以上で。1文字ではコーパスの半分が出てきます。",
        "至少两个字母。只输一个会带回半个语料。",
    ]),
    // site
    ("Disons-le sans détour, parce que tout le reste en dépend. L'ontologie hébraïque antique n'est pas une curiosité culturelle qu'on restituerait par respect pour les anciens. Ce n'est pas une grille parmi d'autres, à ranger près des cosmologies exotiques. C'est la façon dont le réel fonctionne. Le reste est distorsion.", [
        "Let us say it plainly, because everything else depends on it. Ancient Hebrew ontology is not a cultural curiosity to be restored out of respect for the ancients. It is not one grid among others, to be shelved next to exotic cosmologies. It is the way reality works. The rest is distortion.",
        "Digámoslo sin rodeos, porque todo lo demás depende de ello. La ontología hebrea antigua no es una curiosidad cultural que se restituiría por respeto a los antiguos. No es una cuadrícula entre otras, para guardar junto a las cosmologías exóticas. Es la manera en que funciona lo real. Lo demás es distorsión.",
        "Sagen wir es ohne Umschweife, denn alles andere hängt davon ab. Die althebräische Ontologie ist keine kulturelle Kuriosität, die man aus Respekt vor den Alten wiederherstellen würde. Sie ist kein Raster unter anderen, das man neben exotischen Kosmologien einordnet. Sie ist die Art, wie das Wirkliche funktioniert. Der Rest ist Verzerrung.",
        "נאמר זאת בלי עקיפין, כי כל השאר תלוי בזה. האונטולוגיה העברית הקדומה אינה קוריוז תרבותי שמשחזרים מתוך כבוד לקדמונים. היא אינה עוד רשת אחת מני רבות, להניח ליד הקוסמולוגיות האקזוטיות. זו הדרך שבה המציאות פועלת. השאר עיוות.",
        "遠回しにせず言いましょう。ほかのすべてがそこにかかっているからです。古代ヘブライの存在論は、昔の人々への敬意から復元するような文化的な珍品ではありません。異国の宇宙論の隣に並べておく、数ある格子の一つでもありません。それは現実の動き方そのものです。それ以外は歪みです。",
        "我们直说吧，因为其余的一切都取决于此。古代希伯来本体论不是一件出于对古人的尊敬而复原的文化珍玩。它不是众多网格之一，可以和异域的宇宙观摆在一起。它就是实在运作的方式。其余的都是扭曲。",
    ]),
    // app
    ("Disposition", [
        "Layout",
        "Disposición",
        "Darstellung",
        "פריסה",
        "レイアウト",
        "排版",
    ]),
    // site
    ("Distinguer sans la couleur", [
        "Differentiate Without Color Alone",
        "Diferenciar sin color",
        "Ohne Farbe unterscheiden",
        "הבחנה ללא צבע",
        "カラー以外で区別",
        "不以颜色区分",
    ]),
    // site
    ("Dites ce que vous faisiez, ce que vous attendiez, ce qui est arrivé. L'appareil et la version d'iOS aident, quand vous les avez sous la main.", [
        "Say what you were doing, what you expected, and what happened. The device and the iOS version help, when you have them at hand.",
        "Diga qué estaba haciendo, qué esperaba y qué ocurrió. El dispositivo y la versión de iOS ayudan, si los tiene a mano.",
        "Sagen Sie, was Sie gerade taten, was Sie erwartet haben und was passiert ist. Gerät und iOS-Version helfen, wenn Sie sie zur Hand haben.",
        "ספרו מה עשיתם, למה ציפיתם ומה קרה. סוג המכשיר וגרסת ה־iOS עוזרים, אם הם בהישג יד.",
        "何をしていたか、何を期待していたか、何が起きたかを書いてください。端末とiOSのバージョンも、わかれば役に立ちます。",
        "请说明您当时在做什么、期望发生什么、实际发生了什么。设备和 iOS 版本信息也有帮助，如果您手边有的话。",
    ]),
    // site
    ("Douze animations restent à y passer. La catégorie reste non déclarée jusque-là : une animation oubliée rendrait la déclaration fausse.", [
        "Twelve animations are still to be moved over to it. Until then the category stays undeclared: one forgotten animation would make the declaration false.",
        "Quedan doce animaciones por pasar a él. Hasta entonces, la categoría sigue sin declararse: una animación olvidada haría falsa la declaración.",
        "Zwölf Animationen müssen noch darauf umgestellt werden. Bis dahin bleibt die Kategorie undeklariert: Eine vergessene Animation würde die Deklaration falsch machen.",
        "נותרו עוד שתים־עשרה אנימציות להעביר דרכו. עד אז הקטגוריה נשארת לא מוצהרת: אנימציה אחת שנשכחה הייתה הופכת את ההצהרה לשקרית.",
        "まだ12個のアニメーションをこの仕組みに移す必要があります。それまでこのカテゴリは申告しません。1つでも見落としたアニメーションがあれば、申告が偽りになるからです。",
        "还有十二个动画有待接入这一机制。在此之前，该类别仍不申报：只要漏掉一个动画，申报就是假的。",
    ]),
    // site
    ("Droit applicable", [
        "Governing law",
        "Ley aplicable",
        "Anwendbares Recht",
        "הדין החל",
        "準拠法",
        "适用法律",
    ]),
    // site
    ("Droit français.", [
        "French law.",
        "Derecho francés.",
        "Französisches Recht.",
        "הדין הצרפתי.",
        "フランス法に準拠します。",
        "法国法律。",
    ]),
    // site
    ("Définir, en grec, se dit ~horismos~ — de ~horos~, la borne, la pierre plantée en limite d'un champ. Définir, c'est tracer une frontière autour d'une chose pour la séparer de ce qu'elle n'est pas. Et pour tracer une frontière, il faut se tenir *dehors*. Une langue de définition suppose donc deux choses : un réel déjà là, complet, et un locuteur en surplomb qui le découpe.", [
        "To define, in Greek, is ~horismos~ — from ~horos~, the boundary stone, the stone planted at the edge of a field. To define is to draw a border around a thing to separate it from what it is not. And to draw a border, you must stand *outside*. A language of definition therefore assumes two things: a reality already there, complete, and a speaker standing above it who cuts it up.",
        "Definir, en griego, se dice ~horismos~ — de ~horos~, el mojón, la piedra plantada en el límite de un campo. Definir es trazar una frontera alrededor de una cosa para separarla de lo que no es. Y para trazar una frontera hay que situarse *fuera*. Una lengua de definición supone, pues, dos cosas: una realidad ya presente, completa, y un hablante situado por encima que la recorta.",
        "Definieren heißt auf Griechisch ~horismos~ — von ~horos~, der Grenzstein, der am Rand eines Feldes gesetzte Stein. Definieren heißt, eine Grenze um ein Ding zu ziehen, um es von dem zu trennen, was es nicht ist. Und um eine Grenze zu ziehen, muss man *draußen* stehen. Eine Sprache der Definition setzt also zweierlei voraus: ein schon vorhandenes, vollständiges Wirkliches und einen Sprecher, der darüber steht und es zerschneidet.",
        "להגדיר, ביוונית, הוא ~horismos~ – מן ~horos~, הגבול, האבן הנעוצה בקצה השדה. להגדיר פירושו לסמן גבול סביב דבר כדי להפריד אותו ממה שאינו. וכדי לסמן גבול צריך לעמוד *בחוץ*. שפה של הגדרה מניחה אפוא שני דברים: מציאות שכבר נמצאת, שלמה, ודובר שמשקיף עליה מלמעלה ומחלק אותה.",
        "定義することを、ギリシア語では~horismos~と言います — ~horos~、境界石、畑の境に打ち込まれた石から来ています。定義するとは、ものの周りに境界線を引き、それでないものから切り離すことです。そして境界線を引くには、*外*に立たなければなりません。だから定義の言語は二つのことを前提にしています。すでにそこにある完結した現実と、それを上から切り分ける話し手です。",
        "“定义”在希腊语里叫 ~horismos~——来自 ~horos~，界石，立在田地边界上的石头。定义，就是在一个事物周围划一道边界，把它和它所不是的东西分开。而要划边界，人必须站在*外面*。所以一种定义的语言预设了两件事：一个已经在那里、完整的实在，和一个居高临下切分它的说话者。",
    ]),
    // app
    ("Effacer", [
        "Clear",
        "Borrar",
        "Löschen",
        "ניקוי",
        "消去",
        "清除",
    ]),
    // site
    ("Elle n'est pas encore sur l'App Store. Elle s'essaie dès maintenant.", [
        "It isn't on the App Store yet. You can try it now.",
        "Todavía no está en el App Store. Se puede probar desde ya.",
        "Sie ist noch nicht im App Store. Man kann sie schon jetzt ausprobieren.",
        "היא עדיין לא ב־App Store. אפשר לנסות אותה כבר עכשיו.",
        "まだApp Storeにはありません。今すぐ試せます。",
        "它还没有上架 App Store。现在就可以试用。",
    ]),
    // site
    ("Elle ne lui est pas imposée. Elle est *achetée*, par le grand prêtre, avec l'argent du Temple. Et les {{kohănīm}} — les prêtres du Temple — y courent : le récit de *Maccabées* les montre délaissant le service pour la palestre.", [
        "It is not imposed on the city. It is *bought*, by the high priest, with the Temple's money. And the {{kohănīm}} — the priests of the Temple — rush there: the account in *Maccabees* shows them abandoning the service for the wrestling ground.",
        "No se le impone. Es *comprada*, por el sumo sacerdote, con el dinero del Templo. Y los {{kohănīm}} — los sacerdotes del Templo — acuden corriendo: el relato de *Macabeos* los muestra abandonando el servicio por la palestra.",
        "Sie wird ihr nicht aufgezwungen. Sie wird *gekauft*, vom Hohenpriester, mit dem Geld des Tempels. Und die {{kohănīm}} — die Priester des Tempels — eilen dorthin: Der Bericht der *Makkabäer* zeigt, wie sie den Dienst für die Palästra verlassen.",
        "היא אינה נכפית עליה. היא *נקנית*, בידי הכוהן הגדול, בכסף המקדש. וה־{{kohănīm}} (<<כֹּהֲנִים>>) – כוהני המקדש – רצים לשם: הסיפור ב*ספר מקבים* מראה אותם מזניחים את עבודת המקדש למען הפלסטרה.",
        "町はそれを押しつけられたのではありません。大祭司が神殿の金で*買った*のです。そして{{kohănīm}}（コハ˘ニーㇺ） — 神殿の祭司たち — はそこへ駆けつけます。*マカバイ記*の物語は、彼らが務めをおろそかにして競技場へ向かう姿を描いています。",
        "这不是强加给它的。它是被大祭司用圣殿的钱*买来*的。而 {{kohănīm}}（科哈˘尼¯姆）——圣殿的祭司们——蜂拥而去：*马加比书*的记述描写他们撇下圣职，奔向角力场。",
    ]),
    // site
    ("Elle ne touche que le texte, jamais la navigation ni ce panneau — une chrome qui grandit avec le corps mange la place où ce texte s'affiche. Le zoom du navigateur, lui, agrandit tout, et les deux se multiplient.", [
        "It touches only the text, never the navigation or this panel: chrome that grows with the body eats the room where the text is shown. The browser's zoom enlarges everything, and the two multiply.",
        "Solo toca el texto, nunca la navegación ni este panel: una interfaz que crece con el cuerpo se come el espacio donde se muestra el texto. El zoom del navegador, en cambio, lo agranda todo, y los dos se multiplican.",
        "Sie betrifft nur den Text, nie die Navigation oder dieses Feld: Eine Oberfläche, die mit dem Grundtext wächst, frisst den Platz, an dem der Text steht. Der Zoom des Browsers vergrößert alles, und beides multipliziert sich.",
        "הוא נוגע רק בטקסט, לעולם לא בניווט או בחלונית הזו: ממשק שגדל עם גוף הטקסט אוכל את המקום שבו הטקסט מוצג. הזום של הדפדפן מגדיל הכול, והשניים מוכפלים זה בזה.",
        "変わるのは本文だけで、ナビゲーションやこのパネルは変わりません。本文とともに大きくなる操作部は、本文を表示する場所を奪ってしまうからです。ブラウザのズームはすべてを拡大し、二つは掛け合わされます。",
        "它只改变正文，从不改变导航和这个面板：随正文一起变大的界面，会挤占正文显示的位置。浏览器的缩放则放大一切，两者相乘。",
    ]),
    // site
    ("Elle passe par le {{tsèlèm|tselem}}. Dans tout le Proche-Orient ancien, un *tsèlèm* est la statue d'un roi, dressée dans une province qu'il ne peut pas gouverner en personne : elle y tient sa présence et son autorité. L'être humain est le {{tsèlèm|tselem}} d'{{ʾĔlohīm|ʾelohim}} sur la Terre.", [
        "It runs through the {{tsèlèm|tselem}}. Throughout the ancient Near East, a *tsèlèm* is the statue of a king, erected in a province he cannot govern in person: there it holds his presence and his authority. The human being is the {{tsèlèm|tselem}} of {{ʾĔlohīm|ʾelohim}} on the Earth.",
        "Pasa por el {{tsèlèm|tselem}}. En todo el Próximo Oriente antiguo, un *tsèlèm* es la estatua de un rey, erigida en una provincia que no puede gobernar en persona: allí sostiene su presencia y su autoridad. El ser humano es el {{tsèlèm|tselem}} de {{ʾĔlohīm|ʾelohim}} en la Tierra.",
        "Sie verläuft durch den {{tsèlèm|tselem}}. Im ganzen Alten Orient ist ein *tsèlèm* die Statue eines Königs, aufgestellt in einer Provinz, die er nicht persönlich regieren kann: Dort hält sie seine Gegenwart und seine Autorität. Der Mensch ist der {{tsèlèm|tselem}} von {{ʾĔlohīm|ʾelohim}} auf der Erde.",
        "הקו עובר דרך ה־{{tsèlèm|tselem}} (<<צֶלֶם>>). בכל המזרח הקדום, *צֶלֶם* הוא פסל של מלך, המוצב במחוז שאינו יכול למשול בו בעצמו: הפסל מחזיק שם את נוכחותו ואת סמכותו. האדם הוא ה־{{tsèlèm|tselem}} (<<צֶלֶם>>) של {{ʾĔlohīm|ʾelohim}} (<<אֱלֹהִים>>) על הארץ.",
        "線は{{tsèlèm|tselem}}（ツェレ゚ㇺ）を通ります。古代オリエント全域で、*tsèlèm*とは王の像で、王が自ら治めることのできない地方に立てられ、そこで王の存在と権威を担います。人は地における{{ʾĔlohīm|ʾelohim}}（エ˘ロ゚ヒーㇺ）の{{tsèlèm|tselem}}（ツェレ゚ㇺ）です。",
        "界线在 {{tsèlèm|tselem}}（蔡列姆） 上。在整个古代近东，*tsèlèm* 是一位君王的像，立在他无法亲自治理的省份，在那里代表他的临在和权柄。人是 {{ʾĔlohīm|ʾelohim}}（艾˘罗熙¯姆） 在地上的 {{tsèlèm|tselem}}（蔡列姆）。",
    ]),
    // site
    ("En ==Bə-řéʾshīth== 1:4, la Septante rend {{tōv|tov}} par ~kalon~ — « beau ». D'un verdict d'inspection, on passe à un jugement esthétique, puis, par le latin, à un jugement moral. {{Tōv|tov}} ne dit ni la beauté ni la vertu : il dit que la chose accomplit sa fonction.", [
        "In ==Bə-řéʾshīth== 1:4, the Septuagint renders {{tōv|tov}} as ~kalon~ — “beautiful.” From a verdict of inspection, one moves to an aesthetic judgment, then, through Latin, to a moral judgment. {{Tōv|tov}} says neither beauty nor virtue: it says that the thing accomplishes its function.",
        "En ==Bə-řéʾshīth== 1:4, la Septuaginta traduce {{tōv|tov}} por ~kalon~ — «bello». De un veredicto de inspección se pasa a un juicio estético, y luego, por el latín, a un juicio moral. {{Tōv|tov}} no dice ni la belleza ni la virtud: dice que la cosa cumple su función.",
        "In ==Bə-řéʾshīth== 1:4 gibt die Septuaginta {{tōv|tov}} mit ~kalon~ wieder — „schön“. Von einem Prüfurteil geht man zu einem ästhetischen Urteil über, dann, über das Lateinische, zu einem moralischen. {{Tōv|tov}} sagt weder Schönheit noch Tugend: Es sagt, dass das Ding seine Funktion erfüllt.",
        "ב־==בראשית== 1:4, תרגום השבעים מתרגם את {{tōv|tov}} (<<טוֹב>>) ב־~kalon~ – \"יפה\". מפסק דין של בדיקה עוברים לשיפוט אסתטי, ואחר כך, דרך הלטינית, לשיפוט מוסרי. {{Tōv|tov}} (<<טוֹב>>) אינו אומר לא יופי ולא מידה טובה: הוא אומר שהדבר ממלא את תפקידו.",
        "==Bə-řéʾshīth==（ベ˘＝レーʾシーㇲ゚） 1:4で、七十人訳は{{tōv|tov}}（トーヴ）を~kalon~ — 「美しい」 — と訳します。点検の判定から美的な判断へ、そしてラテン語を経て道徳的な判断へと移ります。{{Tōv|tov}}（トーヴ）は美も徳も言っていません。そのものが機能を果たしている、と言っているのです。",
        "在 ==Bə-řéʾshīth==（伯-嘞′席¯思） 1:4，七十士译本把 {{tōv|tov}}（托¯弗） 译成 ~kalon~——“美”。从一个验收的判定，变成一个审美的判断，再经由拉丁语变成一个道德的判断。{{Tōv|tov}}（托¯弗） 说的既不是美，也不是德：它说的是这东西完成了它的功能。",
    ]),
    // app
    ("En grec", [
        "In Greek",
        "En griego",
        "Auf Griechisch",
        "ביוונית",
        "ギリシア語で",
        "希腊语",
    ]),
    // site
    ("En test : pas encore sur l'App Store.", [
        "In testing: not on the App Store yet.",
        "En pruebas: todavía no está en el App Store.",
        "In der Testphase: noch nicht im App Store.",
        "בבדיקה: עדיין לא ב־App Store.",
        "テスト中：App Storeではまだ公開されていません。",
        "测试中：尚未在 App Store 上架。",
    ]),
    // site
    ("En utilisant le site `ontbible.com` ou l'application La Bible ONT, vous acceptez ce qui suit.", [
        "By using the `ontbible.com` site or the ONT Bible app, you accept the following.",
        "Al utilizar el sitio `ontbible.com` o la aplicación La Biblia ONT, usted acepta lo que sigue.",
        "Mit der Nutzung der Website `ontbible.com` oder der ONT-Bibel-App akzeptieren Sie Folgendes.",
        "השימוש באתר `ontbible.com` או באפליקציה התנ״ך ONT מהווה הסכמה לאמור להלן.",
        "サイト `ontbible.com` またはアプリ「ONT聖書」を利用することで、以下の内容に同意したことになります。",
        "使用网站 `ontbible.com` 或 ONT圣经应用，即表示您接受以下条款。",
    ]),
    // app
    ("Enregistrer", [
        "Save",
        "Guardar",
        "Sichern",
        "שמירה",
        "保存",
        "存储",
    ]),
    // site
    ("Entrer", [
        "Enter",
        "Entrar",
        "Eintreten",
        "להיכנס",
        "入る",
        "进入",
    ]),
    // site
    ("Entrer dans le corpus", [
        "Enter the corpus",
        "Entrar en el corpus",
        "Ins Korpus eintreten",
        "להיכנס לכתבים",
        "書物に入る",
        "进入经书",
    ]),
    // app
    ("Entrées de lexique", [
        "Lexicon entries",
        "Entradas del léxico",
        "Lexikoneinträge",
        "ערכי מילון",
        "辞典の項目",
        "词典条目",
    ]),
    // site
    ("Et c'est le bon cadre", [
        "And it is the right frame",
        "Y es el marco correcto",
        "Und es ist der richtige Rahmen",
        "וזו המסגרת הנכונה",
        "そして、それが正しい枠組みである",
        "而它就是对的框架",
    ]),
    // site
    ("Et cela tient à une différence plus profonde encore, qui touche la façon dont chaque langue *porte* le sens. Le grec — et le français après lui — *analyse*. Le mot vient d'~analusis~, délier, défaire en éléments séparés. Une pensée qui analyse multiplie les mots pour multiplier les distinctions, et chaque mot occupe alors une case close : le grec a ~erōs~, ~filia~ et ~agapē~ là où nous disons l'amour, ~khronos~ et ~kairos~ là où nous disons le temps. L'ensemble forme une grille, et la précision vient de la finesse du découpage.", [
        "And this rests on a deeper difference still, which touches the way each language *carries* meaning. Greek — and English after it — *analyzes*. The word comes from ~analusis~, to untie, to undo into separate elements. A thought that analyzes multiplies words to multiply distinctions, and each word then occupies a closed box: Greek has ~erōs~, ~filia~ and ~agapē~ where we say love, ~khronos~ and ~kairos~ where we say time. The whole forms a grid, and precision comes from the fineness of the cutting.",
        "Y esto se debe a una diferencia más profunda aún, que toca el modo en que cada lengua *lleva* el sentido. El griego — y el español después de él — *analiza*. La palabra viene de ~analusis~, desatar, deshacer en elementos separados. Un pensamiento que analiza multiplica las palabras para multiplicar las distinciones, y cada palabra ocupa entonces una casilla cerrada: el griego tiene ~erōs~, ~filia~ y ~agapē~ donde nosotros decimos amor, ~khronos~ y ~kairos~ donde decimos tiempo. El conjunto forma una cuadrícula, y la precisión viene de la finura del recorte.",
        "Und das hängt an einem noch tieferen Unterschied, der berührt, wie jede Sprache Bedeutung *trägt*. Das Griechische — und das Deutsche nach ihm — *analysiert*. Das Wort kommt von ~analusis~, auflösen, in getrennte Bestandteile zerlegen. Ein Denken, das analysiert, vervielfacht die Wörter, um die Unterscheidungen zu vervielfachen, und jedes Wort belegt dann ein geschlossenes Fach: Das Griechische hat ~erōs~, ~filia~ und ~agapē~, wo wir Liebe sagen, ~khronos~ und ~kairos~, wo wir Zeit sagen. Das Ganze bildet ein Raster, und die Genauigkeit kommt von der Feinheit des Zuschnitts.",
        "וזה נוגע להבדל עמוק עוד יותר, בדרך שבה כל שפה *נושאת* את המשמעות. היוונית – והצרפתית אחריה – *מנתחת*. המילה באה מ־~analusis~, להתיר, לפרק ליסודות נפרדים. מחשבה שמנתחת מרבה מילים כדי להרבות הבחנות, וכל מילה תופסת אז תא סגור: ליוונית יש ~erōs~, ~filia~ ו־~agapē~ במקום שבו הצרפתית אומרת \"אהבה\", ו־~khronos~ ו־~kairos~ במקום שבו היא אומרת \"זמן\". השלם יוצר רשת, והדיוק בא מעדינות החיתוך.",
        "そしてこれは、さらに深い違い、それぞれの言語が意味を*担う*仕方に関わる違いから来ています。ギリシア語は — そしてその後のフランス語も — *分析*します。この語は~analusis~、ほどくこと、別々の要素に分解することから来ています。分析する思考は、区別を増やすために語を増やし、すると各語は閉じた枠を一つ占めることになります。私たちが「愛」と言うところに、ギリシア語には~erōs~、~filia~、~agapē~があり、私たちが「時」と言うところに~khronos~と~kairos~があります。全体は一つの格子をなし、精確さは切り分けの細かさから来ます。",
        "而这来自一个更深的差异，关乎每种语言怎样*承载*意义。希腊语——以及后来的法语——*分析*。这个词来自 ~analusis~，解开，拆成分离的元素。一种分析的思维用增加词来增加区分，于是每个词都占一个封闭的格子：我们说“爱”的地方，希腊语有 ~erōs~、~filia~ 和 ~agapē~；我们说“时间”的地方，它有 ~khronos~ 和 ~kairos~。整体构成一张网格，精确来自切分的细密。",
    ]),
    // site
    ("Et la preuve n'est pas une interprétation : elle est dans le lexique. En hébreu, {{dāvāř|davar}} veut dire la parole *et* la chose — le même mot, sans métaphore. Il nous faut deux mots français parce que nous tenons pour évident qu'il s'agit de deux réalités. L'hébreu ne les distingue pas, et ce n'est pas une pauvreté de vocabulaire : c'est que dans ce cadre elles ne sont pas séparées. Une langue garde dans ses mots l'ontologie de ceux qui l'ont parlée.", [
        "And the proof is not an interpretation: it is in the lexicon. In Hebrew, {{dāvāř|davar}} means the word *and* the thing — the same word, without metaphor. We need two English words because we take it as obvious that these are two realities. Hebrew does not distinguish them, and this is not a poverty of vocabulary: it is that in this frame they are not separate. A language keeps in its words the ontology of those who spoke it.",
        "Y la prueba no es una interpretación: está en el léxico. En hebreo, {{dāvāř|davar}} quiere decir la palabra *y* la cosa — el mismo término, sin metáfora. Necesitamos dos palabras españolas porque damos por evidente que se trata de dos realidades. El hebreo no las distingue, y no es una pobreza de vocabulario: es que en este marco no están separadas. Una lengua guarda en sus palabras la ontología de quienes la hablaron.",
        "Und der Beweis ist keine Auslegung: Er steht im Wortschatz. Im Hebräischen heißt {{dāvāř|davar}} das Wort *und* die Sache — dasselbe Wort, ohne Metapher. Wir brauchen zwei deutsche Wörter, weil wir für selbstverständlich halten, dass es sich um zwei Wirklichkeiten handelt. Das Hebräische unterscheidet sie nicht, und das ist keine Armut des Wortschatzes: In diesem Rahmen sind sie nicht getrennt. Eine Sprache bewahrt in ihren Wörtern die Ontologie derer, die sie gesprochen haben.",
        "וההוכחה אינה פרשנות: היא במילון. בעברית של המקרא, {{dāvāř|davar}} (<<דָּבָר>>) פירושו הדיבור *וגם* הדבר – אותה מילה, בלי מטפורה. בצרפתית צריך שתי מילים, כי לדוברי הצרפתית מובן מאליו שמדובר בשתי מציאויות. העברית של המקרא אינה מבחינה ביניהן, ואין זה עוני של אוצר מילים: במסגרת הזאת הן אינן נפרדות. שפה שומרת במילותיה את האונטולוגיה של מי שדיברו בה.",
        "そしてその証拠は解釈ではありません。語彙の中にあります。ヘブライ語で{{dāvāř|davar}}（ダーヴァーㇽ）は、言葉*と*物を意味します — 同じ一語で、比喩ではなく。私たちには日本語で二つの語が要ります。それが二つの現実だということを当然と思っているからです。ヘブライ語はそれを区別しません。それは語彙の貧しさではありません。この枠組みでは、二つが分かれていないのです。言語は、それを話した人々の存在論を、その語の中に保っています。",
        "而证据不是一种解释：它就在词汇里。在希伯来语里，{{dāvāř|davar}}（达¯瓦¯尔） 意思是话语*和*事物——同一个词，不是比喻。我们在中文里需要两个词，因为我们认定这是两种实在，理所当然。希伯来语不区分它们，这不是词汇贫乏：而是在这个框架里，它们本来没有分开。一种语言在它的词里保存着说它的人的本体论。",
    ]),
    // site
    ("Et le mécanisme de ces champs est dans la structure même de la langue : la **racine**. Trois consonnes portent un domaine, et tout ce qui en dérive y participe. De *k-b-d*, être lourd, viennent la {{kāvōd|kavod}} — le poids d'une réalité dans l'ordre — et *kāvéd*, le foie, l'organe lourd du corps. Un lecteur hébreu entend la parenté en lisant. Le français lit « gloire » et « foie » et n'entend rien du tout, parce que le lien n'est pas une curiosité d'étymologiste : il est vivant, actif à chaque emploi.", [
        "And the mechanism of these fields lies in the very structure of the language: the **root**. Three consonants carry a domain, and everything derived from it shares in it. From *k-b-d*, to be heavy, come {{kāvōd|kavod}} — the weight of a reality in the order — and *kāvéd*, the liver, the heavy organ of the body. A Hebrew reader hears the kinship while reading. English reads “glory” and “liver” and hears nothing at all, because the link is not an etymologist's curiosity: it is alive, active in every use.",
        "Y el mecanismo de estos campos está en la estructura misma de la lengua: la **raíz**. Tres consonantes llevan un dominio, y todo lo que deriva de ellas participa de él. De *k-b-d*, ser pesado, vienen la {{kāvōd|kavod}} — el peso de una realidad en el orden — y *kāvéd*, el hígado, el órgano pesado del cuerpo. Un lector hebreo oye el parentesco al leer. El español lee «gloria» e «hígado» y no oye nada, porque el vínculo no es una curiosidad de etimólogo: está vivo, activo en cada uso.",
        "Und der Mechanismus dieser Felder liegt in der Struktur der Sprache selbst: der **Wurzel**. Drei Konsonanten tragen ein Gebiet, und alles, was davon abgeleitet ist, hat daran teil. Von *k-b-d*, schwer sein, kommen die {{kāvōd|kavod}} — das Gewicht einer Wirklichkeit in der Ordnung — und *kāvéd*, die Leber, das schwere Organ des Körpers. Ein hebräischer Leser hört die Verwandtschaft beim Lesen. Das Deutsche liest „Herrlichkeit“ und „Leber“ und hört gar nichts, denn die Verbindung ist keine Kuriosität für Etymologen: Sie ist lebendig, wirksam bei jedem Gebrauch.",
        "והמנגנון של השדות האלה נמצא במבנה השפה עצמו: ה**שורש**. שלושה עיצורים נושאים תחום, וכל מה שנגזר מהם שותף בו. מן *כ־ב־ד*, להיות כבד, באים ה־{{kāvōd|kavod}} (<<כָּבוֹד>>) – משקלה של מציאות בתוך הסדר – ו*כָּבֵד*, האיבר הכבד שבגוף. קורא עברי שומע את הקרבה תוך כדי קריאה. הצרפתית קוראת \"gloire\" ו־\"foie\" ואינה שומעת דבר, כי הקשר אינו קוריוז של אטימולוגים: הוא חי, פעיל בכל שימוש.",
        "そしてこの場の仕組みは、言語の構造そのものの中にあります。**語根**です。三つの子音が一つの領域を担い、そこから派生するものはすべてその領域にあずかります。*k-b-d*、「重い」から、{{kāvōd|kavod}}（カーヴォーㇳ゙） — 秩序の中での現実の重み — と、*kāvéd*、肝臓、体の重い臓器が生まれます。ヘブライ語の読み手は、読みながらその縁を聞き取ります。日本語の読み手は「栄光」と「肝臓」を読んで、何も聞き取りません。その結びつきは語源学者の珍品ではなく、生きていて、使われるたびに働いているのに。",
        "而这些场的机制就在语言的结构本身里：**词根**。三个辅音承载一个领域，从它派生的一切都参与其中。从 *k-b-d*，“重”，来了 {{kāvōd|kavod}}（卡¯沃¯德）——一个实在在秩序里的分量——还有 *kāvéd*，肝，身体里沉重的器官。希伯来读者一读就听见这层亲缘。中文读者读到“荣耀”和“肝”，什么也听不见——可这层联系不是词源学家的珍玩：它是活的，每次使用都在起作用。",
    ]),
    // site
    ("Et voilà pourquoi ce travail s'appelle l'ONT. Le nom dit à quel étage il se fait. Une traduction change des mots ; celle-ci change ce que les mots supposent — c'est ce qui en fait une restitution, et non une version de plus.", [
        "And that is why this work is called the ONT. The name says on which floor it is done. A translation changes words; this one changes what the words assume — that is what makes it a restoration, and not one more version.",
        "Y por eso este trabajo se llama la ONT. El nombre dice en qué piso se hace. Una traducción cambia palabras; esta cambia lo que las palabras suponen — eso es lo que la convierte en una restitución, y no en una versión más.",
        "Und deshalb heißt diese Arbeit die ONT. Der Name sagt, in welchem Stockwerk sie geschieht. Eine Übersetzung ändert Wörter; diese ändert, was die Wörter voraussetzen — das macht sie zu einer Wiederherstellung und nicht zu einer weiteren Fassung.",
        "ולכן העבודה הזאת נקראת ONT. השם אומר באיזו קומה היא נעשית. תרגום מחליף מילים; זה מחליף את מה שהמילים מניחות – וזה מה שעושה אותו לשחזור, ולא לעוד גרסה.",
        "そしてこれが、この仕事がONTと呼ばれる理由です。名前が、どの階で仕事がなされるかを言っています。翻訳は言葉を変えます。これは、言葉が前提にしているものを変えます — だからこれは復元であって、もう一つの訳ではないのです。",
        "这就是为什么这项工作叫 ONT。名字说出了它在哪一层进行。一个译本改的是词；这一个改的是词所预设的东西——这就是它成为复原、而不是又一个译本的原因。",
    ]),
    // app
    ("Fermer", [
        "Close",
        "Cerrar",
        "Schließen",
        "סגירה",
        "閉じる",
        "关闭",
    ]),
    // site
    ("Fiche d'un terme", [
        "A term's entry",
        "Ficha de un término",
        "Eintrag eines Begriffs",
        "ערך של מונח",
        "語の項目",
        "词条",
    ]),
    // app
    ("Fiche introuvable", [
        "Entry not found",
        "Ficha no encontrada",
        "Eintrag nicht gefunden",
        "הערך לא נמצא",
        "項目が見つかりません",
        "未找到词条",
    ]),
    // site
    ("Fiches précédentes", [
        "Previous entries",
        "Fichas anteriores",
        "Vorherige Einträge",
        "הערכים הקודמים",
        "前の項目",
        "前面的词条",
    ]),
    // site
    ("Fiches suivantes", [
        "Next entries",
        "Fichas siguientes",
        "Weitere Einträge",
        "הערכים הבאים",
        "次の項目",
        "后面的词条",
    ]),
    // site
    ("Fil d'Ariane", [
        "Breadcrumb",
        "Ruta de navegación",
        "Brotkrumen",
        "פירורי לחם",
        "パンくずリスト",
        "面包屑导航",
    ]),
    // app
    ("Filtre", [
        "Filter",
        "Filtro",
        "Filter",
        "סינון",
        "絞り込み",
        "筛选",
    ]),
    // site
    ("Filtrer par couleur", [
        "Filter by color",
        "Filtrar por color",
        "Nach Farbe filtern",
        "סינון לפי צבע",
        "色で絞り込む",
        "按颜色筛选",
    ]),
    // app
    ("Fonte", [
        "Font",
        "Fuente",
        "Schrift",
        "גופן",
        "フォント",
        "字体",
    ]),
    // app
    ("Formes", [
        "Forms",
        "Formas",
        "Formen",
        "צורות",
        "語形",
        "词形",
    ]),
    // site
    ("Fournis tels quels", [
        "Provided as is",
        "Se ofrecen tal cual",
        "Bereitgestellt wie besehen",
        "מסופקים כמות שהם",
        "現状のまま提供",
        "按现状提供",
    ]),
    // site
    ("Garder", [
        "Keep",
        "Guardar",
        "Bewahren",
        "לשמור",
        "とどめる",
        "保存",
    ]),
    // app
    ("Gloses", [
        "Glosses",
        "Glosas",
        "Glossen",
        "ביאורים",
        "注解",
        "注释",
    ]),
    // site
    ("Gratuite. Sans publicité, sans achat.", [
        "Free. No ads, no purchases.",
        "Gratuita. Sin publicidad, sin compras.",
        "Kostenlos. Ohne Werbung, ohne Käufe.",
        "בחינם. בלי פרסומות, בלי רכישות.",
        "無料。広告なし、課金なし。",
        "免费。无广告，无内购。",
    ]),
    // app
    ("Grec", [
        "Greek",
        "Griego",
        "Griechisch",
        "יוונית",
        "ギリシア語",
        "希腊文",
    ]),
    // app
    ("Géométrique — la fonte de l'édition imprimée", [
        "Geometric — the typeface of the printed edition",
        "Geométrica: la fuente de la edición impresa",
        "Geometrisch — die Schrift der gedruckten Ausgabe",
        "גאומטרית — הגופן של המהדורה המודפסת",
        "幾何学的 — 印刷版の書体",
        "几何体——印刷版所用字体",
    ]),
    // site
    ("Hors ligne", [
        "Offline",
        "Sin conexión",
        "Offline",
        "בלי חיבור",
        "オフライン",
        "离线",
    ]),
    // app
    ("Hébreu", [
        "Hebrew",
        "Hebreo",
        "Hebräisch",
        "עברית",
        "ヘブライ語",
        "希伯来文",
    ]),
    // app
    ("Hébreu de l'interface", [
        "Hebrew of the interface",
        "Hebreo de la interfaz",
        "Hebräisch der Oberfläche",
        "עברית של הממשק",
        "インターフェースのヘブライ語",
        "界面希伯来文",
    ]),
    // app
    ("Hébreu du texte", [
        "Hebrew of the text",
        "Hebreo del texto",
        "Hebräisch des Textes",
        "עברית של הטקסט",
        "本文のヘブライ語",
        "正文希伯来文",
    ]),
    // site
    ("IIIᵉ siècle av.", [
        "3rd century BCE",
        "siglo III a. C.",
        "3. Jh. v. Chr.",
        "המאה ה־3 לפנה״ס",
        "前3世紀",
        "公元前3世纪",
    ]),
    // site
    ("IVᵉ–Vᵉ siècle", [
        "4th–5th century",
        "siglos IV–V",
        "4.–5. Jh.",
        "המאות ה־4–5",
        "4–5世紀",
        "公元4–5世纪",
    ]),
    // site
    ("Il faut assumer une ironie au passage : « ontologie » est un mot grec — ~ta onta~, les étants, et ~logos~. Nous empruntons donc son mot à la pensée dont nous défaisons le cadre. C'est assumé : c'est le seul mot dont le français dispose pour désigner cet étage, et refuser de l'employer reviendrait à ne pas pouvoir dire de quoi il s'agit. On lui emprunte le mot. Rien d'autre.", [
        "An irony must be owned along the way: “ontology” is a Greek word — ~ta onta~, the things that are, and ~logos~. So we borrow its word from the thought whose frame we are undoing. This is deliberate: it is the only word English has for this floor, and refusing to use it would mean being unable to say what is at stake. We borrow the word from it. Nothing else.",
        "Hay que asumir una ironía de paso: «ontología» es una palabra griega — ~ta onta~, los entes, y ~logos~. Tomamos, pues, prestada su palabra del pensamiento cuyo marco deshacemos. Es deliberado: es la única palabra de que dispone el español para designar este piso, y negarse a emplearla sería no poder decir de qué se trata. Le tomamos prestada la palabra. Nada más.",
        "Eine Ironie muss man dabei in Kauf nehmen: „Ontologie“ ist ein griechisches Wort — ~ta onta~, das Seiende, und ~logos~. Wir borgen uns also das Wort von dem Denken, dessen Rahmen wir auflösen. Das ist bewusst so: Es ist das einzige Wort, über das das Französische für dieses Stockwerk verfügt, und es nicht zu gebrauchen hieße, nicht sagen zu können, worum es geht. Wir borgen uns das Wort. Sonst nichts.",
        "צריך לקבל אירוניה אחת בדרך: \"אונטולוגיה\" היא מילה יוונית – ~ta onta~, הנמצאים, ו־~logos~. אנחנו שואלים אפוא את המילה מן המחשבה שאת המסגרת שלה אנחנו מפרקים. זה מכוון: זו המילה היחידה שיש לצרפתית כדי לכנות את הקומה הזאת, ולסרב להשתמש בה פירושו לא להיות מסוגלים לומר במה מדובר. שואלים ממנה את המילה. שום דבר אחר.",
        "ここで一つの皮肉を引き受けなければなりません。「存在論」はギリシア語から来た言葉です — ~ta onta~、存在するもの、そして~logos~。つまり私たちは、自分たちが枠組みを解体しようとしている思想から、その言葉を借りているのです。それは承知の上です。日本語がこの階を指すのに持っている言葉はこれしかなく、使うのを拒めば、何の話なのかを言えなくなるからです。借りるのは言葉だけ。ほかには何も。",
        "顺带得承认一个讽刺：“本体论”是从希腊语来的词——~ta onta~，存在者，加上 ~logos~。所以我们是向那个我们正在拆解其框架的思想借了这个词。这是自觉的：中文要指称这一层，只有这个词，拒绝用它，就等于说不出我们在谈什么。我们借的是词。别的什么也不借。",
    ]),
    // site
    ("Il faut savoir ce que *connaître* veut dire en hébreu. *Yada* est toujours participatif et engageant : on ne connaît pas une chose en la regardant du dehors, on la connaît en étant dedans. L'adam possède déjà cette *da'at* — c'est depuis elle qu'il nomme les vivants, depuis l'intérieur de l'ordre.", [
        "One must know what *to know* means in Hebrew. *Yada* is always participatory and engaging: one does not know a thing by looking at it from outside, one knows it by being inside. The adam already possesses this *da'at* — it is from within it that he names the living creatures, from inside the order.",
        "Hay que saber lo que *conocer* quiere decir en hebreo. *Yada* es siempre participativo y comprometedor: no se conoce una cosa mirándola desde fuera, se la conoce estando dentro. El adam ya posee esta *da'at* — es desde ella como nombra a los vivientes, desde el interior del orden.",
        "Man muss wissen, was *erkennen* im Hebräischen heißt. *Yada* ist immer teilnehmend und verpflichtend: Man erkennt ein Ding nicht, indem man es von außen betrachtet, man erkennt es, indem man darin ist. Der Adam besitzt diese *da'at* schon — aus ihr heraus benennt er die Lebewesen, aus dem Inneren der Ordnung.",
        "צריך לדעת מה פירוש *לדעת* במקרא. *יָדַע* הוא תמיד השתתפות ומחויבות: לא מכירים דבר בהסתכלות מבחוץ, מכירים אותו כשנמצאים בתוכו. לאדם כבר יש את ה*דַּעַת* הזאת – ממנה הוא קורא שמות לבעלי החיים, מתוך הסדר.",
        "ヘブライ語で*知る*が何を意味するかを知っておかなければなりません。*Yada*はいつも参与的で、身を投じるものです。ものを外から眺めて知るのではなく、内にいることで知るのです。adamはすでにこの*da'at*を持っています — 生きものに名を与えるのも、そこから、秩序の内側からです。",
        "得先知道*认识*在希伯来语里是什么意思。*Yada* 总是参与性的、投身其中的：人不是从外面看着一个东西来认识它，而是身在其中来认识它。adam 已经拥有这种 *da'at*——他正是从它出发、从秩序的内部去给活物命名。",
    ]),
    // site
    ("Il fonctionne en fonctions. C'est l'ontologie hébraïque antique. Et ce n'est pas un cadre parmi d'autres — c'est le bon.", [
        "It works in functions. This is ancient Hebrew ontology. And it is not one frame among others — it is the right one.",
        "Funciona en funciones. Es la ontología hebrea antigua. Y no es un marco entre otros — es el correcto.",
        "Es funktioniert in Funktionen. Das ist die althebräische Ontologie. Und das ist nicht ein Rahmen unter anderen — es ist der richtige.",
        "היא פועלת בתפקידים. זו האונטולוגיה העברית הקדומה. והיא אינה עוד מסגרת אחת מני רבות – היא המסגרת הנכונה.",
        "現実は機能で動きます。それが古代ヘブライの存在論です。そしてこれは数ある枠組みの一つではありません — 正しい枠組みです。",
        "它靠功能运作。这就是古代希伯来本体论。而且它不是众多框架中的一个——它是对的那一个。",
    ]),
    // site
    ("Il n'y a pas de version Android, et il serait malhonnête d'écrire « bientôt » sans date. Mais ce site **s'installe**, et le résultat ressemble de près à une app : une icône sur l'écran d'accueil, un nom, et l'ouverture en plein écran sans barre de navigateur.", [
        "There is no Android version, and it would be dishonest to write “soon” without a date. But this site **installs**, and the result looks a lot like an app: an icon on the home screen, a name, and opening full screen without a browser bar.",
        "No hay versión para Android, y sería deshonesto escribir «pronto» sin fecha. Pero este sitio **se instala**, y el resultado se parece mucho a una app: un icono en la pantalla de inicio, un nombre, y la apertura a pantalla completa sin barra de navegador.",
        "Es gibt keine Android-Version, und es wäre unehrlich, „bald“ ohne Datum zu schreiben. Aber diese Website **lässt sich installieren**, und das Ergebnis sieht einer App sehr ähnlich: ein Symbol auf dem Startbildschirm, ein Name, und das Öffnen im Vollbild ohne Browserleiste.",
        "אין גרסה לאנדרואיד, ויהיה זה לא הוגן לכתוב „בקרוב“ בלי תאריך. אבל את האתר הזה **אפשר להתקין**, והתוצאה דומה מאוד לאפליקציה: סמל במסך הבית, שם, ופתיחה במסך מלא בלי שורת דפדפן.",
        "Android版はありません。日付もなく「近日」と書くのは不誠実です。でもこのサイトは**インストールできます**。結果はアプリによく似ています。ホーム画面のアイコン、名前、ブラウザのバーなしの全画面表示。",
        "没有 Android 版本，不写日期就说“即将推出”是不诚实的。但这个网站**可以安装**，效果很像一个应用：主屏幕上的图标、一个名字、不带浏览器地址栏的全屏打开。",
    ]),
    // site
    ("Il n'y a pas deux lectures qui se valent. Il y a un cadre, et il y a ce qui s'est posé par-dessus.", [
        "There are not two readings of equal worth. There is a frame, and there is what was laid over it.",
        "No hay dos lecturas que valgan lo mismo. Hay un marco, y hay lo que se puso encima.",
        "Es gibt nicht zwei gleichwertige Lesarten. Es gibt einen Rahmen, und es gibt das, was sich darübergelegt hat.",
        "אין שתי קריאות ששוות זו לזו. יש מסגרת, ויש מה שהונח מעליה.",
        "等しく価値のある二つの読み方があるのではありません。一つの枠組みがあり、その上に覆いかぶさったものがあるのです。",
        "没有两种同样有效的读法。有一个框架，还有覆盖在它上面的东西。",
    ]),
    // site
    ("Il ne fait pas une traduction de plus. Il restitue — et il laisse debout ce qui ne se traduit pas.", [
        "He is not making one more translation. He restores — and he leaves standing what does not translate.",
        "No hace una traducción más. Restituye — y deja en pie lo que no se traduce.",
        "Er macht keine weitere Übersetzung. Er gibt wieder — und lässt stehen, was sich nicht übersetzen lässt.",
        "הוא אינו עושה עוד תרגום. הוא משחזר – ומשאיר עומד את מה שאינו מתורגם.",
        "彼はもう一つの翻訳をつくっているのではありません。復元しているのです — そして訳せないものを、そのまま立たせておきます。",
        "他不是在多做一个译本。他在复原——并让不可译的就那样立着。",
    ]),
    // site
    ("Indiquez le **renvoi** — « Be-reʾshit 3:7 » — et ce qui vous arrête. Une coquille, un mot qui sonne faux, une glose qui dit autre chose que le verset : tout se prend.", [
        "Give the **reference** — “Be-reʾshit 3:7” — and what stops you. A typo, a word that sounds wrong, a gloss that says something other than the verse: everything is welcome.",
        "Indique la **referencia** — «Be-reʾshit 3:7» — y lo que le detiene. Una errata, una palabra que suena falsa, una glosa que dice otra cosa que el versículo: todo se acepta.",
        "Nennen Sie die **Stellenangabe** — „Be-reʾshit 3:7“ — und was Sie stutzen lässt. Ein Tippfehler, ein Wort, das falsch klingt, eine Glosse, die etwas anderes sagt als der Vers: Alles wird angenommen.",
        "ציינו את **מראה המקום** — \"Be-reʾshit 3:7\" — ואת מה שעוצר אתכם. שגיאת דפוס, מילה שנשמעת לא נכון, ביאור שאומר משהו אחר מן הפסוק: הכול מתקבל.",
        "**参照箇所**（「Be-reʾshit 3:7」など）と、どこで引っかかったかを書いてください。誤字、しっくりこない語、節と違うことを言っている注解。何でも受け付けます。",
        "请注明**经文出处**——“Be-reʾshit 3:7”——以及让您卡住的地方。错字、听起来不对的词、与该节经文说法不一的注解：都欢迎指出。",
    ]),
    // app
    ("Interligne", [
        "Line spacing",
        "Interlineado",
        "Zeilenabstand",
        "ריווח שורות",
        "行間",
        "行距",
    ]),
    // site
    ("Intraduisible", [
        "Untranslatable",
        "Intraducible",
        "Unübersetzbar",
        "בלתי־מתורגם",
        "翻訳不能語",
        "不可译词",
    ]),
    // app
    ("Intraduisibles", [
        "Untranslatables",
        "Intraducibles",
        "Unübersetzbares",
        "בלתי־מתורגמים",
        "翻訳不能語",
        "不可译词",
    ]),
    // app
    ("Introduction", [
        "Introduction",
        "Introducción",
        "Einleitung",
        "מבוא",
        "序文",
        "导言",
    ]),
    // site
    ("Introuvable", [
        "Not found",
        "No encontrada",
        "Nicht gefunden",
        "לא נמצא",
        "見つかりません",
        "未找到",
    ]),
    // site
    ("Iᵉʳ siècle", [
        "1st century",
        "siglo I",
        "1. Jh.",
        "המאה ה־1",
        "1世紀",
        "公元1世纪",
    ]),
    // site
    ("Iᵉʳ–IIᵉ siècle", [
        "1st–2nd century",
        "siglos I–II",
        "1.–2. Jh.",
        "המאות ה־1–2",
        "1–2世紀",
        "公元1–2世纪",
    ]),
    // site
    ("Jusqu'aux lettres, qui ne sont pas de purs signes de son. Chacune porte un nom qui est un mot, et une forme qui vient du dessin de la chose : *aleph* le bœuf, *beth* la maison, *yod* la main, *ayin* l'œil. Une langue dont les éléments les plus petits portent déjà du sens ne peut pas fonctionner comme une langue dont les lettres n'en portent aucun.", [
        "Down to the letters, which are not mere signs of sound. Each bears a name that is a word, and a shape that comes from the drawing of the thing: *aleph* the ox, *beth* the house, *yod* the hand, *ayin* the eye. A language whose smallest elements already carry meaning cannot work like a language whose letters carry none.",
        "Hasta las letras, que no son meros signos de sonido. Cada una lleva un nombre que es una palabra, y una forma que viene del dibujo de la cosa: *aleph* el buey, *beth* la casa, *yod* la mano, *ayin* el ojo. Una lengua cuyos elementos más pequeños ya llevan sentido no puede funcionar como una lengua cuyas letras no llevan ninguno.",
        "Bis hin zu den Buchstaben, die keine bloßen Lautzeichen sind. Jeder trägt einen Namen, der ein Wort ist, und eine Form, die aus der Zeichnung der Sache kommt: *aleph* der Ochse, *beth* das Haus, *yod* die Hand, *ayin* das Auge. Eine Sprache, deren kleinste Elemente schon Bedeutung tragen, kann nicht funktionieren wie eine Sprache, deren Buchstaben keine tragen.",
        "וכך עד האותיות, שאינן סימני צליל בלבד. לכל אחת שם שהוא מילה, וצורה שבאה מציור הדבר: *אָלֶף* השור, *בֵּית* הבית, *יוֹד* היד, *עַיִן* העין. שפה שיסודותיה הקטנים ביותר כבר נושאים משמעות אינה יכולה לפעול כמו שפה שאותיותיה אינן נושאות שום משמעות.",
        "文字に至るまで、ただの音の記号ではありません。どの文字も、一つの語である名を持ち、ものの絵から来た形を持っています。*aleph*は牛、*beth*は家、*yod*は手、*ayin*は目。最も小さな要素がすでに意味を担っている言語は、文字が何の意味も担わない言語と同じようには働けません。",
        "甚至字母也不只是表音的符号。每个字母都有一个名字，那名字本身是一个词；还有一个形状，来自那件东西的图画：*aleph* 是牛，*beth* 是房子，*yod* 是手，*ayin* 是眼睛。一种最小单位已经带着意义的语言，不可能像一种字母毫无意义的语言那样运作。",
    ]),
    // site
    ("Jérôme traduit l'Ancien Testament depuis l'hébreu — c'est son mérite, et il faut le dire. Mais il écrit dans un latin d'église dont le lexique est déjà formé sur le grec : *anima*, *peccatum*, *justitia*, *aeternitas*, *infernus*, *sacerdos*. La Vulgate fixe pour mille ans. Au même moment, le canon se ferme — une opération tardive, que les auteurs des textes n'ont jamais connue.", [
        "Jerome translates the Old Testament from the Hebrew — that is his merit, and it must be said. But he writes in a church Latin whose lexicon is already formed on Greek: *anima*, *peccatum*, *justitia*, *aeternitas*, *infernus*, *sacerdos*. The Vulgate fixes things for a thousand years. At the same moment, the canon closes — a late operation that the authors of the texts never knew.",
        "Jerónimo traduce el Antiguo Testamento desde el hebreo — es su mérito, y hay que decirlo. Pero escribe en un latín de iglesia cuyo léxico ya está formado sobre el griego: *anima*, *peccatum*, *justitia*, *aeternitas*, *infernus*, *sacerdos*. La Vulgata fija por mil años. Al mismo tiempo, el canon se cierra — una operación tardía, que los autores de los textos nunca conocieron.",
        "Hieronymus übersetzt das Alte Testament aus dem Hebräischen — das ist sein Verdienst, und man muss es sagen. Aber er schreibt in einem Kirchenlatein, dessen Wortschatz schon nach dem Griechischen geformt ist: *anima*, *peccatum*, *justitia*, *aeternitas*, *infernus*, *sacerdos*. Die Vulgata legt für tausend Jahre fest. Im selben Augenblick schließt sich der Kanon — ein später Vorgang, den die Autoren der Texte nie gekannt haben.",
        "הירונימוס מתרגם את המקרא מן העברית – וזו זכותו, וצריך לומר זאת. אבל הוא כותב בלטינית כנסייתית שאוצר המילים שלה כבר עוצב על פי היוונית: *anima*, *peccatum*, *justitia*, *aeternitas*, *infernus*, *sacerdos*. הוולגטה מקבעת לאלף שנה. באותו זמן נסגר הקאנון – פעולה מאוחרת, שמחברי הכתובים לא הכירו מעולם.",
        "ヒエロニムスは旧約聖書をヘブライ語から訳します — それは彼の功績であり、そう言わなければなりません。けれども彼は、語彙がすでにギリシア語の上に形づくられた教会ラテン語で書きます：*anima*、*peccatum*、*justitia*、*aeternitas*、*infernus*、*sacerdos*。ウルガタは千年にわたってそれを固定します。同じころ、正典が閉じられます — 本文の書き手たちが一度も知らなかった、後代の操作です。",
        "哲罗姆从希伯来文翻译旧约——这是他的功劳，必须说出来。但他用的是一种教会拉丁语，它的词汇早已按希腊语塑造好：*anima*、*peccatum*、*justitia*、*aeternitas*、*infernus*、*sacerdos*。武加大译本把它固定了一千年。与此同时，正典封闭了——这是一个很晚的操作，文本的作者们从来不知道。",
    ]),
    // site
    ("L'ONT affirme, il ne polémique pas. Ce qu'elle refuse tient en cinq lignes.", [
        "The ONT affirms, it does not argue. What it refuses fits in five lines.",
        "La ONT afirma, no polemiza. Lo que rechaza cabe en cinco líneas.",
        "Die ONT behauptet, sie polemisiert nicht. Was sie ablehnt, passt in fünf Zeilen.",
        "ה־ONT מצהיר, הוא אינו מתפלמס. מה שהוא דוחה נכנס בחמש שורות.",
        "ONTは断言し、論争はしません。退けるものは五行に収まります。",
        "ONT 只陈述，不论战。它所拒绝的，五行就说完了。",
    ]),
    // site
    ("L'ONT est une restitution de ce que le texte hébreu disait à ses lecteurs originaux — en rendant visible pour le lecteur français ce qui était invisible parce qu'implicite.", [
        "The ONT is a restoration of what the Hebrew text said to its original readers — making visible, for the reader of French, what was invisible because it was implicit.",
        "La ONT es una restitución de lo que el texto hebreo decía a sus lectores originales — haciendo visible, para el lector en francés, lo que era invisible por ser implícito.",
        "Die ONT ist eine Wiederherstellung dessen, was der hebräische Text seinen ursprünglichen Lesern sagte — sie macht für den, der auf Französisch liest, sichtbar, was unsichtbar war, weil es mitgemeint war.",
        "ONT הוא שחזור של מה שהטקסט העברי אמר לקוראיו הראשונים — והוא מגלה לקורא בצרפתית את מה שהיה סמוי משום שהיה משתמע.",
        "ONTは、ヘブライ語の本文が最初の読者に語っていたことの復元である。暗黙のうちにあったために見えなかったものを、フランス語の読者に見えるようにする。",
        "ONT是对希伯来文本向其最初读者所言之内容的复原——让隐含而不可见的，向法语读者显明。",
    ]),
    // site
    ("L'ONT fait le second choix, et elle tient l'engagement qui va avec : chaque intraduisible est en or dans le texte, et chaque mot d'or mène à sa fiche. L'or promet une explication, et il la tient. C'est la différence entre laisser un mot en hébreu et abandonner le lecteur devant.", [
        "The ONT makes the second choice, and it keeps the commitment that comes with it: every untranslatable is in gold in the text, and every gold word leads to its entry. The gold promises an explanation, and it delivers. That is the difference between leaving a word in Hebrew and abandoning the reader in front of it.",
        "La ONT hace la segunda elección, y mantiene el compromiso que la acompaña: cada intraducible está en oro en el texto, y cada palabra de oro lleva a su ficha. El oro promete una explicación, y la cumple. Es la diferencia entre dejar una palabra en hebreo y abandonar al lector delante de ella.",
        "Die ONT trifft die zweite Wahl, und sie hält die Verpflichtung, die damit einhergeht: Jedes unübersetzbare Wort steht im Text in Gold, und jedes goldene Wort führt zu seinem Eintrag. Das Gold verspricht eine Erklärung, und es hält sein Versprechen. Das ist der Unterschied zwischen einem Wort, das man auf Hebräisch stehen lässt, und einem Leser, den man davor im Stich lässt.",
        "ה־ONT עושה את הבחירה השנייה, ועומד בהתחייבות שבאה איתה: כל מילה בלתי־מתורגמת מופיעה בזהב בכתוב, וכל מילת זהב מובילה לערך שלה. הזהב מבטיח הסבר, ומקיים. זה ההבדל בין להשאיר מילה בעברית לבין לנטוש את הקורא מולה.",
        "ONTは後者を選び、それに伴う約束を守ります。翻訳不能語はどれも本文の中で金色になっていて、金色の語はどれもその項目へ通じています。金色は説明を約束し、その約束を果たします。それが、語をヘブライ語のまま残すことと、読み手をその前に置き去りにすることの違いです。",
        "ONT 选了后者，并守住随之而来的承诺：每个不可译词在文本里都是金色的，每个金色的词都通向它的词条。金色许诺一个解释，并兑现它。这就是把一个词留在希伯来语里，和把读者丢在它面前之间的差别。",
    ]),
    // site
    ("L'ONT n'est pas achevée. Une **unité verrouillée** a été relue et validée par son auteur : elle fait référence. Une unité qui ne l'est pas est un brouillon, et l'app le signale.", [
        "The ONT is not finished. A **locked unit** has been reviewed and validated by its author: it is authoritative. A unit that is not locked is a draft, and the app says so.",
        "La ONT no está terminada. Una **unidad bloqueada** ha sido revisada y validada por su autor: es la referencia. Una unidad que no lo está es un borrador, y la aplicación lo indica.",
        "Die ONT ist nicht abgeschlossen. Eine **gesperrte Einheit** wurde von ihrem Autor geprüft und freigegeben: Sie ist maßgeblich. Eine Einheit, die es nicht ist, ist ein Entwurf, und die App zeigt das an.",
        "ONT עדיין אינו שלם. **יחידה נעולה** עברה הגהה ואושרה על ידי המחבר: היא הנוסח המוסמך. יחידה שאינה נעולה היא טיוטה, והאפליקציה מציינת זאת.",
        "ONTは完成していません。**確定済みの単位**は、著者が校閲し承認したもので、基準となる本文です。確定済みでない単位は草稿であり、アプリにもそう表示されます。",
        "ONT 尚未完成。**已锁定的单元**已经作者校阅并确认：它是可依据的定本。未锁定的单元是草稿，应用会注明这一点。",
    ]),
    // site
    ("L'Orient passe sous administration grecque. Le grec de la *koinè* devient la langue des affaires, du droit et de l'école, du Nil à l'Indus. Ce n'est pas une langue de plus : c'est une langue qui arrive avec une école, une physique et une métaphysique déjà faites.", [
        "The East passes under Greek administration. The Greek of the *koine* becomes the language of business, law and school, from the Nile to the Indus. It is not one more language: it is a language that arrives with a school, a physics and a metaphysics already made.",
        "Oriente pasa bajo administración griega. El griego de la *koiné* se convierte en la lengua de los negocios, del derecho y de la escuela, del Nilo al Indo. No es una lengua más: es una lengua que llega con una escuela, una física y una metafísica ya hechas.",
        "Der Orient gerät unter griechische Verwaltung. Das Griechisch der *Koine* wird zur Sprache der Geschäfte, des Rechts und der Schule, vom Nil bis zum Indus. Es ist nicht eine Sprache mehr: Es ist eine Sprache, die mit einer Schule, einer Physik und einer Metaphysik ankommt, die schon fertig sind.",
        "המזרח עובר לשלטון יווני. היוונית של ה־*koinè* נעשית שפת המסחר, המשפט ובית הספר, מן הנילוס ועד האינדוס. אין זו עוד שפה אחת: זו שפה שמגיעה עם בית ספר, פיזיקה ומטפיזיקה מוכנים.",
        "東方はギリシアの統治下に入ります。*コイネー*のギリシア語が、ナイルからインダスまで、商売と法と学校の言語になります。それは言語が一つ増えたということではありません。学校と自然学と形而上学を出来上がった形で携えてやって来る言語です。",
        "东方落入希腊人的治理之下。*通用希腊语*成为从尼罗河到印度河的商业、法律和学校的语言。这不是多了一种语言：这是一种带着现成的教育、物理学和形而上学一起来的语言。",
    ]),
    // site
    ("L'accentuation", [
        "The emphasis",
        "El énfasis",
        "Die Hervorhebung",
        "ההדגשה",
        "強調",
        "强调",
    ]),
    // site
    ("L'amplitude réelle est un **facteur 9,6** : le curseur de l'application va de 11 à 28 points, et le réglage du système le multiplie encore. Au maximum, un verset s'affiche à 87 points.", [
        "The real range is a **factor of 9.6**: the app's slider goes from 11 to 28 points, and the system setting multiplies it further. At the maximum, a verse displays at 87 points.",
        "La amplitud real es un **factor de 9,6**: el control deslizante de la aplicación va de 11 a 28 puntos, y el ajuste del sistema lo multiplica aún más. Al máximo, un versículo se muestra a 87 puntos.",
        "Die tatsächliche Spanne ist ein **Faktor 9,6**: Der Schieberegler der App reicht von 11 bis 28 Punkt, und die Systemeinstellung multipliziert ihn noch. Im Maximum erscheint ein Vers in 87 Punkt.",
        "הטווח האמיתי הוא **פי 9.6**: המחוון של האפליקציה נע בין 11 ל־28 נקודות, והגדרת המערכת מכפילה אותו עוד יותר. במקסימום, פסוק מוצג ב־87 נקודות.",
        "実際の拡大幅は**9.6倍**です。アプリのスライダーは11〜28ポイントで、システムの設定がさらに倍率をかけます。最大では、聖句が87ポイントで表示されます。",
        "实际的放大幅度是 **9.6 倍**：应用的滑块范围为 11 到 28 磅，系统设置还会在此基础上再放大。最大时，一节语料以 87 磅显示。",
    ]),
    // site
    ("L'app", [
        "The app",
        "La app",
        "Die App",
        "האפליקציה",
        "アプリ",
        "应用",
    ]),
    // site
    ("L'app sur l'iPhone, l'iPad et le Mac. La webapp dans n'importe quel navigateur. Le même texte, les mêmes marques, la même place.", [
        "The app on iPhone, iPad and Mac. The webapp in any browser. The same text, the same marks, the same place.",
        "La app en iPhone, iPad y Mac. La webapp en cualquier navegador. El mismo texto, las mismas marcas, el mismo lugar.",
        "Die App auf iPhone, iPad und Mac. Die Web-App in jedem Browser. Derselbe Text, dieselben Markierungen, dieselbe Stelle.",
        "האפליקציה באייפון, באייפד ובמק. אפליקציית הרשת בכל דפדפן. אותו טקסט, אותם סימונים, אותו מקום.",
        "iPhone、iPad、Macにはアプリ。どのブラウザでもウェブアプリ。同じ本文、同じしるし、同じ場所。",
        "iPhone、iPad 和 Mac 上用应用。任何浏览器里用网页应用。同样的文本，同样的标记，同样的位置。",
    ]),
    // site
    ("L'application", [
        "The app",
        "La aplicación",
        "Die App",
        "האפליקציה",
        "アプリ",
        "应用",
    ]),
    // site
    ("L'application La Bible ONT sur un MacBook, ouverte sur Genèse 3.", [
        "The ONT Bible app on a MacBook, open at Genesis 3.",
        "La aplicación La Biblia ONT en un MacBook, abierta en Génesis 3.",
        "Die App ONT-Bibel auf einem MacBook, geöffnet bei Genesis 3.",
        "אפליקציית התנ״ך ONT במקבוק, פתוחה בבראשית ג׳.",
        "MacBookで創世記3章を開いているONT聖書アプリ。",
        "MacBook 上的 ONT圣经应用，打开在创世记第3章。",
    ]),
    // site
    ("L'application La Bible ONT sur un iPad, ouverte sur Genèse 3.", [
        "The ONT Bible app on an iPad, open at Genesis 3.",
        "La aplicación La Biblia ONT en un iPad, abierta en Génesis 3.",
        "Die App ONT-Bibel auf einem iPad, geöffnet bei Genesis 3.",
        "אפליקציית התנ״ך ONT באייפד, פתוחה בבראשית ג׳.",
        "iPadで創世記3章を開いているONT聖書アプリ。",
        "iPad 上的 ONT圣经应用，打开在创世记第3章。",
    ]),
    // site
    ("L'application La Bible ONT sur un iPhone, ouverte sur Genèse 3.", [
        "The ONT Bible app on an iPhone, open at Genesis 3.",
        "La aplicación La Biblia ONT en un iPhone, abierta en Génesis 3.",
        "Die App ONT-Bibel auf einem iPhone, geöffnet bei Genesis 3.",
        "אפליקציית התנ״ך ONT באייפון, פתוחה בבראשית ג׳.",
        "iPhoneで創世記3章を開いているONT聖書アプリ。",
        "iPhone 上的 ONT圣经应用，打开在创世记第3章。",
    ]),
    // site
    ("L'application La Bible ONT sur un téléphone Android, ouverte sur Genèse 1.", [
        "The ONT Bible app on an Android phone, open at Genesis 1.",
        "La aplicación La Biblia ONT en un teléfono Android, abierta en Génesis 1.",
        "Die App ONT-Bibel auf einem Android-Telefon, geöffnet bei Genesis 1.",
        "אפליקציית התנ״ך ONT בטלפון אנדרואיד, פתוחה בבראשית א׳.",
        "Androidスマートフォンで創世記1章を開いているONT聖書アプリ。",
        "安卓手机上的 ONT圣经应用，打开在创世记第1章。",
    ]),
    // site
    ("L'application signale ses pannes toute seule, sans rien envoyer de ce que vous lisez ni de ce que vous notez — voir la [politique de confidentialité](/fr/privacy).", [
        "The app reports its crashes on its own, without sending anything you read or anything you note — see the [privacy policy](/fr/privacy).",
        "La aplicación informa de sus fallos por sí sola, sin enviar nada de lo que usted lee ni de lo que anota — vea la [política de privacidad](/fr/privacy).",
        "Die App meldet ihre Abstürze selbstständig, ohne etwas von dem zu senden, was Sie lesen oder notieren — siehe die [Datenschutzerklärung](/fr/privacy).",
        "האפליקציה מדווחת על תקלות בעצמה, בלי לשלוח דבר ממה שאתם קוראים או רושמים — ראו את [מדיניות הפרטיות](/fr/privacy).",
        "アプリは不具合を自動で報告します。読んでいる内容やメモの内容は一切送りません。詳しくは[プライバシーポリシー](/fr/privacy)をご覧ください。",
        "应用会自动报告故障，不会发送您阅读或记录的任何内容——参见[隐私政策](/fr/privacy)。",
    ]),
    // site
    ("L'application — ce qui est déclaré", [
        "The app — what is declared",
        "La aplicación — lo que está declarado",
        "Die App — was deklariert ist",
        "האפליקציה — מה שמוצהר",
        "アプリ——申告済みの項目",
        "应用——已申报的项目",
    ]),
    // site
    ("L'application — ce qui est en cours", [
        "The app — what is in progress",
        "La aplicación — lo que está en curso",
        "Die App — was in Arbeit ist",
        "האפליקציה — מה שבעבודה",
        "アプリ——対応中の項目",
        "应用——正在进行的项目",
    ]),
    // site
    ("L'application — sans objet", [
        "The app — not applicable",
        "La aplicación — no aplica",
        "Die App — nicht zutreffend",
        "האפליקציה — לא רלוונטי",
        "アプリ——該当しない項目",
        "应用——不适用的项目",
    ]),
    // site
    ("L'application, avec un compte", [
        "The app, with an account",
        "La aplicación, con cuenta",
        "Die App, mit Konto",
        "האפליקציה, עם חשבון",
        "アプリ（アカウントあり）",
        "应用：有账户时",
    ]),
    // site
    ("L'application, sans compte", [
        "The app, without an account",
        "La aplicación, sin cuenta",
        "Die App, ohne Konto",
        "האפליקציה, בלי חשבון",
        "アプリ（アカウントなし）",
        "应用：无账户时",
    ]),
    // site
    ("L'auteur a un **kératocône bilatéral sévère** : il voit à moins d'un dixième d'une vue normale, *avec* ses lunettes. Le mode sombre, le corps du texte à 21 px, le plancher de contraste à 6,4:1 — là où la norme WCAG demande 4,5 — ne sont pas des égards. Ce sont les conditions pour qu'il lise sa propre traduction.", [
        "The author has **severe bilateral keratoconus**: he sees less than a tenth of normal vision, *with* his glasses. Dark mode, body text at 21 px, the contrast floor of 6.4:1 — where the WCAG standard asks for 4.5 — are not courtesies. They are the conditions for him to read his own translation.",
        "El autor tiene un **queratocono bilateral severo**: ve menos de una décima parte de una vista normal, *con* sus gafas. El modo oscuro, el cuerpo del texto a 21 px, el umbral de contraste de 6,4:1 — donde la norma WCAG pide 4,5 — no son deferencias. Son las condiciones para que lea su propia traducción.",
        "Der Autor hat einen **schweren beidseitigen Keratokonus**: Er sieht weniger als ein Zehntel eines normalen Sehvermögens, *mit* seiner Brille. Der Dunkelmodus, der Fließtext in 21 px, die Kontrastuntergrenze von 6,4:1 — wo die WCAG-Norm 4,5 verlangt — sind keine Gefälligkeiten. Sie sind die Bedingung dafür, dass er seine eigene Übersetzung lesen kann.",
        "למחבר יש **קרטוקונוס דו־צדדי חמור**: הוא רואה פחות מעשירית מראייה תקינה, *עם* המשקפיים שלו. המצב הכהה, גוף הטקסט ב־21 px, רף הניגודיות של 6.4:1 — כשתקן WCAG דורש 4.5 — אינם מחוות של נימוס. אלה התנאים שבזכותם הוא יכול לקרוא את התרגום שלו עצמו.",
        "作者は**重度の両眼性円錐角膜**です。眼鏡を*かけても*、正常な視力の10分の1にも届きません。ダークモード、21 pxの本文、6.4:1のコントラスト下限（WCAGが求めるのは4.5）は、配慮ではありません。作者が自分の翻訳を読むための条件です。",
        "作者患有**严重的双眼圆锥角膜**：即使*戴着*眼镜，他的视力也不到正常视力的十分之一。深色模式、21 px 的正文、6.4:1 的对比度下限——而 WCAG 只要求 4.5——都不是照顾。它们是他能读自己译本的前提。",
    ]),
    // site
    ("L'hellénisation n'apporte pas seulement une langue. Elle apporte un système complet, et il se tient : une école — la ~paideia~ —, un idéal du corps, une cité qui se gouverne, une physique, une métaphysique. Prendre la langue, c'est prendre le reste, parce que les mots de cette langue sont les mots de cette pensée. On ne peut pas dire ~psukhē~ sans dire un peu Platon.", [
        "Hellenization does not bring only a language. It brings a complete system, and it holds together: a school — the ~paideia~ —, an ideal of the body, a self-governing city, a physics, a metaphysics. Taking the language means taking the rest, because the words of that language are the words of that thought. One cannot say ~psukhē~ without saying a little Plato.",
        "La helenización no aporta solo una lengua. Aporta un sistema completo, y coherente: una escuela — la ~paideia~ —, un ideal del cuerpo, una ciudad que se gobierna a sí misma, una física, una metafísica. Tomar la lengua es tomar el resto, porque las palabras de esa lengua son las palabras de ese pensamiento. No se puede decir ~psukhē~ sin decir un poco de Platón.",
        "Die Hellenisierung bringt nicht nur eine Sprache. Sie bringt ein vollständiges System, und es hält zusammen: eine Schule — die ~paideia~ —, ein Ideal des Körpers, eine Stadt, die sich selbst regiert, eine Physik, eine Metaphysik. Die Sprache zu nehmen heißt, den Rest zu nehmen, denn die Wörter dieser Sprache sind die Wörter dieses Denkens. Man kann nicht ~psukhē~ sagen, ohne ein wenig Platon zu sagen.",
        "ההתייוונות אינה מביאה רק שפה. היא מביאה מערכת שלמה, והיא עקבית: בית ספר – ה־~paideia~ –, אידיאל של גוף, עיר שמנהלת את עצמה, פיזיקה, מטפיזיקה. לקחת את השפה פירושו לקחת את השאר, כי המילים של השפה הזאת הן המילים של המחשבה הזאת. אי אפשר לומר ~psukhē~ בלי לומר קצת אפלטון.",
        "ヘレニズム化がもたらすのは言語だけではありません。完結した一つの体系をもたらし、それはそれで筋が通っています。学校 — ~paideia~ —、身体の理想、自らを治める都市、自然学、形而上学。言語を取ることは残りを取ることです。その言語の語は、その思想の語だからです。~psukhē~と言えば、少しはプラトンを語ることになります。",
        "希腊化带来的不只是一种语言。它带来一整套体系，而且自成一体：一种教育——~paideia~——，一种身体的理想，一个自治的城邦，一套物理学，一套形而上学。拿了语言，就拿了其余的，因为这种语言的词就是这种思想的词。说 ~psukhē~，就不能不说一点柏拉图。",
    ]),
    // site
    ("L'hellénisation, ou comment le grec est entré", [
        "Hellenization, or how Greek came in",
        "La helenización, o cómo entró el griego",
        "Die Hellenisierung, oder wie das Griechische hereinkam",
        "ההתייוונות, או איך היוונית נכנסה",
        "ヘレニズム化、あるいはギリシア語はどう入ってきたか",
        "希腊化，或希腊语是怎样进来的",
    ]),
    // site
    ("L'historique des mises à jour arrive bientôt.", [
        "The update history is coming soon.",
        "El historial de actualizaciones llegará pronto.",
        "Der Versionsverlauf folgt in Kürze.",
        "היסטוריית העדכונים תגיע בקרוב.",
        "アップデート履歴は近日公開します。",
        "更新记录即将上线。",
    ]),
    // site
    ("L'hébreu distingue trois verbes là où le français n'en a qu'un, et la distinction est ontologique, pas stylistique.", [
        "Hebrew distinguishes three verbs where English has only one, and the distinction is ontological, not stylistic.",
        "El hebreo distingue tres verbos donde el francés solo tiene uno, y la distinción es ontológica, no estilística.",
        "Das Hebräische unterscheidet drei Verben, wo das Französische nur eines hat, und die Unterscheidung ist ontologisch, nicht stilistisch.",
        "המקרא מבחין בין שלושה פעלים במקום שבו לצרפתית יש פועל אחד, וההבחנה היא אונטולוגית, לא סגנונית.",
        "ヘブライ語は、日本語なら一語「つくる」で済ませるところに三つの動詞を区別します。そしてその区別は文体の問題ではなく、存在論の問題です。",
        "中文只用一个“造”字的地方，希伯来语区分三个动词，而这种区分是本体论上的，不是文体上的。",
    ]),
    // site
    ("L'hébreu du corpus ne fait pas cela. Sa parole n'est pas descriptive, elle est *performative* : elle accomplit ce qu'elle énonce. {{ʾĔlohīm|ʾelohim}} ne dit pas que la Lumière est — il la formule, et elle advient. Nommer n'étiquette pas ce qui se trouvait déjà là : {{qāřāʾ|qaraʾ}} fait entrer dans l'existence. La parole ne vient pas après le réel pour en rendre compte. Elle est le mouvement par lequel il tient.", [
        "The Hebrew of the corpus does not do that. Its speech is not descriptive, it is *performative*: it accomplishes what it states. {{ʾĔlohīm|ʾelohim}} does not say that the Light is — he formulates it, and it comes to be. Naming does not label what was already there: {{qāřāʾ|qaraʾ}} brings into existence. Speech does not come after reality to give an account of it. It is the movement by which reality holds.",
        "El hebreo del corpus no hace eso. Su palabra no es descriptiva, es *performativa*: cumple lo que enuncia. {{ʾĔlohīm|ʾelohim}} no dice que la Luz es — la formula, y ella acontece. Nombrar no etiqueta lo que ya se encontraba ahí: {{qāřāʾ|qaraʾ}} hace entrar en la existencia. La palabra no viene después de lo real para dar cuenta de ello. Es el movimiento por el que lo real se sostiene.",
        "Das Hebräische des Korpus tut das nicht. Sein Wort ist nicht beschreibend, es ist *performativ*: Es vollbringt, was es ausspricht. {{ʾĔlohīm|ʾelohim}} sagt nicht, dass das Licht ist — er formuliert es, und es geschieht. Benennen etikettiert nicht, was schon da war: {{qāřāʾ|qaraʾ}} bringt in die Existenz. Das Wort kommt nicht nach dem Wirklichen, um darüber Rechenschaft abzulegen. Es ist die Bewegung, durch die das Wirkliche Bestand hat.",
        "העברית של הכתבים אינה עושה זאת. הדיבור שלה אינו מתאר, הוא *פרפורמטיבי*: הוא עושה את מה שהוא אומר. {{ʾĔlohīm|ʾelohim}} (<<אֱלֹהִים>>) אינו אומר שהאור קיים – הוא אומר, והאור נהיה. לקרוא בשם אינו להדביק תווית על מה שכבר היה שם: {{qāřāʾ|qaraʾ}} (<<קָרָא>>) מכניס אל הקיום. הדיבור אינו בא אחרי המציאות כדי לדווח עליה. הוא התנועה שבזכותה היא מתקיימת.",
        "書物のヘブライ語はそうしません。その言葉は記述的ではなく、*遂行的*です。言うことを成し遂げるのです。{{ʾĔlohīm|ʾelohim}}（エ˘ロ゚ヒーㇺ）は光があると言うのではありません — 光を言葉で定め、光は生じます。名づけることは、そこにあったものにラベルを貼ることではありません。{{qāřāʾ|qaraʾ}}（ʿカーラーʾ）は存在へと入らせます。言葉は現実の後から来て、それを報告するのではありません。言葉は、現実がそれによって立っている動きなのです。",
        "经书里的希伯来语不是这样。它的话语不是描述性的，而是*施行性*的：它说出什么，就成就什么。{{ʾĔlohīm|ʾelohim}}（艾˘罗熙¯姆） 不是说光存在——他用话语定立光，光就来到。命名不是给已经在那里的东西贴标签：{{qāřāʾ|qaraʾ}}（喀¯喇¯′） 使之进入存在。话语不是跟在实在后面去报告它。它就是实在借以立住的那个运动。",
    ]),
    // site
    ("L'hébreu décrit une trajectoire qui manque sa marque. Le français hérité décrit une faute morale, une souillure, une dette. On passe d'un écart fonctionnel à une culpabilité subjective — catégorie que le monde hébreu antique n'a pas.", [
        "Hebrew describes a trajectory that misses its mark. Inherited English describes a moral fault, a stain, a debt. One moves from a functional deviation to a subjective guilt — a category the ancient Hebrew world does not have.",
        "El hebreo describe una trayectoria que falla su marca. El español heredado describe una falta moral, una mancha, una deuda. Se pasa de una desviación funcional a una culpabilidad subjetiva — categoría que el mundo hebreo antiguo no tiene.",
        "Das Hebräische beschreibt eine Flugbahn, die ihr Ziel verfehlt. Das ererbte Deutsch beschreibt eine moralische Verfehlung, einen Makel, eine Schuld. Man geht von einer funktionalen Abweichung zu einer subjektiven Schuld über — eine Kategorie, die die althebräische Welt nicht kennt.",
        "בעברית של המקרא מתואר מסלול שמחטיא את סימנו. הצרפתית שירשה מתארת עבירה מוסרית, טומאה, חוב. עוברים מסטייה מן התפקיד לאשמה סובייקטיבית – קטגוריה שאין לעולם העברי הקדום.",
        "ヘブライ語は、的を外す軌道を描いています。受け継がれた訳語は、道徳的な過ち、汚れ、負債を描きます。機能的なずれから主観的な罪責へと移ったのです — 古代ヘブライの世界が持たない範疇です。",
        "希伯来语描述的是一条没射中靶子的轨迹。承袭下来的译词描述的是道德过失、污秽、债。从一种功能上的偏差，变成了主观的罪疚——这是古代希伯来世界没有的范畴。",
    ]),
    // site
    ("L'hébreu ne découpe pas. Il est *holistique* — d'~holos~, le tout, et l'ironie du mot grec est la même que pour « ontologie ». Un mot hébreu n'est pas une case, c'est un **champ**. Il ne porte pas un sens que le contexte préciserait : il porte un domaine entier, dont le contexte éclaire une région *sans jamais éteindre les autres*.", [
        "Hebrew does not cut up. It is *holistic* — from ~holos~, the whole, and the irony of the Greek word is the same as for “ontology.” A Hebrew word is not a box, it is a **field**. It does not carry one meaning that context would narrow down: it carries an entire domain, of which context lights up one region *without ever switching off the others*.",
        "El hebreo no recorta. Es *holístico* — de ~holos~, el todo, y la ironía de la palabra griega es la misma que con «ontología». Una palabra hebrea no es una casilla, es un **campo**. No lleva un sentido que el contexto precisaría: lleva un dominio entero, del que el contexto ilumina una región *sin apagar nunca las demás*.",
        "Das Hebräische zerschneidet nicht. Es ist *holistisch* — von ~holos~, das Ganze, und die Ironie des griechischen Wortes ist dieselbe wie bei „Ontologie“. Ein hebräisches Wort ist kein Fach, es ist ein **Feld**. Es trägt nicht eine Bedeutung, die der Kontext präzisieren würde: Es trägt ein ganzes Gebiet, von dem der Kontext eine Region beleuchtet, *ohne je die anderen zu löschen*.",
        "העברית אינה חותכת. היא *הוליסטית* – מן ~holos~, השלם, והאירוניה של המילה היוונית זהה לזו של \"אונטולוגיה\". מילה עברית אינה תא, היא **שדה**. היא אינה נושאת משמעות שההקשר ידייק: היא נושאת תחום שלם, שההקשר מאיר בו אזור אחד *בלי לכבות אף פעם את האחרים*.",
        "ヘブライ語は切り分けません。*ホリスティック*です — ~holos~、「全体」から来た語で、ギリシア語の皮肉は「存在論」のときと同じです。ヘブライ語の一語は枠ではなく、**場**です。文脈が絞り込むような一つの意味を担っているのではありません。一つの領域全体を担っていて、文脈はその一部を照らします。*ほかの部分を決して消すことなく*。",
        "希伯来语不切分。它是*整体性*的——来自 ~holos~，全体；这个希腊词的讽刺和“本体论”一样。一个希伯来词不是一个格子，而是一个**场**。它承载的不是一个等语境来确定的意义：它承载一整个领域，语境照亮其中一块，*却从不熄灭其余的部分*。",
    ]),
    // site
    ("L'intraduisible", [
        "The untranslatable",
        "El intraducible",
        "Das Unübersetzbare",
        "הבלתי־מתורגם",
        "翻訳不能語",
        "不可译词",
    ]),
    // site
    ("L'ontologie hébraïque antique", [
        "Ancient Hebrew ontology",
        "La ontología hebrea antigua",
        "Die althebräische Ontologie",
        "האונטולוגיה העברית הקדומה",
        "古代ヘブライの存在論",
        "古代希伯来本体论",
    ]),
    // site
    ("L'or sur les peaux claires — 3,12:1", [
        "Gold on the light themes — 3.12:1",
        "El oro sobre los temas claros — 3,12:1",
        "Gold auf den hellen Designs — 3,12:1",
        "הזהב על ערכות המראה הבהירות — 3.12:1",
        "明るいスキン上の金色——3.12:1",
        "浅色外观上的金色——3.12:1",
    ]),
    // site
    ("La ==Bəřīth Ḥădāshāh== cite la Septante", [
        "The ==Bəřīth Ḥădāshāh== quotes the Septuagint",
        "La ==Bəřīth Ḥădāshāh== cita la Septuaginta",
        "Die ==Bəřīth Ḥădāshāh== zitiert die Septuaginta",
        "ה־==ברית חדשה== מצטטת את תרגום השבעים",
        "==Bəřīth Ḥădāshāh==（ベ˘リーㇲ゚・ʿハ˘ダーシャー）は七十人訳を引用する",
        "==Bəřīth Ḥădāshāh==（伯哩¯思·海˘达¯沙¯°） 引用七十士译本",
    ]),
    // app
    ("La Bible ONT", [
        "ONT Bible",
        "La Biblia ONT",
        "ONT-Bibel",
        "התנ״ך ONT",
        "ONT聖書",
        "ONT圣经",
    ]),
    // site
    ("La Bible ONT est une restitution en cours. Le corpus s'étend à mesure que les unités sont verrouillées.", [
        "ONT Bible is a restoration in progress. The corpus grows as the units are locked.",
        "La Biblia ONT es una restitución en curso. El corpus crece a medida que se cierran las unidades.",
        "Die ONT-Bibel ist eine Wiederherstellung im Werden. Das Korpus wächst, sobald die Einheiten abgeschlossen sind.",
        "התנ״ך ONT הוא שחזור בתהליך. הקורפוס מתרחב ככל שהיחידות ננעלות.",
        "ONT聖書は復元の途上にあります。単元が確定するにつれてコーパスは広がります。",
        "ONT圣经是一项正在进行的复原工作。随着各单元的锁定，语料不断扩展。",
    ]),
    // site
    ("La Bible ONT sur iPhone et iPad — le corpus hors ligne, les trois niveaux du texte, le verset du jour. Gratuite, sans publicité.", [
        "The ONT Bible on iPhone and iPad — the corpus offline, the three levels of the text, the verse of the day. Free, without ads.",
        "La Biblia ONT en iPhone y iPad — el corpus sin conexión, los tres niveles del texto, el versículo del día. Gratuita, sin publicidad.",
        "Die ONT-Bibel auf iPhone und iPad — das Korpus offline, die drei Ebenen des Textes, der Vers des Tages. Kostenlos, ohne Werbung.",
        "התנ״ך ONT באייפון ובאייפד – הקורפוס בלי חיבור, שלוש רמות הטקסט, הפסוק היומי. בחינם, ללא פרסומות.",
        "iPhoneとiPadのONT聖書 — オフラインのコーパス、本文の三つの層、今日の一節。無料、広告なし。",
        "iPhone 和 iPad 上的 ONT圣经——离线的语料、文本的三个层次、每日经文。免费，无广告。",
    ]),
    // site
    ("La Bible ONT sur iPhone — le corpus hors ligne, les trois niveaux du texte, le verset du jour. En bêta publique sur TestFlight, gratuite et sans publicité.", [
        "The ONT Bible on iPhone — the corpus offline, the three levels of the text, the verse of the day. In public beta on TestFlight, free and without ads.",
        "La Biblia ONT en iPhone — el corpus sin conexión, los tres niveles del texto, el versículo del día. En beta pública en TestFlight, gratuita y sin publicidad.",
        "Die ONT-Bibel auf dem iPhone — das Korpus offline, die drei Ebenen des Textes, der Vers des Tages. Als öffentliche Beta auf TestFlight, kostenlos und ohne Werbung.",
        "התנ״ך ONT באייפון – הקורפוס בלי חיבור, שלוש רמות הטקסט, הפסוק היומי. בבטא ציבורית ב־TestFlight, בחינם וללא פרסומות.",
        "iPhoneのONT聖書 — オフラインのコーパス、本文の三つの層、今日の一節。TestFlightで公開ベータ中、無料で広告なし。",
        "iPhone 上的 ONT圣经——离线的语料、文本的三个层次、每日经文。在 TestFlight 公开测试中，免费，无广告。",
    ]),
    // site
    ("La Bible ONT — accueil", [
        "ONT Bible — home",
        "La Biblia ONT — inicio",
        "ONT-Bibel — Startseite",
        "התנ״ך ONT — דף הבית",
        "ONT聖書 — ホーム",
        "ONT圣经 — 首页",
    ]),
    // site
    ("La Bible ONT — l'accueil", [
        "ONT Bible — home",
        "La Biblia ONT — inicio",
        "ONT-Bibel — Startseite",
        "התנ״ך ONT — דף הבית",
        "ONT聖書 — ホーム",
        "ONT圣经 — 首页",
    ]),
    // site
    ("La Bible ONT — la Bible depuis l'ontologie hébraïque", [
        "ONT Bible — the Bible read from Hebrew ontology",
        "La Biblia ONT — la Biblia desde la ontología hebrea",
        "ONT-Bibel — die Bibel aus der hebräischen Ontologie",
        "התנ״ך ONT – המקרא מתוך האונטולוגיה העברית",
        "ONT聖書 — ヘブライの存在論から読む聖書",
        "ONT圣经——从希伯来本体论读圣经",
    ]),
    // site
    ("La Bible ONT — מקרא הקדם", [
        "ONT Bible — מקרא הקדם",
        "La Biblia ONT — מקרא הקדם",
        "ONT-Bibel — מקרא הקדם",
        "התנ״ך ONT — מקרא הקדם",
        "ONT聖書 — מקרא הקדם",
        "ONT圣经 — מקרא הקדם",
    ]),
    // site
    ("La Septante", [
        "The Septuagint",
        "La Septuaginta",
        "Die Septuaginta",
        "תרגום השבעים",
        "七十人訳",
        "七十士译本",
    ]),
    // site
    ("La Terre *existait déjà*. La matière est là. Les eaux sont là. Et le texte dit pourtant qu'elle est {{tohū wā-vohū|tohu-wa-vohu}} — sans ordre, sans fonction, sans habitant. Présente matériellement, inexistante fonctionnellement. Aucun cadre grec ne peut porter cette phrase sans la casser : dans la substance, ce qui est là *est*, et il n'y a rien à ajouter.", [
        "The Earth *already existed*. The matter is there. The waters are there. And yet the text says it is {{tohū wā-vohū|tohu-wa-vohu}} — without order, without function, without inhabitant. Materially present, functionally nonexistent. No Greek frame can carry this sentence without breaking it: in substance, what is there *is*, and there is nothing to add.",
        "La Tierra *ya existía*. La materia está ahí. Las aguas están ahí. Y sin embargo el texto dice que es {{tohū wā-vohū|tohu-wa-vohu}} — sin orden, sin función, sin habitante. Presente materialmente, inexistente funcionalmente. Ningún marco griego puede sostener esta frase sin romperla: en la sustancia, lo que está ahí *es*, y no hay nada que añadir.",
        "Die Erde *existierte bereits*. Die Materie ist da. Die Wasser sind da. Und doch sagt der Text, sie sei {{tohū wā-vohū|tohu-wa-vohu}} — ohne Ordnung, ohne Funktion, ohne Bewohner. Materiell vorhanden, funktional nicht existent. Kein griechischer Rahmen kann diesen Satz tragen, ohne ihn zu zerbrechen: In der Substanz *ist*, was da ist, und es gibt nichts hinzuzufügen.",
        "הארץ *כבר הייתה קיימת*. החומר נמצא. המים נמצאים. ובכל זאת הכתוב אומר שהיא {{tohū wā-vohū|tohu-wa-vohu}} (<<תֹהוּ וָבֹהוּ>>) – בלי סדר, בלי תפקיד, בלי יושבים. נוכחת כחומר, אינה קיימת כתפקיד. שום מסגרת יוונית אינה יכולה לשאת את המשפט הזה בלי לשבור אותו: בעולם הסובסטנציה, מה שנמצא שם *קיים*, ואין מה להוסיף.",
        "地は*すでに存在していました*。物質はそこにあります。水もそこにあります。それなのに本文は、地が{{tohū wā-vohū|tohu-wa-vohu}}（トフー・ワー＝ヴォフー）だと言います — 秩序もなく、機能もなく、住む者もない。物質としてはそこにあり、機能としては存在しない。ギリシアの枠組みは、どれもこの文を壊さずに担うことができません。実体においては、そこにあるものは*ある*のであって、付け加えることは何もないからです。",
        "地*已经存在*。物质在那里。水在那里。可是文本却说它是 {{tohū wā-vohū|tohu-wa-vohu}}（托胡¯·娃¯-沃胡¯）——没有秩序，没有功能，没有居民。物质上在场，功能上不存在。没有任何希腊框架能承载这句话而不把它弄碎：在实体里，在那里的就*是*，没什么可补充的。",
    ]),
    // site
    ("La base légale est **votre consentement**, donné en activant le réglage et retiré en le coupant. La livraison passe par Apple (APNs) ; le jeton, lui, est conservé sur nos serveurs en Europe.", [
        "The legal basis is **your consent**, given by turning the setting on and withdrawn by turning it off. Delivery goes through Apple (APNs); the token itself is stored on our servers in Europe.",
        "La base jurídica es **su consentimiento**, otorgado al activar el ajuste y retirado al desactivarlo. La entrega pasa por Apple (APNs); el token, por su parte, se conserva en nuestros servidores en Europa.",
        "Rechtsgrundlage ist **Ihre Einwilligung**, erteilt durch das Einschalten der Einstellung und widerrufen durch das Ausschalten. Die Zustellung läuft über Apple (APNs); das Token selbst wird auf unseren Servern in Europa gespeichert.",
        "הבסיס החוקי הוא **הסכמתכם**, הניתנת בהפעלת ההגדרה ומבוטלת בכיבויה. המסירה עוברת דרך Apple (APNs); האסימון עצמו נשמר בשרתים שלנו באירופה.",
        "法的根拠は**あなたの同意**です。同意は設定をオンにすることで与えられ、オフにすることで撤回されます。配信はApple（APNs）を経由しますが、トークンそのものはヨーロッパにある私たちのサーバーに保存されます。",
        "法律依据是**您的同意**：开启此设置即表示同意，关闭即撤回同意。推送由 Apple（APNs）投递；令牌本身则保存在我们位于欧洲的服务器上。",
    ]),
    // site
    ("La connexion passe par Apple, Google ou GitHub. Vous pouvez révoquer l'autorisation à tout moment depuis les réglages du fournisseur concerné. La Bible ONT n'est affiliée à aucun d'eux.", [
        "Sign-in goes through Apple, Google or GitHub. You can revoke the authorization at any time in the settings of the provider concerned. ONT Bible is not affiliated with any of them.",
        "El inicio de sesión pasa por Apple, Google o GitHub. Puede revocar la autorización en cualquier momento desde los ajustes del proveedor correspondiente. La Biblia ONT no está afiliada a ninguno de ellos.",
        "Die Anmeldung läuft über Apple, Google oder GitHub. Sie können die Berechtigung jederzeit in den Einstellungen des jeweiligen Anbieters widerrufen. Die ONT-Bibel ist mit keinem von ihnen verbunden.",
        "ההתחברות נעשית דרך Apple, Google או GitHub. אפשר לבטל את ההרשאה בכל עת בהגדרות של הספק הנוגע בדבר. התנ״ך ONT אינו קשור לאף אחד מהם.",
        "ログインはApple、Google、GitHubのいずれかを通じて行います。許可はいつでも、該当するサービスの設定から取り消せます。ONT聖書はそのいずれとも提携していません。",
        "登录通过 Apple、Google 或 GitHub 进行。您可以随时在相应服务商的设置中撤销授权。ONT圣经与其中任何一家均无关联。",
    ]),
    // site
    ("La crise de 167 et la révolte des Maccabées ont rendu le Temple. Elles n'ont pas rendu le cadre : on peut chasser une garnison, on ne désapprend pas une manière de penser.", [
        "The crisis of 167 and the Maccabean revolt gave back the Temple. They did not give back the frame: one can drive out a garrison, one does not unlearn a way of thinking.",
        "La crisis de 167 y la revuelta de los Macabeos devolvieron el Templo. No devolvieron el marco: se puede expulsar una guarnición, no se desaprende una manera de pensar.",
        "Die Krise von 167 und der Makkabäeraufstand haben den Tempel zurückgegeben. Den Rahmen haben sie nicht zurückgegeben: Eine Garnison kann man vertreiben, eine Denkweise verlernt man nicht.",
        "המשבר של 167 ומרד המקבים החזירו את המקדש. הם לא החזירו את המסגרת: אפשר לגרש חיל מצב, אי אפשר להתנער מדרך חשיבה שנלמדה.",
        "167年の危機とマカバイの反乱は、神殿を取り戻しました。枠組みは取り戻しませんでした。守備隊は追い払えても、考え方を忘れることはできないのです。",
        "167 年的危机和马加比起义夺回了圣殿。它们没有夺回框架：驻军可以赶走，思维方式却忘不掉。",
    ]),
    // site
    ("La doctrine se formule désormais dans le vocabulaire technique de la métaphysique grecque : ~οὐσία~ (la substance), ~ὑπόστασις~, ~φύσις~ (la nature). On ne discute plus de fonctions et de rôles dans un ordre. On discute de natures et de substances. Le basculement est achevé, et il est officiel.", [
        "Doctrine is now formulated in the technical vocabulary of Greek metaphysics: ~οὐσία~ (substance), ~ὑπόστασις~, ~φύσις~ (nature). People no longer debate functions and roles in an order. They debate natures and substances. The shift is complete, and it is official.",
        "La doctrina se formula en adelante en el vocabulario técnico de la metafísica griega: ~οὐσία~ (la sustancia), ~ὑπόστασις~, ~φύσις~ (la naturaleza). Ya no se discute de funciones y de papeles en un orden. Se discute de naturalezas y de sustancias. El vuelco está consumado, y es oficial.",
        "Die Lehre wird fortan im Fachwortschatz der griechischen Metaphysik formuliert: ~οὐσία~ (die Substanz), ~ὑπόστασις~, ~φύσις~ (die Natur). Man streitet nicht mehr über Funktionen und Rollen in einer Ordnung. Man streitet über Naturen und Substanzen. Der Umschwung ist vollzogen, und er ist amtlich.",
        "מעתה הדוקטרינה מנוסחת באוצר המילים הטכני של המטפיזיקה היוונית: ~οὐσία~ (הסובסטנציה), ~ὑπόστασις~, ~φύσις~ (הטבע). כבר לא דנים בתפקידים ובמקומות בתוך סדר. דנים בטבעים ובסובסטנציות. המהפך הושלם, והוא רשמי.",
        "教理はこれ以後、ギリシア形而上学の専門用語で言い表されます：~οὐσία~（実体）、~ὑπόστασις~、~φύσις~（本性）。秩序の中の機能と役割について論じることは、もうありません。本性と実体について論じるのです。転換は完了し、しかも公式のものになります。",
        "教义从此用希腊形而上学的专门词汇来表述：~οὐσία~（实体）、~ὑπόστασις~、~φύσις~（本性）。人们不再讨论秩序中的功能和角色，而是讨论本性和实体。转向完成了，而且是官方的。",
    ]),
    // site
    ("La dégradation a une histoire, et elle est datable. Elle ne commence pas au Moyen Âge ni à la Réforme. Elle commence pendant que le corpus s'écrit encore.", [
        "The degradation has a history, and it can be dated. It does not begin in the Middle Ages or at the Reformation. It begins while the corpus is still being written.",
        "La degradación tiene una historia, y se puede fechar. No empieza en la Edad Media ni en la Reforma. Empieza mientras el corpus todavía se está escribiendo.",
        "Der Verfall hat eine Geschichte, und sie lässt sich datieren. Sie beginnt nicht im Mittelalter und nicht in der Reformation. Sie beginnt, während das Korpus noch geschrieben wird.",
        "להידרדרות יש היסטוריה, ואפשר לתארך אותה. היא אינה מתחילה בימי הביניים ולא ברפורמציה. היא מתחילה בזמן שהכתבים עוד נכתבים.",
        "この劣化には歴史があり、年代を定めることができます。中世に始まるのでも、宗教改革に始まるのでもありません。書物がまだ書かれているあいだに始まります。",
        "这场退化有一段历史，而且可以断代。它不是始于中世纪，也不是始于宗教改革。它始于经书还在写成的时候。",
    ]),
    // site
    ("La déportation en ==Mitsřayim== (l'Égypte)", [
        "The deportation to ==Mitsřayim== (Egypt)",
        "La deportación a ==Mitsřayim== (Egipto)",
        "Die Deportation nach ==Mitsřayim== (Ägypten)",
        "הגלות ל־==מצרים== (מצרים)",
        "==Mitsřayim==（エジプト）への捕囚",
        "被掳到 ==Mitsřayim==（埃及）",
    ]),
    // site
    ("La déportation à ==Bāvèl== (Babylone)", [
        "The deportation to ==Bāvèl== (Babylon)",
        "La deportación a ==Bāvèl== (Babilonia)",
        "Die Deportation nach ==Bāvèl== (Babylon)",
        "הגלות ל־==בבל== (בבל)",
        "==Bāvèl==（バビロン）への捕囚",
        "被掳到 ==Bāvèl==（巴比伦）",
    ]),
    // site
    ("La fiche entière", [
        "The full entry",
        "La ficha completa",
        "Der ganze Eintrag",
        "הערך המלא",
        "項目全体",
        "完整词条",
    ]),
    // app
    ("La fonte du système, robuste et familière", [
        "The system font, sturdy and familiar",
        "La fuente del sistema, robusta y familiar",
        "Die Systemschrift, robust und vertraut",
        "גופן המערכת, יציב ומוכר",
        "システムフォント、堅牢で親しみやすい",
        "系统字体，稳健而熟悉",
    ]),
    // site
    ("La glose ne dit que ce que le champ sémantique hébreu portait pour son lecteur d'origine. Elle rend explicite un implicite ; elle n'ajoute rien. C'est la tradition des Targoums, pas celle du commentaire.", [
        "The gloss says only what the Hebrew semantic field carried for its original reader. It makes an implicit explicit; it adds nothing. This is the tradition of the Targums, not that of commentary.",
        "La glosa solo dice lo que el campo semántico hebreo llevaba para su lector original. Hace explícito un implícito; no añade nada. Es la tradición de los targumes, no la del comentario.",
        "Die Glosse sagt nur, was das hebräische Bedeutungsfeld für seinen ursprünglichen Leser trug. Sie macht ein Implizites explizit; sie fügt nichts hinzu. Das ist die Tradition der Targume, nicht die des Kommentars.",
        "הביאור אומר רק את מה שהשדה הסמנטי העברי נשא עבור קוראו המקורי. הוא הופך סמוי לגלוי; הוא אינו מוסיף דבר. זו מסורת התרגומים הארמיים, לא מסורת הפירוש.",
        "注解が言うのは、ヘブライ語の意味の場が元の読み手にとって担っていたことだけです。暗黙のものを明らかにし、何も付け加えません。注釈の伝統ではなく、タルグムの伝統です。",
        "注解只说希伯来语义场对它原本的读者所承载的东西。它把隐含的说明白；它不添加任何东西。这是塔古姆的传统，不是注释的传统。",
    ]),
    // site
    ("La glose — 4,62:1", [
        "The gloss — 4.62:1",
        "La glosa — 4,62:1",
        "Die Glosse — 4,62:1",
        "הביאור — 4.62:1",
        "注釈——4.62:1",
        "注释——4.62:1",
    ]),
    // app
    ("La lecture, les surlignages et les notes fonctionnent entièrement sans compte. La connexion ne sert qu'à les retrouver sur un autre appareil.", [
        "Reading, highlights and notes work fully without an account. Signing in only lets you find them on another device.",
        "La lectura, los resaltados y las notas funcionan por completo sin cuenta. Iniciar sesión solo sirve para encontrarlos en otro dispositivo.",
        "Lesen, Markierungen und Notizen funktionieren vollständig ohne Konto. Die Anmeldung dient nur dazu, sie auf einem anderen Gerät wiederzufinden.",
        "הקריאה, הסימונים וההערות פועלים במלואם גם ללא חשבון. ההתחברות נועדה רק כדי למצוא אותם במכשיר אחר.",
        "読書、ハイライト、メモはアカウントなしですべて使えます。サインインは、ほかの端末で同じものを見るためだけのものです。",
        "阅读、标记和笔记无需账户即可完整使用。登录只是为了在其他设备上找到它们。",
    ]),
    // app
    ("La lettre classique de l'imprimerie hébraïque", [
        "The classic letter of Hebrew printing",
        "La letra clásica de la imprenta hebrea",
        "Die klassische Schrift des hebräischen Buchdrucks",
        "האות הקלאסית של הדפוס העברי",
        "ヘブライ語印刷の古典的な書体",
        "希伯来印刷的经典字体",
    ]),
    // app
    ("La lettre du livre imprimé classique", [
        "The lettering of the classic printed book",
        "La letra del libro impreso clásico",
        "Die Schrift des klassischen gedruckten Buchs",
        "האות של הספר המודפס הקלאסי",
        "古典的な印刷本の書体",
        "经典印刷书籍的字体",
    ]),
    // site
    ("La liseuse", [
        "The reader",
        "El lector",
        "Der Reader",
        "הקורא",
        "リーダー",
        "阅读器",
    ]),
    // site
    ("La preuve du cadre se trouve à l'intérieur du cadre, et c'est la langue elle-même. Le grec et l'hébreu ne font pas le même travail. Le grec *définit* le réel. L'hébreu le *constitue*.", [
        "The proof of the frame lies inside the frame, and it is the language itself. Greek and Hebrew do not do the same work. Greek *defines* reality. Hebrew *constitutes* it.",
        "La prueba del marco se encuentra dentro del marco, y es la lengua misma. El griego y el hebreo no hacen el mismo trabajo. El griego *define* lo real. El hebreo lo *constituye*.",
        "Der Beweis des Rahmens liegt im Rahmen selbst, und es ist die Sprache. Griechisch und Hebräisch leisten nicht dieselbe Arbeit. Das Griechische *definiert* das Wirkliche. Das Hebräische *konstituiert* es.",
        "ההוכחה למסגרת נמצאת בתוך המסגרת, והיא השפה עצמה. היוונית והעברית אינן עושות אותה עבודה. היוונית *מגדירה* את המציאות. העברית *מכוננת* אותה.",
        "枠組みの証拠は枠組みの内側にあり、それは言語そのものです。ギリシア語とヘブライ語は同じ仕事をしません。ギリシア語は現実を*定義*します。ヘブライ語は現実を*構成*します。",
        "框架的证据就在框架里面，那就是语言本身。希腊语和希伯来语做的不是同一件事。希腊语*定义*实在。希伯来语*构成*实在。",
    ]),
    // site
    ("La question hébraïque n'est pas celle-là", [
        "The Hebrew question is not that one",
        "La pregunta hebrea no es esa",
        "Die hebräische Frage ist nicht diese",
        "השאלה העברית אינה זו",
        "ヘブライの問いはそれではない",
        "希伯来的问题不是这一个",
    ]),
    // site
    ("La restitution française du corpus hébreu et araméen antique, lue depuis l'ontologie hébraïque. Le cosmos hébreu n'est pas une usine : c'est un Temple.", [
        "A restitution of the ancient Hebrew and Aramaic corpus, read from Hebrew ontology. The Hebrew cosmos is not a factory: it is a Temple.",
        "Una restitución del corpus hebreo y arameo antiguo, leído desde la ontología hebrea. El cosmos hebreo no es una fábrica: es un Templo.",
        "Eine Wiedergabe des alten hebräischen und aramäischen Korpus, gelesen aus der hebräischen Ontologie. Der hebräische Kosmos ist keine Fabrik: Er ist ein Tempel.",
        "שחזור של הקורפוס העברי והארמי הקדום, הנקרא מתוך האונטולוגיה העברית. הקוסמוס העברי אינו בית חרושת: הוא מקדש.",
        "古代ヘブライ語・アラム語のコーパスを、ヘブライの存在論から読み直す復元。ヘブライの宇宙は工場ではありません。神殿です。",
        "对古代希伯来文和亚兰文语料的复原，从希伯来本体论来读。希伯来的宇宙不是工厂：它是圣殿。",
    ]),
    // site
    ("La substance, elle, ne se rencontre jamais. Elle se postule. C'est une couche que la pensée grecque a posée sous le réel pour l'expliquer, et que vingt-cinq siècles ont fini par prendre pour le fond.", [
        "Substance, for its part, is never met. It is postulated. It is a layer that Greek thought laid beneath reality to explain it, and that twenty-five centuries ended up taking for the ground.",
        "La sustancia, en cambio, nunca se encuentra. Se postula. Es una capa que el pensamiento griego puso bajo lo real para explicarlo, y que veinticinco siglos acabaron tomando por el fondo.",
        "Der Substanz hingegen begegnet man nie. Man postuliert sie. Sie ist eine Schicht, die das griechische Denken unter das Wirkliche gelegt hat, um es zu erklären, und die fünfundzwanzig Jahrhunderte schließlich für den Grund gehalten haben.",
        "הסובסטנציה, לעומת זאת, אינה נפגשת לעולם. מניחים אותה. זו שכבה שהמחשבה היוונית הניחה מתחת למציאות כדי להסביר אותה, ושעשרים וחמש מאות שנה התייחסו אליה בסוף כאל הקרקע עצמה.",
        "実体のほうは、決して出会われません。それは仮定されるのです。ギリシアの思想が現実を説明するために、その下に敷いた一枚の層であり、二十五世紀がついにそれを底だと思い込んだのです。",
        "实体却从来遇不见。它是被假定的。它是希腊思想为了解释实在而铺在实在底下的一层，而二十五个世纪终于把它当成了底。",
    ]),
    // app
    ("La suppression efface la copie sur le serveur. Vos annotations restent sur cet appareil.", [
        "Deleting erases the copy on the server. Your annotations stay on this device.",
        "La eliminación borra la copia del servidor. Sus anotaciones se quedan en este dispositivo.",
        "Das Löschen entfernt die Kopie auf dem Server. Ihre Anmerkungen bleiben auf diesem Gerät.",
        "המחיקה מוחקת את העותק שבשרת. ההערות נשארות במכשיר הזה.",
        "削除するとサーバー上のコピーが消去されます。注釈はこの端末に残ります。",
        "删除会清除服务器上的副本。您的批注会保留在此设备上。",
    ]),
    // site
    ("La translittération et l'hébreu, toujours les deux. Pour qu'on puisse vérifier au lieu de croire.", [
        "The transliteration and the Hebrew, always both. So that one can check instead of believing.",
        "La transliteración y el hebreo, siempre los dos. Para poder comprobar en vez de creer.",
        "Die Transliteration und das Hebräische, immer beides. Damit man prüfen kann, statt zu glauben.",
        "התעתיק והעברית, תמיד שניהם. כדי שאפשר יהיה לבדוק במקום להאמין.",
        "翻字とヘブライ語、つねに両方。信じるのではなく、確かめられるように。",
        "音译与希伯来原文，总是两者并列。让人可以核对，而不必轻信。",
    ]),
    // app
    ("La ville", [
        "The city",
        "La ciudad",
        "Die Stadt",
        "העיר",
        "町",
        "城",
    ]),
    // site
    ("La webapp La Bible ONT dans un navigateur, sur un ordinateur portable.", [
        "The ONT Bible webapp in a browser, on a laptop.",
        "La webapp La Biblia ONT en un navegador, en un ordenador portátil.",
        "Die Web-App ONT-Bibel in einem Browser, auf einem Laptop.",
        "אפליקציית הרשת התנ״ך ONT בדפדפן, במחשב נייד.",
        "ノートパソコンのブラウザで開いているONT聖書のウェブアプリ。",
        "笔记本电脑浏览器中的 ONT圣经网页应用。",
    ]),
    // app
    ("Langue", [
        "Language",
        "Idioma",
        "Sprache",
        "שפה",
        "言語",
        "语言",
    ]),
    // app
    ("Langue du pont", [
        "Familiar Name Language",
        "Idioma del nombre habitual",
        "Sprache des gebräuchlichen Namens",
        "שפת השם המוכר",
        "通称の言語",
        "常用名称的语言",
    ]),
    // site
    ("Largeur de la barre latérale", [
        "Sidebar width",
        "Anchura de la barra lateral",
        "Breite der Seitenleiste",
        "רוחב הסרגל הצדדי",
        "サイドバーの幅",
        "侧边栏宽度",
    ]),
    // app
    ("Le %@", [
        "The %@",
        "El %@",
        "Der %@",
        "ה־%@",
        "%@",
        "%@",
    ]),
    // site
    ("Le **texte de la traduction** est autre chose. Il est consultable publiquement, mais aucune licence ne l'ouvre à la redistribution ou à la modification : il reste la propriété de son auteur. Citez-le librement, avec son renvoi ; pour un autre usage, écrivez.", [
        "The **text of the translation** is another matter. It is publicly available to read, but no license opens it to redistribution or modification: it remains the property of its author. Quote it freely, with its reference; for any other use, write to us.",
        "El **texto de la traducción** es otra cosa. Se puede consultar públicamente, pero ninguna licencia lo abre a la redistribución ni a la modificación: sigue siendo propiedad de su autor. Cítelo libremente, con su referencia; para cualquier otro uso, escríbanos.",
        "Der **Text der Übersetzung** ist etwas anderes. Er ist öffentlich einsehbar, doch keine Lizenz gibt ihn zur Weitergabe oder Veränderung frei: Er bleibt Eigentum seines Autors. Zitieren Sie ihn frei, mit seiner Stellenangabe; für jede andere Nutzung schreiben Sie uns.",
        "**נוסח התרגום** הוא עניין אחר. הוא פתוח לעיון הציבור, אך שום רישיון אינו מתיר להפיץ אותו מחדש או לשנות אותו: הוא נשאר קניינו של מחברו. מותר לצטט אותו בחופשיות, עם מראה המקום; לכל שימוש אחר, כתבו אלינו.",
        "**翻訳本文**は別です。誰でも閲覧できますが、再配布や改変を認めるライセンスはありません。本文は著者の所有物のままです。参照箇所を添えて、自由に引用してください。それ以外の利用については、ご連絡ください。",
        "**译文文本**则另当别论。它可供公开查阅，但没有任何许可允许再分发或修改：它仍归作者所有。欢迎自由引用，并注明经文出处；如需其他用途，请来信。",
    ]),
    // app
    ("Le Corpus", [
        "The Corpus",
        "El corpus",
        "Das Korpus",
        "הקורפוס",
        "コーパス",
        "语料",
    ]),
    // site
    ("Le cadre", [
        "The frame",
        "El marco",
        "Der Rahmen",
        "המסגרת",
        "枠組み",
        "框架",
    ]),
    // site
    ("Le code du site, de l'application et du pipeline est public sur [GitHub](https://github.com/ONTBible), avec sa licence.", [
        "The code of the site, the app and the pipeline is public on [GitHub](https://github.com/ONTBible), with its license.",
        "El código del sitio, de la aplicación y del pipeline es público en [GitHub](https://github.com/ONTBible), con su licencia.",
        "Der Code der Website, der App und der Pipeline ist auf [GitHub](https://github.com/ONTBible) öffentlich, mit seiner Lizenz.",
        "הקוד של האתר, של האפליקציה ושל צנרת העיבוד פומבי ב־[GitHub](https://github.com/ONTBible), עם הרישיון שלו.",
        "サイト、アプリ、パイプラインのコードは、ライセンスとともに[GitHub](https://github.com/ONTBible)で公開しています。",
        "网站、应用和数据处理管线的代码均在 [GitHub](https://github.com/ONTBible) 上公开，并附有许可证。",
    ]),
    // site
    ("Le code est ouvert, le texte ne l'est pas encore", [
        "The code is open, the text is not yet",
        "El código es abierto, el texto aún no",
        "Der Code ist offen, der Text noch nicht",
        "הקוד פתוח, הנוסח עדיין לא",
        "コードは公開、本文はまだ非公開",
        "代码已开放，文本尚未开放",
    ]),
    // site
    ("Le compte est facultatif : l'application se lit entièrement sans. Si vous en avez créé un, **Vous → Supprimer mon compte** efface la copie sur le serveur, sans passer par nous.", [
        "The account is optional: the app can be read entirely without one. If you have created one, **You → Delete my account** erases the copy on the server, without going through us.",
        "La cuenta es opcional: la aplicación se lee por completo sin ella. Si ha creado una, **Usted → Eliminar mi cuenta** borra la copia del servidor, sin pasar por nosotros.",
        "Das Konto ist freiwillig: Die App lässt sich vollständig ohne Konto lesen. Wenn Sie eines angelegt haben, löscht **Sie → Mein Konto löschen** die Kopie auf dem Server, ohne über uns zu gehen.",
        "החשבון אינו חובה: אפשר לקרוא באפליקציה במלואה בלעדיו. מי שיצר חשבון יכול למחוק את העותק שבשרת דרך **את/ה ← מחיקת החשבון שלי**, בלי לעבור דרכנו.",
        "アカウントは任意です。アプリはアカウントなしですべて読めます。作成した場合は、**あなた → アカウントを削除**でサーバー上のコピーを削除できます。私たちを通す必要はありません。",
        "账户是可选的：没有账户也能完整使用应用阅读。如果您已创建账户，**您 → 删除我的账户** 会删除服务器上的副本，无需经过我们。",
    ]),
    // app
    ("Le corps de la traduction reste toujours visible. Les gloses explicitent l'implicite hébreu ; le niveau 3 donne le mot original.", [
        "The body of the translation is always visible. Glosses make the implicit Hebrew explicit; level 3 gives the original word.",
        "El cuerpo de la traducción siempre está visible. Las glosas hacen explícito lo implícito del hebreo; el nivel 3 da la palabra original.",
        "Der Grundtext der Übersetzung bleibt immer sichtbar. Die Glossen machen das im Hebräischen Mitgemeinte ausdrücklich; Ebene 3 zeigt das Originalwort.",
        "גוף התרגום נשאר תמיד גלוי. הביאורים מפרשים את הסמוי בעברית; הרובד השלישי מביא את המילה המקורית.",
        "翻訳の本文は常に表示されます。注解はヘブライ語に含まれる暗黙の意味を明らかにし、第3階層は原語を示します。",
        "译文正文始终显示。注释阐明希伯来文中隐含的意思；第 3 层给出原文用词。",
    ]),
    // site
    ("Le corpus", [
        "The corpus",
        "El corpus",
        "Das Korpus",
        "הקורפוס",
        "コーパス",
        "语料",
    ]),
    // site
    ("Le corpus dans la poche, hors ligne, avec ses trois niveaux de lecture. Gratuite, sans publicité, sans achat.", [
        "The corpus in your pocket, offline, with its three levels of reading. Free, without ads, without purchases.",
        "El corpus en el bolsillo, sin conexión, con sus tres niveles de lectura. Gratuita, sin publicidad, sin compras.",
        "Das Korpus in der Tasche, offline, mit seinen drei Leseebenen. Kostenlos, ohne Werbung, ohne Käufe.",
        "הקורפוס בכיס, בלי חיבור, עם שלוש רמות הקריאה שלו. בחינם, ללא פרסומות, ללא רכישות.",
        "コーパスをポケットに、オフラインで、三つの読みの層とともに。無料、広告なし、課金なし。",
        "语料放进口袋，离线可用，带着三个阅读层次。免费，无广告，无内购。",
    ]),
    // site
    ("Le corpus est dans l'app. Un tunnel, un avion, un village sans réseau : le texte est là.", [
        "The corpus is in the app. A tunnel, a plane, a village without signal: the text is there.",
        "El corpus está en la app. Un túnel, un avión, un pueblo sin cobertura: el texto está ahí.",
        "Das Korpus ist in der App. Ein Tunnel, ein Flugzeug, ein Dorf ohne Netz: Der Text ist da.",
        "הקורפוס נמצא באפליקציה. מנהרה, מטוס, כפר בלי קליטה: הטקסט שם.",
        "コーパスはアプリの中にあります。トンネルでも、機内でも、電波のない村でも、本文はそこにあります。",
        "语料就在应用里。隧道、飞机、没有信号的村子：文本都在。",
    ]),
    // site
    ("Le corpus et l'application", [
        "The corpus and the app",
        "El corpus y la aplicación",
        "Der Korpus und die App",
        "הקורפוס והאפליקציה",
        "コーパスとアプリ",
        "语料与应用",
    ]),
    // site
    ("Le corpus et le code sont ", [
        "The corpus and the code are ",
        "El corpus y el código son ",
        "Korpus und Code sind ",
        "הקורפוס והקוד ",
        "コーパスとコードは",
        "语料与代码均已",
    ]),
    // site
    ("Le corpus hébreu et araméen, unité par unité. Les mots qui ne se traduisent pas restent debout. Ils sont en or. On les touche, et leur fiche s'ouvre.", [
        "The Hebrew and Aramaic corpus, unit by unit. The words that do not translate stay standing. They are in gold. You touch them, and their entry opens.",
        "El corpus hebreo y arameo, unidad por unidad. Las palabras que no se traducen quedan en pie. Están en oro. Se tocan, y su ficha se abre.",
        "Das hebräische und aramäische Korpus, Einheit für Einheit. Die Wörter, die sich nicht übersetzen lassen, bleiben stehen. Sie sind in Gold. Man berührt sie, und ihr Eintrag öffnet sich.",
        "הקורפוס העברי והארמי, יחידה אחר יחידה. המילים שאינן מתורגמות נשארות עומדות. הן בזהב. נוגעים בהן, והערך שלהן נפתח.",
        "ヘブライ語とアラム語のコーパスを、単位ごとに。訳せない語はそのまま立っています。金色です。触れると、その項目が開きます。",
        "希伯来文和亚兰文语料，一个单元接一个单元。不可译的词就那样立着。它们是金色的。点一下，它的词条就打开。",
    ]),
    // site
    ("Le corpus ne présente pas cela comme un progrès de la pensée. Il le présente comme la fracture d'un cosmos intégré, où tout était {{tōv|tov}} parce que tout tenait sa place. Restituer l'ontologie hébraïque, ce n'est donc pas préférer une école à une autre. C'est revenir en deçà de la fracture.", [
        "The corpus does not present this as progress of thought. It presents it as the fracture of an integrated cosmos, where everything was {{tōv|tov}} because everything held its place. Restoring Hebrew ontology is therefore not preferring one school over another. It is going back to before the fracture.",
        "El corpus no presenta esto como un progreso del pensamiento. Lo presenta como la fractura de un cosmos integrado, donde todo era {{tōv|tov}} porque todo ocupaba su lugar. Restituir la ontología hebrea no es, pues, preferir una escuela a otra. Es volver a antes de la fractura.",
        "Das Korpus stellt das nicht als Fortschritt des Denkens dar. Es stellt es als Bruch eines in sich gefügten Kosmos dar, in dem alles {{tōv|tov}} war, weil alles seinen Platz innehatte. Die hebräische Ontologie wiederherzustellen heißt also nicht, eine Schule einer anderen vorzuziehen. Es heißt, hinter den Bruch zurückzugehen.",
        "הכתבים אינם מציגים זאת כהתקדמות של המחשבה. הם מציגים זאת כשבר של קוסמוס שלם, שבו הכול היה {{tōv|tov}} (<<טוֹב>>) כי הכול עמד במקומו. שחזור האונטולוגיה העברית אינו אפוא העדפה של אסכולה אחת על פני אחרת. זו חזרה אל מה שלפני השבר.",
        "書物は、これを思考の進歩としては示していません。統合された宇宙の亀裂として示しています。そこでは、すべてがその場所を保っていたから、すべてが{{tōv|tov}}（トーヴ）でした。だからヘブライの存在論を復元することは、一つの学派を別の学派より好むことではありません。亀裂の手前へ戻ることです。",
        "经书并不把这呈现为思想的进步。它把这呈现为一个整合的宇宙的裂痕，在那个宇宙里，一切都是 {{tōv|tov}}（托¯弗），因为一切都守着自己的位置。所以复原希伯来本体论，不是在两个学派间偏好一个。而是回到裂痕之前。",
    ]),
    // site
    ("Le corpus porte un nom hébreu, la ==Kənèsèth== — le rassemblement — et il est ordonné en quatre modes qui ne sont pas des divisions canoniques mais des manières distinctes d'engager le réel : la ==Tōřāh== institue, les ==Nəvīʾīm== (les Prophètes) lisent l'alliance dans l'histoire, les ==Kəthūvīm== (les Écrits) habitent l'expérience, et les ==Nistāřōth== — les réalités voilées, que ce découpage est seul à nommer — traversent les structures invisibles. Là encore, c'est le principe de {{qāřāʾ|qaraʾ}} appliqué : si une distinction fonctionnelle est réelle, elle mérite un nom.", [
        "The corpus bears a Hebrew name, the ==Kənèsèth== — the gathering — and it is ordered in four modes that are not canonical divisions but distinct ways of engaging reality: the ==Tōřāh== institutes, the ==Nəvīʾīm== (the Prophets) read the covenant in history, the ==Kəthūvīm== (the Writings) inhabit experience, and the ==Nistāřōth== — the veiled realities, which this arrangement alone names — run through the invisible structures. Here again, it is the principle of {{qāřāʾ|qaraʾ}} applied: if a functional distinction is real, it deserves a name.",
        "El corpus lleva un nombre hebreo, la ==Kənèsèth== — la reunión — y está ordenado en cuatro modos que no son divisiones canónicas sino maneras distintas de abordar lo real: la ==Tōřāh== instituye, los ==Nəvīʾīm== (los Profetas) leen la alianza en la historia, los ==Kəthūvīm== (los Escritos) habitan la experiencia, y los ==Nistāřōth== — las realidades veladas, que solo esta división nombra — atraviesan las estructuras invisibles. Aquí también, es el principio de {{qāřāʾ|qaraʾ}} aplicado: si una distinción funcional es real, merece un nombre.",
        "Das Korpus trägt einen hebräischen Namen, die ==Kənèsèth== — die Versammlung —, und es ist in vier Modi geordnet, die keine kanonischen Einteilungen sind, sondern unterschiedliche Weisen, sich auf das Wirkliche einzulassen: Die ==Tōřāh== setzt ein, die ==Nəvīʾīm== (die Propheten) lesen den Bund in der Geschichte, die ==Kəthūvīm== (die Schriften) bewohnen die Erfahrung, und die ==Nistāřōth== — die verhüllten Wirklichkeiten, die allein diese Einteilung benennt — durchdringen die unsichtbaren Strukturen. Auch hier ist es das Prinzip von {{qāřāʾ|qaraʾ}}, angewandt: Ist eine funktionale Unterscheidung wirklich, verdient sie einen Namen.",
        "לכתבים יש שם עברי, ה־==כנסת== – הכינוס – והם מסודרים בארבעה אופנים שאינם חלוקות קאנוניות אלא דרכים נבדלות לעסוק במציאות: ה־==תורה== מייסדת, ה־==נביאים== (הנביאים) קוראים את הברית בתוך ההיסטוריה, ה־==כתובים== (הכתובים) שוכנים בתוך החוויה, וה־==נסתרות== – המציאויות הנסתרות, שהחלוקה הזאת לבדה נותנת להן שם – חוצים את המבנים הבלתי נראים. גם כאן זה עקרון ה־{{qāřāʾ|qaraʾ}} (<<קָרָא>>) בפעולה: אם הבחנה בין תפקידים היא אמיתית, היא ראויה לשם.",
        "書物にはヘブライの名があります。==Kənèsèth==（ケ˘ネセㇲ゚） — 集まり — です。そしてそれは四つの様式に整えられています。正典の区分ではなく、現実に関わる別々の仕方です。==Tōřāh==（トーラー）は制定し、==Nəvīʾīm==（預言者）は歴史の中に契約を読み、==Kəthūvīm==（諸書）は経験に住まい、==Nistāřōth==（ニㇲターローㇲ゚） — 覆われた現実、この区分だけが名指すもの — は見えない構造を貫きます。ここでもまた、{{qāřāʾ|qaraʾ}}（ʿカーラーʾ）の原理が適用されています。機能の区別が現実のものなら、それは名にふさわしいのです。",
        "经书有一个希伯来名字，==Kənèsèth==（柯聂赛思）——聚集——它按四种方式编排，这些不是正典的分类，而是接触实在的不同方式：==Tōřāh==（托¯喇¯°） 设立，==Nəvīʾīm==（先知书）在历史中读出盟约，==Kəthūvīm==（圣卷）栖居于经验，==Nistāřōth==（尼斯塔¯啰¯思）——被遮蔽的实在，只有这种划分才给它命名——穿透看不见的结构。这里同样是 {{qāřāʾ|qaraʾ}}（喀¯喇¯′） 原则的应用：一个功能上的区分若是真实的，它就配得一个名字。",
    ]),
    // site
    ("Le cosmos hébreu n'est pas une usine", [
        "The Hebrew cosmos is not a factory",
        "El cosmos hebreo no es una fábrica",
        "Der hebräische Kosmos ist keine Fabrik",
        "הקוסמוס העברי אינו בית חרושת",
        "ヘブライの宇宙は工場ではない",
        "希伯来的宇宙不是工厂",
    ]),
    // site
    ("Le déplacement est considérable. Dans le cadre grec, la dignité humaine tient à ce que l'homme *est* — une nature supérieure. Dans le cadre hébreu, elle tient à ce qu'il a *reçu* — un mandat. La première se possède. La seconde s'exerce, et peut se trahir.", [
        "The shift is considerable. In the Greek frame, human dignity rests on what man *is* — a superior nature. In the Hebrew frame, it rests on what he has *received* — a mandate. The first is possessed. The second is exercised, and can be betrayed.",
        "El desplazamiento es considerable. En el marco griego, la dignidad humana depende de lo que el hombre *es* — una naturaleza superior. En el marco hebreo, depende de lo que ha *recibido* — un mandato. La primera se posee. La segunda se ejerce, y puede traicionarse.",
        "Die Verschiebung ist beträchtlich. Im griechischen Rahmen beruht die Menschenwürde auf dem, was der Mensch *ist* — eine höhere Natur. Im hebräischen Rahmen beruht sie auf dem, was er *empfangen* hat — ein Mandat. Die erste besitzt man. Die zweite übt man aus, und man kann sie verraten.",
        "התזוזה גדולה. במסגרת היוונית, כבוד האדם תלוי במה שהאדם *הוא* – טבע עליון. במסגרת העברית, הוא תלוי במה שהוא *קיבל* – מינוי. את הראשון מחזיקים. את השני מממשים, ואפשר גם לבגוד בו.",
        "この移動は大きなものです。ギリシアの枠組みでは、人間の尊厳は人が何*である*か — より高い本性 — にかかっています。ヘブライの枠組みでは、人が何を*受けた*か — 一つの委任 — にかかっています。前者は所有されます。後者は行使され、裏切られることもあります。",
        "这个转移非同小可。在希腊框架里，人的尊严在于人*是*什么——一种更高的本性。在希伯来框架里，它在于人*领受*了什么——一项委任。前者是拥有的。后者是要去行使的，也可能被背叛。",
    ]),
    // site
    ("Le filtre n'est donc pas canonique. Il est ontologique, et il tient en une question : *ce texte pense-t-il en hébreu, ou en grec ?* Entre tout texte hébreu ou araméen antique qui éclaire le cosmos hébreu depuis l'intérieur. Sort tout texte qui a absorbé les catégories hellénistiques — fût-il d'auteur juif, comme Philon d'Alexandrie ou la *Sagesse de Salomon*. La distinction canon / apocryphe n'existe pas dans l'ONT.", [
        "The filter is therefore not canonical. It is ontological, and it fits in one question: *does this text think in Hebrew, or in Greek?* Every ancient Hebrew or Aramaic text that illuminates the Hebrew cosmos from the inside comes in. Every text that has absorbed Hellenistic categories goes out — even by a Jewish author, like Philo of Alexandria or the *Wisdom of Solomon*. The canon / apocrypha distinction does not exist in the ONT.",
        "El filtro no es, pues, canónico. Es ontológico, y cabe en una pregunta: *¿este texto piensa en hebreo, o en griego?* Entra todo texto hebreo o arameo antiguo que ilumine el cosmos hebreo desde dentro. Sale todo texto que haya absorbido las categorías helenísticas — aunque sea de autor judío, como Filón de Alejandría o la *Sabiduría de Salomón*. La distinción canon / apócrifo no existe en la ONT.",
        "Der Filter ist also nicht kanonisch. Er ist ontologisch, und er passt in eine Frage: *Denkt dieser Text hebräisch oder griechisch?* Hinein kommt jeder alte hebräische oder aramäische Text, der den hebräischen Kosmos von innen erhellt. Hinaus muss jeder Text, der die hellenistischen Kategorien aufgenommen hat — auch wenn er von einem jüdischen Autor stammt, wie Philo von Alexandria oder die *Weisheit Salomos*. Die Unterscheidung Kanon / Apokryphen gibt es in der ONT nicht.",
        "המסנן אינו אפוא קאנוני. הוא אונטולוגי, והוא נשען על שאלה אחת: *האם הכתוב הזה חושב בעברית, או ביוונית?* נכנס כל כתוב עברי או ארמי קדום שמאיר את הקוסמוס העברי מבפנים. יוצא כל כתוב שספג את הקטגוריות ההלניסטיות – גם אם מחברו יהודי, כמו פילון האלכסנדרוני או *חכמת שלמה*. ההבחנה בין קאנון לספרים החיצוניים אינה קיימת ב־ONT.",
        "だから篩は正典ではありません。存在論であり、一つの問いに尽きます：*この本文はヘブライ語で考えているか、それともギリシア語で考えているか？*内側からヘブライの宇宙を照らす古代のヘブライ語・アラム語の本文は、すべて入ります。ヘレニズムの範疇を吸収した本文は、すべて出ます — たとえユダヤ人の著者であっても。アレクサンドリアのフィロンや*ソロモンの知恵*のように。正典／外典の区別は、ONTには存在しません。",
        "所以筛选不是看正典。它是看本体论，归结为一个问题：*这个文本是用希伯来语思考，还是用希腊语思考？*凡是从内部照亮希伯来宇宙的古代希伯来语或阿拉米语文本，都进来。凡是吸收了希腊化范畴的文本，都出去——哪怕作者是犹太人，比如亚历山大的斐洛或*所罗门智训*。正典／次经的区分在 ONT 里不存在。",
    ]),
    // site
    ("Le français hérite", [
        "English inherits",
        "El español hereda",
        "Das Deutsche erbt",
        "הצרפתית יורשת",
        "日本語の聖書が受け継ぐ",
        "中文圣经承袭下来",
    ]),
    // site
    ("Le grec parle sur le monde. L'hébreu parle le monde.", [
        "Greek speaks about the world. Hebrew speaks the world.",
        "El griego habla sobre el mundo. El hebreo habla el mundo.",
        "Das Griechische spricht über die Welt. Das Hebräische spricht die Welt.",
        "היוונית מדברת על העולם. העברית מדברת את העולם.",
        "ギリシア語は世界について語る。ヘブライ語は世界を語る。",
        "希腊语谈论世界。希伯来语说出世界。",
    ]),
    // site
    ("Le gymnase n'est pas une salle de sport. C'est l'institution qui forme un homme grec — corps, langue, poésie, façon de raisonner. En une génération, l'élite qui transmet le texte a été formée à penser dans l'autre cadre. C'est là que {{mūsāř}}, la correction qui redresse, devient ~paideia~, la culture qui élève.", [
        "The gymnasium is not a sports hall. It is the institution that forms a Greek man — body, language, poetry, way of reasoning. In one generation, the elite that transmits the text has been trained to think in the other frame. That is where {{mūsāř}}, the correction that straightens, becomes ~paideia~, the culture that elevates.",
        "El gimnasio no es una sala de deporte. Es la institución que forma a un hombre griego — cuerpo, lengua, poesía, manera de razonar. En una generación, la élite que transmite el texto ha sido formada para pensar en el otro marco. Ahí es donde {{mūsāř}}, la corrección que endereza, se convierte en ~paideia~, la cultura que eleva.",
        "Das Gymnasion ist keine Sporthalle. Es ist die Institution, die einen griechischen Menschen formt — Körper, Sprache, Dichtung, Denkweise. In einer Generation ist die Elite, die den Text weitergibt, dazu ausgebildet worden, im anderen Rahmen zu denken. Dort wird {{mūsāř}}, die Zurechtweisung, die gerade richtet, zur ~paideia~, der Bildung, die erhebt.",
        "הגימנסיון אינו אולם ספורט. זה המוסד שמעצב אדם יווני – גוף, שפה, שירה, דרך חשיבה. בתוך דור אחד, האליטה שמעבירה את הכתוב חונכה לחשוב במסגרת האחרת. שם {{mūsāř}} (<<מוּסָר>>), התוכחה שמיישרת, נעשה ~paideia~, התרבות שמרוממת.",
        "体育場はスポーツ施設ではありません。ギリシア人を形づくる制度です — 体、言語、詩、理屈の立て方。一世代のうちに、本文を伝えるエリートは、もう一方の枠組みで考えるよう形づくられていました。ここで{{mūsāř}}（ムーサーㇽ）、立て直す矯正は、~paideia~、高める教養になります。",
        "体育场不是运动场馆。它是塑造一个希腊人的制度——身体、语言、诗歌、推理的方式。一代人之间，传承文本的精英已被培养成在另一个框架里思考。就是在这里，{{mūsāř}}（穆¯萨¯尔），那扶正人的管教，变成了 ~paideia~，那提升人的教养。",
    ]),
    // site
    ("Le gymnase à ==Yəřūshālayim==", [
        "The gymnasium in ==Yəřūshālayim==",
        "El gimnasio en ==Yəřūshālayim==",
        "Das Gymnasion in ==Yəřūshālayim==",
        "הגימנסיון ב־==ירושלים==",
        "==Yəřūshālayim==（イェ˘ルーシャーラ゚イィㇺ）の体育場",
        "==Yəřūshālayim==（耶噜¯沙¯拉易姆） 的体育场",
    ]),
    // site
    ("Le jeton est rangé sous son empreinte, jamais sous un identifiant de personne, et il **s'efface tout seul** après un an sans signe de vie.", [
        "The token is stored under its hash, never under a personal identifier, and it **erases itself** after one year with no sign of life.",
        "El token se guarda bajo su huella, nunca bajo un identificador de persona, y **se borra solo** tras un año sin señales de vida.",
        "Das Token wird unter seinem Hashwert abgelegt, nie unter einer Personenkennung, und es **löscht sich von selbst** nach einem Jahr ohne Lebenszeichen.",
        "האסימון נשמר לפי טביעת האצבע הדיגיטלית שלו, אף פעם לא לפי מזהה של אדם, והוא **נמחק מעצמו** אחרי שנה בלי סימן חיים.",
        "トークンはそのハッシュ値で保存され、個人の識別子で保存されることはありません。1年間動きがなければ**自動的に削除されます**。",
        "令牌以其哈希值存储，绝不以个人标识存储；一年没有任何活动迹象后，它会**自动删除**。",
    ]),
    // site
    ("Le jeton n'est **rattaché à aucun compte**. Il n'existe aucun moyen, chez nous, de relier un appareil à une personne.", [
        "The token is **tied to no account**. There is no way, on our side, to link a device to a person.",
        "El token **no está vinculado a ninguna cuenta**. No existe ningún medio, por nuestra parte, de relacionar un dispositivo con una persona.",
        "Das Token ist **mit keinem Konto verknüpft**. Es gibt bei uns keine Möglichkeit, ein Gerät einer Person zuzuordnen.",
        "האסימון **אינו מקושר לשום חשבון**. אין אצלנו שום דרך לקשר מכשיר לאדם.",
        "トークンは**どのアカウントにもひも付けられていません**。私たちの側には、端末と個人を結びつける手段がありません。",
        "令牌**不与任何账户关联**。在我们这里，没有任何办法把一台设备与某个人联系起来。",
    ]),
    // site
    ("Le jugement a changé. Pas une ligne du site n'avait bougé.", [
        "The verdict changed. Not one line of the site had moved.",
        "El juicio cambió. No se había movido ni una línea del sitio.",
        "Das Urteil änderte sich. Keine Zeile der Website hatte sich bewegt.",
        "השיפוט השתנה. אף שורה באתר לא זזה.",
        "評価は変わりました。サイトは一行も変わっていなかったのに。",
        "评判变了。网站上一行字也没有动过。",
    ]),
    // site
    ("Le latin fige, et le canon se ferme", [
        "Latin freezes, and the canon closes",
        "El latín fija, y el canon se cierra",
        "Das Latein legt fest, und der Kanon schließt sich",
        "הלטינית מקבעת, והקאנון נסגר",
        "ラテン語が固め、正典が閉じる",
        "拉丁语定型，正典封闭",
    ]),
    // site
    ("Le lexique porte les termes que la restitution a choisi de laisser debout. Celui-ci n'en fait pas partie — ou pas encore.", [
        "The lexicon holds the terms the restoration chose to leave standing. This one is not among them — or not yet.",
        "El léxico recoge los términos que la restitución eligió dejar en pie. Este no está entre ellos — o todavía no.",
        "Das Lexikon führt die Begriffe, die die Wiederherstellung stehen ließ. Dieser gehört nicht dazu — oder noch nicht.",
        "המילון נושא את המונחים שהשחזור בחר להשאיר עומדים. המונח הזה אינו ביניהם — או עוד לא.",
        "辞典には、復元があえて訳さずに残した語が収められています。この語はそこに含まれていません——少なくとも、まだ。",
        "词典收录复原工作选择原样保留的词语。此词不在其中——或者尚未收录。",
    ]),
    // app
    ("Le lexique, les fiches, les introductions et les titres.", [
        "The lexicon, entries, introductions and titles.",
        "El léxico, las fichas, las introducciones y los títulos.",
        "Das Lexikon, die Einträge, die Einleitungen und die Titel.",
        "הלקסיקון, הכרטיסים, המבואות והכותרות.",
        "辞典、項目、序文、見出し。",
        "词典、条目、引言和标题。",
    ]),
    // site
    ("Le lien est peut-être ancien, ou l'unité n'a pas encore été traduite. Le sommaire dit ce qui se lit aujourd'hui.", [
        "The link may be old, or the unit has not been translated yet. The contents say what can be read today.",
        "Puede que el enlace sea antiguo, o que la unidad aún no esté traducida. El índice dice lo que se puede leer hoy.",
        "Der Link ist vielleicht alt, oder die Einheit ist noch nicht übersetzt. Das Inhaltsverzeichnis sagt, was sich heute lesen lässt.",
        "ייתכן שהקישור ישן, או שהיחידה עוד לא תורגמה. התוכן מראה מה אפשר לקרוא היום.",
        "リンクが古いか、その単元がまだ翻訳されていないのかもしれません。目次に、いま読めるものがあります。",
        "链接也许已经过时，或者该单元尚未译出。目录列出了现在可读的内容。",
    ]),
    // site
    ("Le lien est peut-être ancien, ou le passage n'a pas encore été traduit.", [
        "The link may be old, or the passage has not been translated yet.",
        "Puede que el enlace sea antiguo, o que el pasaje aún no esté traducido.",
        "Der Link ist vielleicht alt, oder die Stelle ist noch nicht übersetzt.",
        "ייתכן שהקישור ישן, או שהקטע עוד לא תורגם.",
        "リンクが古いか、その箇所がまだ翻訳されていないのかもしれません。",
        "链接也许已经过时，或者这段经文尚未译出。",
    ]),
    // app
    ("Le livre qui porte son nom", [
        "The book that bears the name",
        "El libro que lleva su nombre",
        "Das Buch, das diesen Namen trägt",
        "הספר הנושא את השם",
        "この名を持つ書",
        "以此为名的书卷",
    ]),
    // site
    ("Le monde hébreu antique ne demande pas de quoi une chose est faite. Il demande quel rôle elle tient, quel nom elle porte, quelle place elle occupe dans un ordre. Une chose existe quand elle a une fonction assignée. Tant qu'elle n'en a pas, elle est là — et elle n'existe pas.", [
        "The ancient Hebrew world does not ask what a thing is made of. It asks what role it holds, what name it bears, what place it occupies in an order. A thing exists when it has an assigned function. As long as it has none, it is there — and it does not exist.",
        "El mundo hebreo antiguo no pregunta de qué está hecha una cosa. Pregunta qué papel desempeña, qué nombre lleva, qué lugar ocupa en un orden. Una cosa existe cuando tiene una función asignada. Mientras no la tiene, está ahí — y no existe.",
        "Die althebräische Welt fragt nicht, woraus ein Ding gemacht ist. Sie fragt, welche Rolle es innehat, welchen Namen es trägt, welchen Platz es in einer Ordnung einnimmt. Ein Ding existiert, wenn es eine zugewiesene Funktion hat. Solange es keine hat, ist es da — und es existiert nicht.",
        "העולם העברי הקדום אינו שואל ממה דבר עשוי. הוא שואל איזה תפקיד הוא ממלא, איזה שם הוא נושא, איזה מקום הוא תופס בתוך סדר. דבר קיים כשיש לו תפקיד שהוקצה לו. כל עוד אין לו, הוא נמצא שם – והוא אינו קיים.",
        "古代ヘブライの世界は、ものが何でできているかを問いません。それがどんな役割を担い、どんな名を持ち、秩序の中でどんな場所を占めるかを問います。ものは、機能を割り当てられたときに存在します。割り当てられていないあいだ、それはそこにあります — そして存在していません。",
        "古代希伯来的世界不问一个事物是由什么做成的。它问它担当什么角色，带着什么名字，在一个秩序里占什么位置。一个事物被指派了功能，才存在。还没有被指派的时候，它在那里——却不存在。",
    ]),
    // site
    ("Le mot a l'air d'un terme de séminaire. Il ne l'est pas. Il nomme la question la plus élémentaire qu'on puisse poser, et la seule à laquelle tout le monde a déjà répondu sans y avoir jamais pensé : *qu'est-ce que ça veut dire, pour une chose, d'exister ?*", [
        "The word sounds like a seminar term. It is not. It names the most elementary question one can ask, and the only one everyone has already answered without ever having thought about it: *what does it mean, for a thing, to exist?*",
        "La palabra suena a término de seminario. No lo es. Nombra la pregunta más elemental que se pueda plantear, y la única que todo el mundo ya ha respondido sin haber pensado jamás en ella: *¿qué quiere decir, para una cosa, existir?*",
        "Das Wort klingt nach Seminar. Das ist es nicht. Es benennt die elementarste Frage, die man stellen kann, und die einzige, die jeder schon beantwortet hat, ohne je darüber nachgedacht zu haben: *Was heißt es für ein Ding, zu existieren?*",
        "המילה נשמעת כמו מונח של סמינר. היא אינה כזו. היא נותנת שם לשאלה היסודית ביותר שאפשר לשאול, והיחידה שכל אחד כבר ענה עליה בלי שחשב עליה אי פעם: *מה זה אומר, שדבר כלשהו קיים?*",
        "この言葉は、ゼミの専門用語のように見えます。そうではありません。人が問える最も基本的な問いを名指しています。しかも、誰もが考えたこともないまま、すでに答えてしまっている唯一の問いです：*ものにとって、存在するとはどういうことか？*",
        "这个词看上去像研讨课上的术语。其实不是。它指的是人能提出的最基本的问题，也是唯一一个人人都已经回答过、却从没想过的问题：*对一个事物来说，存在是什么意思？*",
    ]),
    // site
    ("Le mot grec voulait dire « messager », ce qui était juste. Puis il s'est figé en nom d'espèce : une créature avec une nature, un rang, des ailes. Retour exact au geste grec — la fonction devient un être.", [
        "The Greek word meant “messenger,” which was right. Then it hardened into the name of a species: a creature with a nature, a rank, wings. An exact return to the Greek gesture — function becomes a being.",
        "La palabra griega quería decir «mensajero», lo cual era justo. Luego se fijó como nombre de especie: una criatura con una naturaleza, un rango, alas. Retorno exacto al gesto griego — la función se convierte en un ser.",
        "Das griechische Wort bedeutete „Bote“, und das war richtig. Dann erstarrte es zum Namen einer Gattung: ein Geschöpf mit einer Natur, einem Rang, Flügeln. Genaue Rückkehr zur griechischen Geste — die Funktion wird zu einem Wesen.",
        "המילה היוונית פירושה היה \"שליח\", וזה היה נכון. אחר כך היא קפאה לשם של מין: יצור עם טבע, דרגה, כנפיים. חזרה מדויקת למהלך היווני – התפקיד נעשה ישות.",
        "このギリシア語は「使者」を意味していて、それは正しかったのです。それから種の名に固まりました。本性と位階と翼を持つ被造物に。ギリシアの身ぶりへの正確な回帰です — 機能が存在者になるのです。",
        "这个希腊词原意是“信使”，这是对的。后来它凝固成一个物种的名字：一种有本性、有等级、有翅膀的受造物。这正好回到希腊的那个动作——功能变成了一个存在者。",
    ]),
    // site
    ("Le mot à chercher", [
        "The word to search for",
        "La palabra que buscar",
        "Das gesuchte Wort",
        "המילה לחיפוש",
        "検索する語",
        "要查找的词",
    ]),
    // site
    ("Le mécanisme existe et il est **obligatoire** : une animation doit déclarer si elle s'efface quand le système demande moins de mouvement, sinon le code ne compile pas. Une règle qu'il faut se rappeler à chaque appel n'est pas une règle, c'est un pari répété.", [
        "The mechanism exists and it is **mandatory**: an animation must declare whether it turns off when the system asks for less motion, or the code does not compile. A rule you have to remember at every call is not a rule, it is a repeated bet.",
        "El mecanismo existe y es **obligatorio**: una animación debe declarar si se desactiva cuando el sistema pide menos movimiento; si no, el código no compila. Una regla que hay que recordar en cada llamada no es una regla, es una apuesta repetida.",
        "Der Mechanismus existiert und ist **verpflichtend**: Eine Animation muss angeben, ob sie ausgeblendet wird, wenn das System weniger Bewegung verlangt, sonst kompiliert der Code nicht. Eine Regel, an die man bei jedem Aufruf denken muss, ist keine Regel, sondern eine wiederholte Wette.",
        "המנגנון קיים והוא **חובה**: כל אנימציה חייבת להצהיר אם היא מתבטלת כשהמערכת מבקשת פחות תנועה, אחרת הקוד לא עובר הידור. כלל שצריך לזכור בכל קריאה אינו כלל, אלא הימור חוזר.",
        "仕組みはすでにあり、**必須**です。各アニメーションは、システムが動きを減らすよう求めたときに消えるかどうかを宣言しなければならず、宣言がなければコードはコンパイルされません。呼び出すたびに思い出す必要がある規則は、規則ではなく、繰り返される賭けです。",
        "这一机制已经存在，而且是**强制的**：每个动画都必须声明，当系统要求减少动态效果时它是否消失，否则代码无法编译。每次调用都得记着的规则不是规则，而是一次次重复的赌博。",
    ]),
    // site
    ("Le même critère décide de tout, y compris de ce qu'on traduit. L'ONT ne se limite pas à la Bible canonique, parce que le canon chrétien est une construction tardive — quatrième siècle et après — que les auteurs des textes n'ont jamais connue. Le projet travaille sur la bibliothèque d'un Juif lettré du Second Temple.", [
        "The same criterion decides everything, including what gets translated. The ONT does not limit itself to the canonical Bible, because the Christian canon is a late construction — fourth century and after — that the authors of the texts never knew. The project works on the library of a learned Jew of the Second Temple period.",
        "El mismo criterio lo decide todo, incluido lo que se traduce. La ONT no se limita a la Biblia canónica, porque el canon cristiano es una construcción tardía — siglo IV y después — que los autores de los textos nunca conocieron. El proyecto trabaja sobre la biblioteca de un judío letrado del Segundo Templo.",
        "Dasselbe Kriterium entscheidet über alles, auch darüber, was übersetzt wird. Die ONT beschränkt sich nicht auf die kanonische Bibel, denn der christliche Kanon ist eine späte Konstruktion — viertes Jahrhundert und danach —, die die Autoren der Texte nie gekannt haben. Das Projekt arbeitet an der Bibliothek eines gebildeten Juden der Zeit des Zweiten Tempels.",
        "אותו קריטריון מכריע בכול, כולל במה שמתרגמים. ה־ONT אינו מוגבל למקרא הקאנוני, כי הקאנון הנוצרי הוא מבנה מאוחר – המאה הרביעית ואילך – שמחברי הכתובים לא הכירו מעולם. חתימת התנ״ך קדומה ממנו, ומועדה שנוי במחלוקת. הפרויקט עובד על הספרייה של יהודי משכיל בימי בית שני.",
        "同じ基準が、何を訳すかも含めてすべてを決めます。ONTは正典の聖書にとどまりません。キリスト教の正典は後代の構築物 — 4世紀以降 — で、本文の書き手たちが一度も知らなかったものだからです。このプロジェクトは、第二神殿時代の学識あるユダヤ人の書庫を扱っています。",
        "同一个标准决定一切，包括翻译什么。ONT 不局限于正典圣经，因为基督教的正典是一个很晚的建构——四世纪及以后——文本的作者们从来不知道。这个项目处理的是第二圣殿时期一位有学识的犹太人的书库。",
    ]),
    // app
    ("Le même nom", [
        "The same name",
        "El mismo nombre",
        "Derselbe Name",
        "אותו השם",
        "同じ名前",
        "同名",
    ]),
    // site
    ("Le même verset, deux mondes", [
        "The same verse, two worlds",
        "El mismo versículo, dos mundos",
        "Derselbe Vers, zwei Welten",
        "אותו פסוק, שני עולמות",
        "同じ一節、二つの世界",
        "同一节经文，两个世界",
    ]),
    // app
    ("Le nom reçu", [
        "Familiar Name",
        "Nombre habitual",
        "Gebräuchlicher Name",
        "השם המוכר",
        "通称",
        "常用名称",
    ]),
    // site
    ("Le plan du corpus se remanie : une adresse d'hier peut nommer une partie qui a changé de nom. Le sommaire dit celles d'aujourd'hui.", [
        "The plan of the corpus is being reshaped: yesterday's address may name a part that has changed its name. The contents give today's.",
        "El plan del corpus se reorganiza: una dirección de ayer puede nombrar una parte que ha cambiado de nombre. El índice dice las de hoy.",
        "Der Aufbau des Korpus wird umgestaltet: Eine Adresse von gestern kann einen Teil nennen, der umbenannt wurde. Das Inhaltsverzeichnis nennt die heutigen.",
        "מבנה הקורפוס משתנה: כתובת מאתמול יכולה לציין חלק ששמו שונה. התוכן מראה את החלקים של היום.",
        "コーパスの構成は組み替えられています。以前のアドレスが、名前の変わった部分を指していることがあります。目次に現在の部分があります。",
        "语料的结构正在调整：旧的地址可能指向已更名的部分。目录列出了现在的各部分。",
    ]),
    // app
    ("Le pluriel", [
        "The plural",
        "El plural",
        "Der Plural",
        "צורת הרבים",
        "複数形",
        "复数",
    ]),
    // site
    ("Le pourquoi", [
        "The why",
        "El porqué",
        "Das Warum",
        "הלמה",
        "なぜ",
        "缘由",
    ]),
    // site
    ("Le propos, l'auteur, et ce que l'ONT n'est pas", [
        "The purpose, the author, and what the ONT is not",
        "El propósito, el autor, y lo que la ONT no es",
        "Das Anliegen, der Autor, und was die ONT nicht ist",
        "המטרה, המחבר, ומה ONT איננו",
        "趣旨、著者、そしてONTではないもの",
        "宗旨、作者，以及ONT不是什么",
    ]),
    // site
    ("Le regard qui se met au-dessus du réel pour le découper en catégories — c'est l'arbre, et c'est le père de l'ontologie grecque.", [
        "The gaze that sets itself above reality to cut it into categories — that is the tree, and it is the father of Greek ontology.",
        "La mirada que se pone por encima de lo real para recortarlo en categorías — eso es el árbol, y es el padre de la ontología griega.",
        "Der Blick, der sich über das Wirkliche stellt, um es in Kategorien zu zerschneiden — das ist der Baum, und er ist der Vater der griechischen Ontologie.",
        "המבט שמציב את עצמו מעל המציאות כדי לחתוך אותה לקטגוריות – זה העץ, וזה אבי האונטולוגיה היוונית.",
        "現実の上に立ち、それを範疇に切り分けるまなざし — それが木であり、それがギリシアの存在論の父です。",
        "那站到实在之上、把它切成范畴的目光——那就是那棵树，也是希腊本体论之父。",
    ]),
    // site
    ("Le renversement le plus net. En grec classique, ~doxa~ est l'apparence, l'opinion — chez Platon, précisément ce qui s'oppose au savoir vrai. Le grec a donc pris le mot de *ce qui paraît* pour traduire le mot de *ce qui pèse*. La {{kāvōd|kavod}} peut se voir, mais elle est d'abord un poids.", [
        "The sharpest reversal. In classical Greek, ~doxa~ is appearance, opinion — in Plato, precisely what is opposed to true knowledge. So Greek took the word for *what appears* to translate the word for *what weighs*. The {{kāvōd|kavod}} can be seen, but it is first of all a weight.",
        "El vuelco más neto. En griego clásico, ~doxa~ es la apariencia, la opinión — en Platón, precisamente lo que se opone al saber verdadero. El griego tomó, pues, la palabra de *lo que aparece* para traducir la palabra de *lo que pesa*. La {{kāvōd|kavod}} puede verse, pero es ante todo un peso.",
        "Die deutlichste Umkehrung. Im klassischen Griechisch ist ~doxa~ der Schein, die Meinung — bei Platon genau das, was dem wahren Wissen entgegensteht. Das Griechische hat also das Wort für *das, was scheint* genommen, um das Wort für *das, was wiegt* zu übersetzen. Die {{kāvōd|kavod}} kann man sehen, aber sie ist zuerst ein Gewicht.",
        "המהפך החד ביותר. ביוונית הקלאסית ~doxa~ היא המראה החיצוני, הדעה – ואצל אפלטון, בדיוק מה שעומד מול הידיעה האמיתית. היוונית לקחה אפוא את המילה של *מה שנראה* כדי לתרגם את המילה של *מה שכבד*. את ה־{{kāvōd|kavod}} (<<כָּבוֹד>>) אפשר לראות, אבל קודם כול הוא משקל.",
        "最もはっきりした逆転です。古典ギリシア語で~doxa~は見かけ、意見です — プラトンにおいては、まさに真の知に対立するものです。つまりギリシア語は、*見えるもの*を表す語を取って、*重みのあるもの*を表す語を訳したのです。{{kāvōd|kavod}}（カーヴォーㇳ゙）は見ることもできますが、まず重みです。",
        "最鲜明的颠倒。在古典希腊语里，~doxa~ 是表象、意见——在柏拉图那里，恰恰是和真知相对的东西。于是希腊语拿*显现之物*的词，去译*有分量之物*的词。{{kāvōd|kavod}}（卡¯沃¯德） 可以被看见，但它首先是分量。",
    ]),
    // site
    ("Le récit ne raconte pas la fabrication de la matière. Il raconte la mise en ordre d'un sanctuaire.", [
        "The account does not tell of the manufacture of matter. It tells of the ordering of a sanctuary.",
        "El relato no cuenta la fabricación de la materia. Cuenta la puesta en orden de un santuario.",
        "Der Bericht erzählt nicht die Herstellung der Materie. Er erzählt die Ordnung eines Heiligtums.",
        "הסיפור אינו מספר על ייצור החומר. הוא מספר על סידורו של מקדש.",
        "物語は物質の製造を語っていません。聖所が秩序づけられていくことを語っています。",
        "这个故事讲的不是物质的制造。它讲的是一座圣所被安排妥当。",
    ]),
    // site
    ("Le réel ne fonctionne pas en substances", [
        "Reality does not work in substances",
        "Lo real no funciona en sustancias",
        "Das Wirkliche funktioniert nicht in Substanzen",
        "המציאות אינה פועלת בסובסטנציות",
        "現実は実体では動かない",
        "实在不是靠实体运作的",
    ]),
    // site
    ("Le second niveau du texte, celui qui explique un mot, passe AA à 4,62 et rate le plancher du site. C'est le texte qu'on lit **quand on ne comprend pas**, donc celui qui mérite le plus de marge. Il reste dû.", [
        "The second level of the text, the one that explains a word, passes AA at 4.62 and misses the site's floor. It is the text you read **when you do not understand**, so the one that deserves the most margin. It is still owed.",
        "El segundo nivel del texto, el que explica una palabra, pasa AA con 4,62 y no alcanza el umbral del sitio. Es el texto que se lee **cuando no se entiende**, y por tanto el que más margen merece. Sigue pendiente.",
        "Die zweite Textebene, die ein Wort erklärt, besteht AA mit 4,62 und verfehlt die Untergrenze der Website. Es ist der Text, den man liest, **wenn man nicht versteht**, also der, der den meisten Spielraum verdient. Er steht noch aus.",
        "הרמה השנייה של הטקסט, זו שמסבירה מילה, עוברת AA עם 4.62 ולא מגיעה לרף של האתר. זה הטקסט שקוראים **כשלא מבינים**, ולכן הוא זה שמגיע לו המרווח הגדול ביותר. זה עדיין חוב פתוח.",
        "語を説明するテキストの第2階層は、4.62でAAを満たしますが、サイトの下限には届きません。**わからないときに**読むテキストだからこそ、最も余裕が必要です。これはまだ未対応です。",
        "文本的第二层，即解释词义的那一层，以 4.62 通过 AA，却达不到本站的下限。这是**看不懂时**才读的文字，所以最该留足余量。这一项仍然欠着。",
    ]),
    // site
    ("Le serveur écrit des journaux techniques — adresse IP, page demandée, code de réponse — que l'hébergeur conserve un temps limité. C'est le minimum nécessaire pour qu'un serveur fonctionne et pour repérer un abus.", [
        "The server writes technical logs — IP address, requested page, response code — that the host keeps for a limited time. This is the minimum a server needs to run and to detect abuse.",
        "El servidor escribe registros técnicos — dirección IP, página solicitada, código de respuesta — que el proveedor de alojamiento conserva durante un tiempo limitado. Es lo mínimo necesario para que un servidor funcione y para detectar un abuso.",
        "Der Server schreibt technische Protokolle — IP-Adresse, aufgerufene Seite, Antwortcode —, die der Hoster eine begrenzte Zeit aufbewahrt. Das ist das Minimum, das ein Server zum Funktionieren und zum Erkennen von Missbrauch braucht.",
        "השרת כותב יומנים טכניים — כתובת IP, הדף המבוקש, קוד התגובה — שספק האירוח שומר לזמן מוגבל. זה המינימום הדרוש כדי ששרת יפעל וכדי לזהות שימוש לרעה.",
        "サーバーは技術的なログ（IPアドレス、要求されたページ、応答コード）を記録し、ホスティング事業者が一定期間保存します。これはサーバーを動かし、不正利用を見つけるために必要な最小限のものです。",
        "服务器会写入技术日志——IP 地址、请求的页面、响应代码——由托管服务商在有限时间内保存。这是服务器运行和发现滥用所需的最低限度。",
    ]),
    // app
    ("Le singulier", [
        "The singular",
        "El singular",
        "Der Singular",
        "צורת היחיד",
        "単数形",
        "单数",
    ]),
    // site
    ("Le site", [
        "The site",
        "El sitio",
        "Die Website",
        "האתר",
        "サイト",
        "网站",
    ]),
    // site
    ("Le site La Bible ONT dans une fenêtre de navigateur, une souris à côté.", [
        "The ONT Bible website in a browser window, with a mouse beside it.",
        "El sitio La Biblia ONT en una ventana de navegador, con un ratón al lado.",
        "Die Website ONT-Bibel in einem Browserfenster, daneben eine Maus.",
        "אתר התנ״ך ONT בחלון דפדפן, ועכבר לצידו.",
        "ブラウザのウィンドウに開いたONT聖書のサイトと、その横のマウス。",
        "浏览器窗口中的 ONT圣经网站，旁边有一只鼠标。",
    ]),
    // site
    ("Le site est rendu par le serveur : le texte entier arrive dans la page, sans JavaScript. Un lecteur d'écran, un navigateur en mode texte ou une connexion qui coupe trouvent le corpus.", [
        "The site is rendered by the server: the whole text arrives in the page, without JavaScript. A screen reader, a text-mode browser, or a connection that drops still finds the corpus.",
        "El sitio se renderiza en el servidor: el texto completo llega en la página, sin JavaScript. Un lector de pantalla, un navegador en modo texto o una conexión que se corta encuentran el corpus.",
        "Die Website wird vom Server gerendert: Der gesamte Text kommt in der Seite an, ohne JavaScript. Ein Screenreader, ein Textbrowser oder eine abbrechende Verbindung finden den Korpus.",
        "האתר מרונדר בשרת: הטקסט כולו מגיע בדף, בלי JavaScript. קורא מסך, דפדפן במצב טקסט או חיבור שמתנתק — כולם מוצאים את הקורפוס.",
        "サイトはサーバーでレンダリングされます。テキスト全体が、JavaScriptなしでページに届きます。スクリーンリーダーでも、テキストモードのブラウザでも、途切れがちな接続でも、コーパスにたどり着けます。",
        "本站由服务器渲染：全部文本都随页面送达，无需 JavaScript。屏幕阅读器、文本模式浏览器，或时断时续的网络连接，都能读到语料。",
    ]),
    // site
    ("Le site et l'application sont fournis sans garantie d'aucune sorte, expresse ou implicite. L'auteur n'est pas responsable d'une perte de données ni d'un dommage découlant de leur usage. Vos annotations vous appartiennent : gardez-en une copie si elles comptent.", [
        "The site and the app are provided without warranty of any kind, express or implied. The author is not liable for any data loss or damage arising from their use. Your annotations belong to you: keep a copy if they matter.",
        "El sitio y la aplicación se ofrecen sin garantía de ningún tipo, expresa o implícita. El autor no es responsable de ninguna pérdida de datos ni de ningún daño derivado de su uso. Sus anotaciones le pertenecen: guarde una copia si son importantes para usted.",
        "Website und App werden ohne jede ausdrückliche oder stillschweigende Gewährleistung bereitgestellt. Der Autor haftet nicht für Datenverlust oder Schäden, die aus ihrer Nutzung entstehen. Ihre Anmerkungen gehören Ihnen: Bewahren Sie eine Kopie auf, wenn sie Ihnen wichtig sind.",
        "האתר והאפליקציה מסופקים ללא אחריות מכל סוג שהוא, מפורשת או משתמעת. המחבר אינו אחראי לאובדן נתונים או לנזק הנובעים מהשימוש בהם. ההערות שלכם שייכות לכם: שמרו מהן עותק אם הן חשובות לכם.",
        "サイトとアプリは、明示・黙示を問わず、いかなる保証もなく提供されます。著者は、その利用によって生じたデータの消失や損害について責任を負いません。書き込みはあなたのものです。大切なものは控えを保存しておいてください。",
        "网站和应用不附带任何形式的明示或默示担保。作者不对因使用它们而导致的数据丢失或任何损害承担责任。您的批注属于您：如果它们重要，请自行保留一份副本。",
    ]),
    // site
    ("Le site et l'application sont fournis tels quels. Le code est public ; le texte de la traduction reste la propriété de son auteur.", [
        "The site and the app are provided as is. The code is public; the text of the translation remains the property of its author.",
        "El sitio y la aplicación se ofrecen tal cual. El código es público; el texto de la traducción sigue siendo propiedad de su autor.",
        "Website und App werden wie besehen bereitgestellt. Der Code ist öffentlich; der Text der Übersetzung bleibt Eigentum seines Autors.",
        "האתר והאפליקציה מסופקים כמות שהם. הקוד פומבי; נוסח התרגום נשאר קניינו של מחברו.",
        "サイトとアプリは現状のまま提供されます。コードは公開されていますが、翻訳本文は著者の所有物のままです。",
        "网站和应用按现状提供。代码公开；译文文本仍归作者所有。",
    ]),
    // site
    ("Le site ne vous suit pas", [
        "The site does not track you",
        "El sitio no le rastrea",
        "Die Website verfolgt Sie nicht",
        "האתר אינו עוקב אחריכם",
        "サイトはあなたを追跡しません",
        "网站不会追踪您",
    ]),
    // site
    ("Le site se donne un plancher de **6,4:1**, au-dessus des 4,5 d'AA. Sa peau par défaut le tient partout. Les trois autres viennent de l'application, et deux lignes ne le tiennent pas.", [
        "The site sets itself a floor of **6.4:1**, above AA's 4.5. Its default theme meets it everywhere. The other three come from the app, and two lines do not meet it.",
        "El sitio se fija un umbral de **6,4:1**, por encima del 4,5 de AA. Su tema por defecto lo cumple en todas partes. Los otros tres vienen de la aplicación, y dos líneas no lo cumplen.",
        "Die Website setzt sich eine Untergrenze von **6,4:1**, über den 4,5 von AA. Ihr Standarddesign hält sie überall ein. Die drei anderen stammen aus der App, und zwei Zeilen halten sie nicht ein.",
        "האתר מציב לעצמו רף של **6.4:1**, מעל ה־4.5 של AA. ערכת המראה ברירת המחדל שלו עומדת בו בכל מקום. שלוש האחרות מגיעות מהאפליקציה, ושתי שורות לא עומדות בו.",
        "サイトは**6.4:1**という下限を自らに課しています。AAの4.5を上回る値です。既定のスキンはどこでもこれを満たします。残る3つのスキンはアプリから来ており、2つの行がこれを満たしていません。",
        "本站给自己定了 **6.4:1** 的下限，高于 AA 的 4.5。默认外观处处达标。另外三种来自应用，其中有两行没有达标。",
    ]),
    // site
    ("Le son du feu", [
        "The sound of the fire",
        "El sonido del fuego",
        "Der Klang des Feuers",
        "קול האש",
        "火の音",
        "火的声音",
    ]),
    // site
    ("Le texte de la traduction reste en français : il n'existe pas encore dans une autre langue.", [
        "The text of the translation stays in French: it does not yet exist in another language.",
        "El texto de la traducción sigue en francés: todavía no existe en otro idioma.",
        "Der Text der Übersetzung bleibt auf Französisch: In einer anderen Sprache gibt es ihn noch nicht.",
        "טקסט התרגום נשאר בצרפתית: הוא עדיין אינו קיים בשפה אחרת.",
        "翻訳の本文はフランス語のままです。ほかの言語ではまだ存在しません。",
        "译文正文仍为法语：它还没有其他语言的版本。",
    ]),
    // site
    ("Le texte et le lexique", [
        "The text and the lexicon",
        "El texto y el léxico",
        "Text und Lexikon",
        "הטקסט והמילון",
        "本文と辞典",
        "经文与词典",
    ]),
    // site
    ("Le texte hébreu réduit systématiquement les divinités voisines à des instruments fonctionnels. Le soleil et la lune ne sont pas nommés — ce sont deux luminaires. Les dragons des eaux, divinités du chaos partout ailleurs, sont ici des vivants parmi d'autres, sans combat. Un lecteur moderne ne peut pas voir ces refus : ils sont signalés.", [
        "The Hebrew text systematically reduces the neighboring deities to functional instruments. The sun and the moon are not named — they are two lights. The sea dragons, deities of chaos everywhere else, are here living creatures among others, without combat. A modern reader cannot see these refusals: they are flagged.",
        "El texto hebreo reduce sistemáticamente las divinidades vecinas a instrumentos funcionales. El sol y la luna no son nombrados — son dos lumbreras. Los dragones de las aguas, divinidades del caos en todas partes, son aquí vivientes entre otros, sin combate. Un lector moderno no puede ver estos rechazos: se señalan.",
        "Der hebräische Text stuft die benachbarten Gottheiten systematisch zu funktionalen Werkzeugen herab. Sonne und Mond werden nicht genannt — es sind zwei Lichter. Die Drachen der Wasser, anderswo überall Gottheiten des Chaos, sind hier Lebewesen unter anderen, ohne Kampf. Ein moderner Leser kann diese Verweigerungen nicht sehen: Sie werden gekennzeichnet.",
        "הכתוב העברי מצמצם בשיטתיות את האלים של העמים השכנים לכלים שממלאים תפקיד. השמש והירח אינם נקראים בשמם – הם שני מאורות. התנינים של המים, אלי הכאוס בכל מקום אחר, הם כאן חיים בין חיים אחרים, בלי קרב. קורא מודרני אינו יכול לראות את הסירובים האלה: לכן הם מסומנים.",
        "ヘブライ語本文は、近隣の神々を一貫して機能的な道具にまで引き下げます。太陽と月は名指されません — 二つの光る物です。ほかのどこでも混沌の神である水の竜は、ここでは戦いもなく、生きものの一つにすぎません。現代の読み手にはこの拒否が見えません。だから示されるのです。",
        "希伯来文本有系统地把邻族的神祇降为功能性的工具。太阳和月亮没有被点名——它们是两个光体。在别处都是混沌之神的水中巨龙，在这里只是众活物之一，没有争战。现代读者看不出这些拒绝：所以要标出来。",
    ]),
    // site
    ("Le texte ne répond pas", [
        "The text is not responding",
        "El texto no responde",
        "Der Text antwortet nicht",
        "הטקסט אינו מגיב",
        "本文が応答していません",
        "文本没有响应",
    ]),
    // site
    ("Le texte nomme lui-même le geste", [
        "The text itself names the gesture",
        "El texto mismo nombra el gesto",
        "Der Text selbst benennt die Geste",
        "הכתוב עצמו מתאר את המהלך",
        "本文は自らその身ぶりを名指している",
        "文本自己点出了这个动作",
    ]),
    // site
    ("Le texte se corrige tout seul", [
        "The text corrects itself",
        "El texto se corrige solo",
        "Der Text korrigiert sich selbst",
        "הטקסט מתוקן מעצמו",
        "本文はひとりでに直る",
        "文本自己会更正",
    ]),
    // site
    ("Le verset du jour", [
        "The verse of the day",
        "El versículo del día",
        "Der Vers des Tages",
        "הפסוק היומי",
        "今日の一節",
        "每日经文",
    ]),
    // site
    ("Le verset du jour de La Bible ONT, et ce que l'assemblée des lecteurs portera.", [
        "ONT Bible's verse of the day, and what the assembly of readers will carry.",
        "El versículo del día de La Biblia ONT, y lo que llevará la asamblea de lectores.",
        "Der Vers des Tages der ONT-Bibel, und was die Versammlung der Lesenden tragen wird.",
        "פסוק היום של התנ״ך ONT, ומה שקהל הקוראים יישא.",
        "ONT聖書の今日の一節と、読者の集いがこれから担うもの。",
        "ONT圣经的每日经文，以及读者聚会将承载的内容。",
    ]),
    // site
    ("Le {{nèfèsh|nefesh}} est ce qui respire, désire et a faim. Il n'est pas dans le corps : il *est* le vivant. Or ~psukhē~ avait déjà été travaillé par Platon, chez qui elle se sépare du corps et lui survit. Les animaux ont un {{nèfèsh|nefesh}} dans le texte hébreu — ce qui devient inintelligible dès qu'on lit « âme ».", [
        "The {{nèfèsh|nefesh}} is what breathes, desires and hungers. It is not in the body: it *is* the living being. Now ~psukhē~ had already been worked over by Plato, for whom it separates from the body and survives it. Animals have a {{nèfèsh|nefesh}} in the Hebrew text — which becomes unintelligible as soon as one reads “soul.”",
        "El {{nèfèsh|nefesh}} es lo que respira, desea y tiene hambre. No está en el cuerpo: *es* el viviente. Ahora bien, ~psukhē~ ya había sido trabajada por Platón, en quien se separa del cuerpo y le sobrevive. Los animales tienen un {{nèfèsh|nefesh}} en el texto hebreo — lo que se vuelve ininteligible en cuanto se lee «alma».",
        "Der {{nèfèsh|nefesh}} ist das, was atmet, begehrt und Hunger hat. Er ist nicht im Körper: Er *ist* das Lebendige. Nun war ~psukhē~ schon von Platon bearbeitet worden, bei dem sie sich vom Körper trennt und ihn überlebt. Die Tiere haben im hebräischen Text einen {{nèfèsh|nefesh}} — was unverständlich wird, sobald man „Seele“ liest.",
        "ה־{{nèfèsh|nefesh}} (<<נֶפֶשׁ>>) היא מה שנושם, משתוקק ורעב. היא אינה בתוך הגוף: היא *עצמה* היצור החי. והנה ~psukhē~ כבר עובדה בידי אפלטון, שאצלו היא נפרדת מן הגוף ושורדת אחריו. בכתוב העברי יש {{nèfèsh|nefesh}} (<<נֶפֶשׁ>>) גם לבעלי החיים – וזה נעשה בלתי מובן ברגע ששומעים בה את הנפש של היום, החלק הרוחני שמנוגד לגוף.",
        "{{nèfèsh|nefesh}}（ネフェㇱ）は、息をし、望み、飢えるものです。体の中にあるのではありません。それが生きものそのもの*である*のです。ところが~psukhē~はすでにプラトンに鍛えられていて、彼のもとでは体から離れ、体より生き延びるものでした。ヘブライ語本文では動物も{{nèfèsh|nefesh}}（ネフェㇱ）を持っています — 「魂」と読んだとたんに、理解できなくなることです。",
        "{{nèfèsh|nefesh}}（聂斐什） 是那会呼吸、会渴望、会饿的。它不在身体里面：它*就是*活物。可是 ~psukhē~ 早已被柏拉图加工过，在他那里它和身体分离，并比身体活得久。在希伯来文本里，动物也有 {{nèfèsh|nefesh}}（聂斐什）——一读成“灵魂”，这就变得无法理解。",
    ]),
    // site
    ("Le {{nèfèsh|nefesh}} est commun. Les poissons, les oiseaux, les bêtes sont des {{nèfèsh|nefesh}} vivants, dans les mêmes termes que l'humain. Ce n'est donc pas là que passe la ligne.", [
        "The {{nèfèsh|nefesh}} is shared. Fish, birds, beasts are living {{nèfèsh|nefesh}}, in the same terms as the human. So that is not where the line runs.",
        "El {{nèfèsh|nefesh}} es común. Los peces, las aves, las bestias son {{nèfèsh|nefesh}} vivientes, en los mismos términos que el humano. No es, pues, ahí por donde pasa la línea.",
        "Der {{nèfèsh|nefesh}} ist gemeinsam. Die Fische, die Vögel, die Tiere sind lebendige {{nèfèsh|nefesh}}, in denselben Worten wie der Mensch. Dort verläuft die Linie also nicht.",
        "ה־{{nèfèsh|nefesh}} (<<נֶפֶשׁ>>) משותפת לכול. הדגים, העופות, הבהמות הם {{nèfèsh|nefesh}} (<<נֶפֶשׁ>>) חיה, באותן מילים כמו האדם. לא שם עובר הקו.",
        "{{nèfèsh|nefesh}}（ネフェㇱ）は共通です。魚も鳥も獣も、人と同じ言葉で、生きている{{nèfèsh|nefesh}}（ネフェㇱ）です。だから線が引かれるのはそこではありません。",
        "{{nèfèsh|nefesh}}（聂斐什） 是共有的。鱼、鸟、走兽都是活的 {{nèfèsh|nefesh}}（聂斐什），用词和人一样。所以界线不在这里。",
    ]),
    // app
    ("Lecture", [
        "Reading",
        "Lectura",
        "Lesen",
        "קריאה",
        "読書",
        "阅读",
    ]),
    // site
    ("Les autres pages utiles : l'[assistance](/fr/support) pour signaler une faute dans le texte, et la [politique de confidentialité](/fr/privacy) pour ce que l'application fait de vos données.", [
        "The other useful pages: [support](/fr/support) to report an error in the text, and the [privacy policy](/fr/privacy) for what the app does with your data.",
        "Las demás páginas útiles: la [asistencia](/fr/support) para señalar un error en el texto, y la [política de privacidad](/fr/privacy) para saber qué hace la aplicación con sus datos.",
        "Die anderen nützlichen Seiten: der [Support](/fr/support), um einen Fehler im Text zu melden, und die [Datenschutzerklärung](/fr/privacy) dazu, was die App mit Ihren Daten macht.",
        "דפים שימושיים נוספים: [התמיכה](/fr/support) כדי לדווח על טעות בטקסט, ו[מדיניות הפרטיות](/fr/privacy) כדי לדעת מה האפליקציה עושה בנתונים שלכם.",
        "そのほかの役立つページ：本文の誤りを報告するには[サポート](/fr/support)を、アプリによるデータの扱いについては[プライバシーポリシー](/fr/privacy)をご覧ください。",
        "其他有用的页面：[支持](/fr/support)，用于报告文本中的错误；[隐私政策](/fr/privacy)，说明应用如何处理您的数据。",
    ]),
    // site
    ("Les caractères employés — EB Garamond, Jost, Literata, Spectral, Source Serif, Newsreader, et pour l'hébreu Ezra SIL, Cardo, Frank Ruhl Libre, David Libre, Libertinus Serif, Bellefair, Noto Sans Hebrew, Arimo, Alef, et pour le slavon Monomakh — sont diffusés sous [SIL Open Font License](https://openfontlicense.org). Leur texte de licence accompagne les fichiers, comme cette licence l'exige.", [
        "The typefaces used — EB Garamond, Jost, Literata, Spectral, Source Serif, Newsreader, and for Hebrew Ezra SIL, Cardo, Frank Ruhl Libre, David Libre, Libertinus Serif, Bellefair, Noto Sans Hebrew, Arimo, Alef, and for Church Slavonic Monomakh — are distributed under the [SIL Open Font License](https://openfontlicense.org). Their license text accompanies the files, as that license requires.",
        "Los tipos de letra utilizados — EB Garamond, Jost, Literata, Spectral, Source Serif, Newsreader, y para el hebreo Ezra SIL, Cardo, Frank Ruhl Libre, David Libre, Libertinus Serif, Bellefair, Noto Sans Hebrew, Arimo, Alef, y para el eslavo eclesiástico Monomakh — se distribuyen bajo la [SIL Open Font License](https://openfontlicense.org). El texto de su licencia acompaña a los archivos, como exige esa licencia.",
        "Die verwendeten Schriften — EB Garamond, Jost, Literata, Spectral, Source Serif, Newsreader und für das Hebräische Ezra SIL, Cardo, Frank Ruhl Libre, David Libre, Libertinus Serif, Bellefair, Noto Sans Hebrew, Arimo, Alef sowie für das Kirchenslawische Monomakh — stehen unter der [SIL Open Font License](https://openfontlicense.org). Ihr Lizenztext liegt den Dateien bei, wie es diese Lizenz verlangt.",
        "הגופנים שבשימוש — EB Garamond, Jost, Literata, Spectral, Source Serif, Newsreader, ולעברית Ezra SIL, Cardo, Frank Ruhl Libre, David Libre, Libertinus Serif, Bellefair, Noto Sans Hebrew, Arimo, Alef, ולסלאבית כנסייתית Monomakh — מופצים תחת [SIL Open Font License](https://openfontlicense.org). נוסח הרישיון שלהם מצורף לקבצים, כפי שהרישיון דורש.",
        "使用している書体（EB Garamond、Jost、Literata、Spectral、Source Serif、Newsreader、ヘブライ語用のEzra SIL、Cardo、Frank Ruhl Libre、David Libre、Libertinus Serif、Bellefair、Noto Sans Hebrew、Arimo、Alef、教会スラヴ語用のMonomakh）は、[SIL Open Font License](https://openfontlicense.org)のもとで配布されています。このライセンスの定めに従い、ライセンス文をフォントファイルに添付しています。",
        "所用字体——EB Garamond、Jost、Literata、Spectral、Source Serif、Newsreader，以及希伯来文字体 Ezra SIL、Cardo、Frank Ruhl Libre、David Libre、Libertinus Serif、Bellefair、Noto Sans Hebrew、Arimo、Alef，以及教会斯拉夫语字体 Monomakh——均依 [SIL Open Font License](https://openfontlicense.org) 发布。按该许可证的要求，许可证文本随字体文件一同提供。",
    ]),
    // site
    ("Les changements", [
        "Changes",
        "Los cambios",
        "Änderungen",
        "שינויים",
        "変更について",
        "变更",
    ]),
    // site
    ("Les cinq couleurs de surlignage ont désormais chacune une **forme** — rond, carré, triangle, losange, hexagone — dans le sélecteur et dans la liste des surlignages. Une information portée par la seule couleur n'est pas portée pour tout le monde.", [
        "The five highlight colors now each have a **shape** — circle, square, triangle, diamond, hexagon — in the picker and in the list of highlights. Information carried by color alone is not carried for everyone.",
        "Los cinco colores de resaltado tienen ahora cada uno una **forma** — círculo, cuadrado, triángulo, rombo, hexágono — en el selector y en la lista de resaltados. Una información transmitida solo por el color no llega a todo el mundo.",
        "Die fünf Markierungsfarben haben jetzt jeweils eine **Form** — Kreis, Quadrat, Dreieck, Raute, Sechseck — in der Auswahl und in der Liste der Markierungen. Eine Information, die nur die Farbe trägt, erreicht nicht alle.",
        "לכל אחד מחמשת צבעי ההדגשה יש עכשיו **צורה** — עיגול, ריבוע, משולש, מעוין, משושה — בבורר וברשימת ההדגשות. מידע שמועבר בצבע בלבד לא מגיע לכולם.",
        "5色のハイライトには、それぞれ**形**がつきました。丸、四角、三角、ひし形、六角形で、選択画面にもハイライトの一覧にも表示されます。色だけで伝える情報は、すべての人には伝わりません。",
        "五种高亮颜色现在各有一个**形状**——圆形、方形、三角形、菱形、六边形——显示在选择器和高亮列表中。只靠颜色传达的信息，并不能传达给每一个人。",
    ]),
    // site
    ("Les cinq sons que le français n'a pas, et comment lire ḥokhmah, malʾakh ou Chanokh sans se tromper.", [
        "The five sounds French lacks, and how to read ḥokhmah, malʾakh or Chanokh without stumbling.",
        "Los cinco sonidos que el francés no tiene, y cómo leer ḥokhmah, malʾakh o Chanokh sin equivocarse.",
        "Die fünf Laute, die das Französische nicht hat, und wie man ḥokhmah, malʾakh oder Chanokh richtig liest.",
        "חמשת הצלילים שאין בצרפתית, ואיך לקרוא ḥokhmah, malʾakh או Chanokh בלי לטעות.",
        "フランス語にない五つの音と、ḥokhmah、malʾakh、Chanokh を正しく読む方法。",
        "法语没有的五个音，以及如何准确读出 ḥokhmah、malʾakh 或 Chanokh。",
    ]),
    // site
    ("Les conciles parlent en substance", [
        "The councils speak in substance",
        "Los concilios hablan en sustancia",
        "Die Konzilien sprechen in Substanz",
        "ועידות הכנסייה מדברות בשפת הסובסטנציה",
        "公会議は実体で語る",
        "大公会议用实体说话",
    ]),
    // site
    ("Les deux écarts du site, et leurs chiffres", [
        "The site's two gaps, and their figures",
        "Las dos carencias del sitio y sus cifras",
        "Die zwei Lücken der Website und ihre Zahlen",
        "שני הפערים של האתר, והמספרים שלהם",
        "サイトの2つの不足と、その数値",
        "本站的两处差距及其数据",
    ]),
    // site
    ("Les envois aux personnes qui essaient l'application avant sa sortie.", [
        "What was sent to the people who try the app before its release.",
        "Los envíos a las personas que prueban la aplicación antes de su publicación.",
        "Was an die Menschen ging, die die App vor der Veröffentlichung ausprobieren.",
        "מה שנשלח לאנשים שמנסים את האפליקציה לפני שחרורה.",
        "公開前にアプリを試す方々へ配信した内容です。",
        "发给在正式发布前试用应用的人的版本。",
    ]),
    // site
    ("Les espacements se mettent à l'échelle avec le curseur du système, pas seulement les lettres : vingt-et-un emplacements du code lient leur mesure au corps du texte. Sans ça, un texte agrandi se tasse dans une boîte restée petite.", [
        "Spacing scales with the system slider, not just the letters: twenty-one places in the code tie their measurement to the body text. Without that, enlarged text crowds into a box that stayed small.",
        "Los espaciados se escalan con el control deslizante del sistema, no solo las letras: veintiún lugares del código vinculan su medida al cuerpo del texto. Sin eso, un texto agrandado se apretuja en una caja que se quedó pequeña.",
        "Die Abstände skalieren mit dem Systemregler, nicht nur die Buchstaben: Einundzwanzig Stellen im Code binden ihr Maß an den Fließtext. Ohne das drängt sich vergrößerter Text in einer Box, die klein geblieben ist.",
        "גם המרווחים משתנים לפי המחוון של המערכת, לא רק האותיות: עשרים ואחד מקומות בקוד קושרים את המידה שלהם לגודל גוף הטקסט. בלי זה, טקסט מוגדל נדחס בתוך תיבה שנשארה קטנה.",
        "システムのスライダーに合わせて拡大されるのは、文字だけではありません。余白も拡大されます。コード内の21か所で、寸法が本文の文字サイズに連動しています。そうしなければ、大きくした文字が小さいままの枠に詰め込まれてしまいます。",
        "随系统滑块缩放的不只是字母，间距也一样：代码中有二十一处把尺寸与正文字号绑定。不这样做，放大的文字就会挤在一个仍然很小的框里。",
    ]),
    // site
    ("Les fontes", [
        "Fonts",
        "Las fuentes",
        "Schriften",
        "הגופנים",
        "フォント",
        "字体",
    ]),
    // site
    ("Les intraduisibles", [
        "The untranslatables",
        "Los intraducibles",
        "Das Unübersetzbare",
        "הבלתי־מתורגמים",
        "翻訳不能語",
        "不可译词",
    ]),
    // site
    ("Les intraduisibles en or, les gloses qui éclairent, la translittération et l'hébreu — chacun se coupe d'un geste, si l'on veut le texte nu.", [
        "The untranslatables in gold, the glosses that shed light, the transliteration and the Hebrew — each can be switched off with one gesture, if you want the bare text.",
        "Los intraducibles en oro, las glosas que aclaran, la transliteración y el hebreo — cada uno se quita con un gesto, si se quiere el texto desnudo.",
        "Die Unübersetzbaren in Gold, die erhellenden Glossen, die Transliteration und das Hebräische — jedes lässt sich mit einer Geste ausblenden, wenn man den bloßen Text will.",
        "המילים שאינן ניתנות לתרגום בזהב, הביאורים המאירים, התעתיק והעברית – כל אחד מהם נכבה בתנועה אחת, למי שרוצה את הטקסט החשוף.",
        "金色の訳せない語、光を当てる注、翻字とヘブライ語 — どれも一つの操作で消せます。素の本文が読みたければ。",
        "金色的不可译词、带来光照的注释、转写和希伯来文——每一项都能一键关掉，如果你想要裸文本。",
    ]),
    // site
    ("Les limites", [
        "The limits",
        "Los límites",
        "Die Grenzen",
        "הגבולות",
        "境界",
        "界限",
    ]),
    // site
    ("Les mises à jour de l'application et du texte", [
        "App and text updates",
        "Novedades de la app y del texto",
        "Updates zu App und Text",
        "עדכוני האפליקציה והטקסט",
        "アプリと本文の更新情報",
        "应用与经文更新",
    ]),
    // site
    ("Les mots et les noms propres de La Bible ONT, en hébreu, en araméen et en grec — ce qu'ils portent, et où le texte les emploie.", [
        "The words and proper names of La Bible ONT, in Hebrew, Aramaic and Greek — what they carry, and where the text uses them.",
        "Las palabras y los nombres propios de La Bible ONT, en hebreo, arameo y griego: lo que llevan en sí y dónde los emplea el texto.",
        "Die Wörter und Eigennamen von La Bible ONT, auf Hebräisch, Aramäisch und Griechisch – was sie tragen und wo der Text sie verwendet.",
        "המילים והשמות הפרטיים של La Bible ONT, בעברית, בארמית וביוונית — מה הם נושאים, והיכן הטקסט משתמש בהם.",
        "La Bible ONTの語と固有名詞を、ヘブライ語・アラム語・ギリシア語で収録。それぞれの語が何を担い、本文のどこで使われているかを示します。",
        "La Bible ONT 的词语与专有名词，涵盖希伯来语、亚兰语和希腊语——它们承载着什么，经文又在哪里使用它们。",
    ]),
    // site
    ("Les quatre peaux de l'application, à l'identique. Mystique est née ici — c'est la nuit d'aubergine du site — et elle a été portée sur le téléphone ; les trois autres font le chemin inverse.", [
        "The app's four skins, identical. Mystique was born here, the site's aubergine night, and was carried over to the phone; the other three make the opposite journey.",
        "Los cuatro aspectos de la aplicación, idénticos. Mystique nació aquí, la noche de berenjena del sitio, y se llevó al teléfono; los otros tres hacen el camino inverso.",
        "Die vier Oberflächen der App, unverändert. Mystique ist hier entstanden, die auberginefarbene Nacht der Website, und wurde aufs Telefon übertragen; die drei anderen gehen den umgekehrten Weg.",
        "ארבעת המראות של האפליקציה, זהים. מיסטיק נולדה כאן, ליל החציל של האתר, והועברה לטלפון; שלושת האחרים עושים את הדרך ההפוכה.",
        "アプリの四つの外観を、そのままに。ミスティークはここで生まれたサイトの茄子色の夜で、のちに電話へ移されました。他の三つは逆の道をたどっています。",
        "应用的四种外观，原样呈现。Mystique 诞生于此，是网站的茄紫之夜，后来被搬到手机上；其余三种则走了相反的路。",
    ]),
    // site
    ("Les rapports d'erreur", [
        "Error reports",
        "Los informes de errores",
        "Fehlerberichte",
        "דוחות שגיאה",
        "エラーレポート",
        "错误报告",
    ]),
    // site
    ("Les réglages s'ouvrent aussi par le bouton « aA » d'un chapitre, au moment où l'on décide d'éteindre une glose.", [
        "The settings also open from a chapter's “aA” button, at the moment you decide to turn off a gloss.",
        "Los ajustes también se abren con el botón «aA» de un capítulo, en el momento en que uno decide apagar una glosa.",
        "Die Einstellungen öffnen sich auch über die Taste „aA“ eines Kapitels, in dem Moment, in dem man eine Glosse ausblenden will.",
        "ההגדרות נפתחות גם מכפתור ״aA״ של פרק, ברגע שמחליטים לכבות ביאור.",
        "設定は各章の「aA」ボタンからも開けます。注解を消したいと思ったその場で。",
        "设置也可以从章节的「aA」按钮打开，就在你决定关闭某条注解的时候。",
    ]),
    // site
    ("Les six familles sont embarquées avec le site, en trois coupes chacune — l'italique de la translittération est dessinée, jamais penchée à la main. Georgia vient de votre appareil.", [
        "The six families ship with the site, in three cuts each: the italic of the transliteration is drawn, never slanted by hand. Georgia comes from your device.",
        "Las seis familias vienen con el sitio, en tres cortes cada una: la cursiva de la transliteración está dibujada, nunca inclinada a mano. Georgia viene de su dispositivo.",
        "Die sechs Familien kommen mit der Website, in je drei Schnitten: Die Kursive der Transliteration ist gezeichnet, nie von Hand schräggestellt. Georgia stammt von Ihrem Gerät.",
        "שש המשפחות מגיעות עם האתר, בשלושה חיתוכים כל אחת: הנטוי של התעתיק משורטט, לעולם אינו מוטה ביד. ג׳ורג׳יה באה מהמכשיר שלך.",
        "六つの書体ファミリーはサイトに同梱され、それぞれ三つのウェイトを持ちます。翻字のイタリックは描かれたもので、機械的に傾けたものではありません。Georgia はお使いの端末のものです。",
        "六个字体家族随网站一同提供，每个各有三种字重：转写所用的斜体是专门绘制的，从不由机器硬性倾斜。Georgia 来自您的设备。",
    ]),
    // app
    ("Les sons que le français n'a pas", [
        "The sounds to learn one by one",
        "Los sonidos que hay que aprender uno por uno",
        "Die Laute, die du üben musst",
        "הצלילים שהדיבור שלנו איבד",
        "カナでは書けない音",
        "普通话里没有的音",
    ]),
    // site
    ("Les textes de la ==Bəřīth Ḥădāshāh== — ce que la tradition latine a nommé le Nouveau Testament — sont transmis en grec et citent l'Écriture dans sa version grecque. Le vocabulaire d'Alexandrie entre ainsi dans le texte sacré lui-même : ~ψυχή~, ~νόμος~, ~δικαιοσύνη~. Ce que les auteurs veulent dire reste hébreu. Les mots dont ils disposent, non.", [
        "The texts of the ==Bəřīth Ḥădāshāh== — what the Latin tradition named the New Testament — are transmitted in Greek and quote Scripture in its Greek version. The vocabulary of Alexandria thus enters the sacred text itself: ~ψυχή~, ~νόμος~, ~δικαιοσύνη~. What the authors mean remains Hebrew. The words at their disposal do not.",
        "Los textos de la ==Bəřīth Ḥădāshāh== — lo que la tradición latina llamó el Nuevo Testamento — se transmiten en griego y citan la Escritura en su versión griega. El vocabulario de Alejandría entra así en el propio texto sagrado: ~ψυχή~, ~νόμος~, ~δικαιοσύνη~. Lo que los autores quieren decir sigue siendo hebreo. Las palabras de que disponen, no.",
        "Die Texte der ==Bəřīth Ḥădāshāh== — dessen, was die lateinische Tradition das Neue Testament genannt hat — werden auf Griechisch überliefert und zitieren die Schrift in ihrer griechischen Fassung. Der Wortschatz Alexandrias dringt so in den heiligen Text selbst ein: ~ψυχή~, ~νόμος~, ~δικαιοσύνη~. Was die Autoren sagen wollen, bleibt hebräisch. Die Wörter, über die sie verfügen, nicht.",
        "כתבי ה־==ברית חדשה== – מה שהמסורת הלטינית קראה לו Novum Testamentum – נמסרים ביוונית ומצטטים את הכתובים בנוסחם היווני. אוצר המילים של אלכסנדריה נכנס כך אל הכתוב המקודש עצמו: ~ψυχή~, ~νόμος~, ~δικαιοσύνη~. מה שהמחברים רוצים לומר נשאר עברי. המילים שעומדות לרשותם – לא.",
        "==Bəřīth Ḥădāshāh==（ベ˘リーㇲ゚・ʿハ˘ダーシャー）の本文 — ラテンの伝統が新約聖書と名づけたもの — はギリシア語で伝えられ、聖書をそのギリシア語版で引用します。こうしてアレクサンドリアの語彙が、聖なる本文そのものに入ります：~ψυχή~、~νόμος~、~δικαιοσύνη~。書き手たちが言おうとしていることはヘブライのままです。彼らが手にしている語は、そうではありません。",
        "==Bəřīth Ḥădāshāh==（伯哩¯思·海˘达¯沙¯°） 的各卷——拉丁传统称为新约的——以希腊语流传，并按希腊语版本引用圣经。亚历山大的词汇就这样进入了神圣文本本身：~ψυχή~、~νόμος~、~δικαιοσύνη~。作者们想说的仍是希伯来的。他们手头的词，却不是了。",
    ]),
    // site
    ("Les traducteurs modernes reviennent à l'hébreu, sérieusement et honnêtement. Mais ils écrivent dans une langue dont les mots religieux ont été forgés par mille ans de latin d'église. « Âme », « péché », « justice », « éternité », « enfer », « ange », « prêtre », « bénir » : chacun arrive déjà décidé. Le traducteur choisit le mot juste dans une langue dont les mots ne sont plus justes.", [
        "Modern translators return to the Hebrew, seriously and honestly. But they write in a language whose religious words were forged by a thousand years of church Latin. “Soul,” “sin,” “righteousness,” “everlasting,” “hell,” “angel,” “priest,” “bless”: each arrives already decided. The translator chooses the right word in a language whose words are no longer right.",
        "Los traductores modernos vuelven al hebreo, con seriedad y honradez. Pero escriben en una lengua cuyas palabras religiosas fueron forjadas por mil años de latín de iglesia. «Alma», «pecado», «justicia», «eterno», «infierno», «ángel», «sacerdote», «bendecir»: cada una llega ya decidida. El traductor elige la palabra justa en una lengua cuyas palabras ya no son justas.",
        "Die modernen Übersetzer kehren zum Hebräischen zurück, ernsthaft und redlich. Aber sie schreiben in einer Sprache, deren religiöse Wörter von tausend Jahren Kirchenlatein geschmiedet wurden. „Seele“, „Sünde“, „Gerechtigkeit“, „Ewigkeit“, „Hölle“, „Engel“, „Priester“, „segnen“: Jedes kommt schon entschieden an. Der Übersetzer wählt das richtige Wort in einer Sprache, deren Wörter nicht mehr richtig sind.",
        "המתרגמים המודרניים לצרפתית חוזרים אל העברית, ברצינות וביושר. אבל הם כותבים בשפה שמילותיה הדתיות נוצקו באלף שנים של לטינית כנסייתית. המילים שהצרפתית אומרת לנפש, לחטא, לצדק, לנצח, לגיהינום, למלאך, לכוהן ולברכה – כל אחת מהן מגיעה כבר מוכרעת. המתרגם בוחר את המילה הנכונה בשפה שמילותיה כבר אינן נכונות.",
        "現代の翻訳者たちはヘブライ語に立ち返ります。真剣に、誠実に。けれども彼らが書く言語では、宗教の語は西洋の宣教を通って届いたもので、千年にわたる教会ラテン語が決めた意味を運んでいます。「魂」「罪」「義」「永遠」「陰府」「天使」「祭司」「祝福」：どの語も、すでに決まった形で届きます。訳す人は正しい語を選びます。その語がもう正しくない言語の中で。",
        "现代译者回到希伯来文，认真而诚实。但他们写作所用的语言里，宗教词语是经由西方传教来到的，带着一千年教会拉丁语所定下的意思。“灵魂”“罪”“义”“永远”“阴间”“天使”“祭司”“祝福”：每一个到来时都已经定了型。译者在一种词语已不再准确的语言里，挑选准确的词。",
    ]),
    // site
    ("Les transitions entre les pages", [
        "The transitions between pages",
        "Las transiciones entre páginas",
        "Die Übergänge zwischen den Seiten",
        "המעברים בין הדפים",
        "ページ間の移動",
        "页面之间的过渡",
    ]),
    // site
    ("Les versions que tout le monde peut installer.", [
        "The versions anyone can install.",
        "Las versiones que cualquiera puede instalar.",
        "Die Versionen, die alle installieren können.",
        "הגרסאות שכל אחד יכול להתקין.",
        "誰でもインストールできるバージョンです。",
        "所有人都可以安装的版本。",
    ]),
    // site
    ("Les {0} intraduisibles, avec leur champ complet", [
        "The {0} untranslatables, each with its full field",
        "Los {0} intraducibles, con su campo completo",
        "Die {0} unübersetzbaren Wörter, mit ihrem ganzen Feld",
        "{0} המילים הבלתי־מתורגמות, עם השדה המלא שלהן",
        "{0}の翻訳不能語、その場のすべてとともに",
        "{0}个不可译词，连同它们完整的语义场",
    ]),
    // site
    ("Les ḥuqqot de La Bible ONT — les régularités de l'ontologie hébraïque, énoncées comme des nécessités.", [
        "The ḥuqqot of ONT Bible — the regularities of Hebrew ontology, stated as necessities.",
        "Los ḥuqqot de La Biblia ONT — las regularidades de la ontología hebrea, enunciadas como necesidades.",
        "Die ḥuqqot der ONT-Bibel — die Gesetzmäßigkeiten der hebräischen Ontologie, als Notwendigkeiten ausgesprochen.",
        "החקות של התנ״ך ONT — הסדירויות של האונטולוגיה העברית, מנוסחות כהכרח.",
        "ONT聖書のフッコート——ヘブライ的存在論の規則性を、必然として言い表したもの。",
        "ONT圣经的 ḥuqqot——希伯来本体论的规律，以必然的形式陈述。",
    ]),
    // app
    ("Les ḥuqqot sont écrites et attendent leur validation. Elles paraîtront ici une à une, dès qu'elles seront arrêtées.", [
        "The ḥuqqot are written and awaiting validation. They will appear here one by one, as soon as they are settled.",
        "Las ḥuqqot están escritas y esperan su validación. Aparecerán aquí una a una, en cuanto queden fijadas.",
        "Die Ḥuqqot sind geschrieben und warten auf ihre Freigabe. Sie erscheinen hier eine nach der anderen, sobald sie feststehen.",
        "החקות כתובות וממתינות לאישור. הן יתפרסמו כאן אחת אחת, ברגע שייקבעו.",
        "フッコートは書き上げられ、確認を待っています。確定したものから、ここに一つずつ公開されます。",
        "胡科特已经写成，正在等待审定。一经确定，便会逐条在此发布。",
    ]),
    // app
    ("Lexique", [
        "Lexicon",
        "Léxico",
        "Lexikon",
        "מילון",
        "辞典",
        "词典",
    ]),
    // site
    ("Lexique hébreu, araméen et grec", [
        "Hebrew, Aramaic and Greek lexicon",
        "Léxico hebreo, arameo y griego",
        "Hebräisch-aramäisch-griechisches Lexikon",
        "לקסיקון עברי, ארמי ויווני",
        "ヘブライ語・アラム語・ギリシア語の語彙",
        "希伯来语、亚兰语和希腊语词汇",
    ]),
    // site
    ("Lire", [
        "Read",
        "Leer",
        "Lesen",
        "קריאה",
        "読む",
        "阅读",
    ]),
    // site
    ("Lire le corpus hébreu et araméen", [
        "Read the Hebrew and Aramaic corpus",
        "Leer el corpus hebreo y arameo",
        "Das hebräische und aramäische Korpus lesen",
        "לקרוא את הקורפוס העברי והארמי",
        "ヘブライ語・アラム語のコーパスを読む",
        "阅读希伯来文与亚兰文语料",
    ]),
    // app
    ("Livre introuvable", [
        "Book not found",
        "Libro no encontrado",
        "Buch nicht gefunden",
        "הספר לא נמצא",
        "書が見つかりません",
        "未找到此书",
    ]),
    // site
    ("Livres rédigés", [
        "Books written",
        "Libros redactados",
        "Verfasste Bücher",
        "ספרים שנכתבו",
        "書き上げた書",
        "已撰写的书卷",
    ]),
    // site
    ("Louis Segond, 1910 — domaine public", [
        "King James Version, 1611 — public domain",
        "Reina-Valera, 1909 — dominio público",
        "Lutherbibel, 1912 — gemeinfrei",
        "נוסח המסורה",
        "口語訳、1955年",
        "和合本，1919年",
    ]),
    // site
    ("L’installer", [
        "Install it",
        "Instálela",
        "Installieren",
        "להתקין",
        "インストール",
        "去安装",
    ]),
    // site
    ("Maintenir pour défiler", [
        "Hold to scroll",
        "Mantén pulsado para desplazar",
        "Gedrückt halten zum Scrollen",
        "החזיקו לגלילה",
        "長押しでスクロール",
        "按住以滚动",
    ]),
    // site
    ("Mais le voile posé sur le verset lui-même reste une teinte seule : cinq surlignages dans un même chapitre ne se séparent pas encore à la lecture. La catégorie n'est donc pas déclarée.", [
        "But the tint laid over the verse itself is still color alone: five highlights in the same chapter cannot yet be told apart while reading. So the category is not declared.",
        "Pero el velo sobre el propio versículo sigue siendo solo un tono: cinco resaltados en un mismo capítulo todavía no se distinguen al leer. Por eso la categoría no está declarada.",
        "Doch der Schleier über dem Vers selbst bleibt reiner Farbton: Fünf Markierungen im selben Kapitel lassen sich beim Lesen noch nicht unterscheiden. Die Kategorie ist daher nicht deklariert.",
        "אבל הגוון שמונח על הפסוק עצמו הוא עדיין צבע בלבד: חמש הדגשות באותו פרק עוד לא נבדלות זו מזו בזמן הקריאה. לכן הקטגוריה לא מוצהרת.",
        "ただし、聖句そのものに重ねる色は、まだ色だけです。同じ章にある5つのハイライトは、読んでいるときにまだ見分けられません。そのため、このカテゴリは申告していません。",
        "但覆盖在语料本身上的底色仍然只有颜色：同一章里的五处高亮，阅读时还分辨不出来。因此该类别没有申报。",
    ]),
    // site
    ("Mais traduire, c'est choisir. Et chaque mot grec disponible arrivait déjà chargé de la philosophie qui l'avait travaillé. On n'a pas transporté un sens dans un contenant vide — on l'a versé dans un récipient qui avait sa forme.", [
        "But to translate is to choose. And every available Greek word already arrived loaded with the philosophy that had worked it. A meaning was not carried into an empty container — it was poured into a vessel that had its own shape.",
        "Pero traducir es elegir. Y cada palabra griega disponible llegaba ya cargada de la filosofía que la había trabajado. No se transportó un sentido en un recipiente vacío — se vertió en un recipiente que tenía su forma.",
        "Aber übersetzen heißt wählen. Und jedes verfügbare griechische Wort kam schon beladen mit der Philosophie an, die es bearbeitet hatte. Man hat nicht eine Bedeutung in einen leeren Behälter getragen — man hat sie in ein Gefäß gegossen, das seine eigene Form hatte.",
        "אבל לתרגם פירושו לבחור. וכל מילה יוונית שעמדה לרשות המתרגמים הגיעה כבר טעונה בפילוסופיה שעיבדה אותה. לא העבירו משמעות אל מיכל ריק – יצקו אותה אל כלי שהייתה לו צורה משלו.",
        "けれども、訳すことは選ぶことです。そして手に入るギリシア語の一語一語が、それを鍛えてきた哲学をすでに背負って届いたのです。意味を空の容器に運んだのではありません — それ自身の形を持つ器に注いだのです。",
        "但翻译就是选择。而每一个可用的希腊词，到来时都已经装满了打磨过它的哲学。人们不是把一个意义搬进一个空容器——而是倒进了一个本身有形状的器皿。",
    ]),
    // site
    ("Mentions et code source", [
        "Notices and source code",
        "Avisos y código fuente",
        "Hinweise und Quellcode",
        "הודעות וקוד מקור",
        "表記とソースコード",
        "声明与源代码",
    ]),
    // site
    ("Menu", [
        "Menu",
        "Menú",
        "Menü",
        "תפריט",
        "メニュー",
        "菜单",
    ]),
    // site
    ("Menu à droite", [
        "Menu on the right",
        "Menú a la derecha",
        "Menü rechts",
        "תפריט בצד ימין",
        "メニューを右へ",
        "菜单移到右侧",
    ]),
    // site
    ("Menu à gauche", [
        "Menu on the left",
        "Menú a la izquierda",
        "Menü links",
        "תפריט בצד שמאל",
        "メニューを左へ",
        "菜单移到左侧",
    ]),
    // site
    ("Mises à jour", [
        "Updates",
        "Actualizaciones",
        "Updates",
        "עדכונים",
        "アップデート",
        "更新",
    ]),
    // app
    ("Modifie votre profil", [
        "Edits your profile",
        "Edita su perfil",
        "Bearbeitet Ihr Profil",
        "עריכת הפרופיל",
        "プロフィールを編集します",
        "编辑您的个人资料",
    ]),
    // app
    ("Mot araméen", [
        "Aramaic word",
        "Palabra aramea",
        "Aramäisches Wort",
        "מילה ארמית",
        "アラム語の単語",
        "亚兰文词语",
    ]),
    // app
    ("Mot et verbe araméen", [
        "Aramaic word and verb",
        "Palabra y verbo arameos",
        "Aramäisches Wort und Verb",
        "מילה ופועל בארמית",
        "アラム語の単語・動詞",
        "亚兰文词语兼动词",
    ]),
    // app
    ("Mot et verbe grec", [
        "Greek word and verb",
        "Palabra y verbo griegos",
        "Griechisches Wort und Verb",
        "מילה ופועל ביוונית",
        "ギリシア語の単語・動詞",
        "希腊文词语兼动词",
    ]),
    // app
    ("Mot et verbe hébreu", [
        "Hebrew word and verb",
        "Palabra y verbo hebreos",
        "Hebräisches Wort und Verb",
        "מילה ופועל בעברית",
        "ヘブライ語の単語・動詞",
        "希伯来文词语兼动词",
    ]),
    // app
    ("Mot grec", [
        "Greek word",
        "Palabra griega",
        "Griechisches Wort",
        "מילה יוונית",
        "ギリシア語の単語",
        "希腊文词语",
    ]),
    // app
    ("Mot hébreu", [
        "Hebrew word",
        "Palabra hebrea",
        "Hebräisches Wort",
        "מילה עברית",
        "ヘブライ語の単語",
        "希伯来文词语",
    ]),
    // app
    ("Mot slavon", [
        "Church Slavonic word",
        "Palabra eslava eclesiástica",
        "Kirchenslawisches Wort",
        "מילה בסלאבית כנסייתית",
        "教会スラヴ語の単語",
        "教会斯拉夫文词语",
    ]),
    // app
    ("Mots", [
        "Words",
        "Palabras",
        "Wörter",
        "מילים",
        "単語",
        "词语",
    ]),
    // site
    ("Mouvement réduit", [
        "Reduced Motion",
        "Movimiento reducido",
        "Reduzierte Bewegung",
        "הפחתת תנועה",
        "視差効果を減らす",
        "减弱动态效果",
    ]),
    // app
    ("Mystique", [
        "Mystique",
        "Mystique",
        "Mystique",
        "Mystique",
        "Mystique",
        "Mystique",
    ]),
    // site
    ("Navigation de la liseuse", [
        "Reader navigation",
        "Navegación del lector",
        "Navigation des Readers",
        "ניווט הקורא",
        "リーダーのナビゲーション",
        "阅读器导航",
    ]),
    // site
    ("Navigation latérale", [
        "Side navigation",
        "Navegación lateral",
        "Seitliche Navigation",
        "ניווט צדדי",
        "サイドナビゲーション",
        "侧边导航",
    ]),
    // site
    ("Navigation principale", [
        "Main navigation",
        "Navegación principal",
        "Hauptnavigation",
        "ניווט ראשי",
        "メインナビゲーション",
        "主导航",
    ]),
    // site
    ("Neuf mots, et ce ne sont pas les seuls. {{Řūaḥ|ruaḥ}}, {{bəřīth|berit}}, {{kohén|kohen}}, {{ḥèsèd|ḥesed}}, {{mishpāt|mishpat}} ont suivi le même chemin. Voilà pourquoi l'ONT en laisse un certain nombre debout, en hébreu, plutôt que de choisir entre deux mots faux.", [
        "Nine words, and they are not the only ones. {{Řūaḥ|ruaḥ}}, {{bəřīth|berit}}, {{kohén|kohen}}, {{ḥèsèd|ḥesed}}, {{mishpāt|mishpat}} have followed the same path. That is why the ONT leaves a number of them standing, in Hebrew, rather than choose between two false words.",
        "Nueve palabras, y no son las únicas. {{Řūaḥ|ruaḥ}}, {{bəřīth|berit}}, {{kohén|kohen}}, {{ḥèsèd|ḥesed}}, {{mishpāt|mishpat}} han seguido el mismo camino. Por eso la ONT deja cierto número de ellas en pie, en hebreo, en lugar de elegir entre dos palabras falsas.",
        "Neun Wörter, und es sind nicht die einzigen. {{Řūaḥ|ruaḥ}}, {{bəřīth|berit}}, {{kohén|kohen}}, {{ḥèsèd|ḥesed}}, {{mishpāt|mishpat}} sind denselben Weg gegangen. Deshalb lässt die ONT eine Reihe von ihnen stehen, auf Hebräisch, statt zwischen zwei falschen Wörtern zu wählen.",
        "תשע מילים, ואין אלה היחידות. {{Řūaḥ|ruaḥ}} (<<רוּחַ>>), {{bəřīth|berit}} (<<בְּרִית>>), {{kohén|kohen}} (<<כֹּהֵן>>), {{ḥèsèd|ḥesed}} (<<חֶסֶד>>), {{mishpāt|mishpat}} (<<מִשְׁפָּט>>) עברו באותה דרך. לכן ה־ONT משאיר לא מעט מהן כפי שהן, בעברית, במקום לבחור בין שתי מילים שגויות.",
        "九つの言葉。そしてこれだけではありません。{{Řūaḥ|ruaḥ}}（ルーァʿㇵ）、{{bəřīth|berit}}（ベ˘リーㇲ゚）、{{kohén|kohen}}（コヘーン）、{{ḥèsèd|ḥesed}}（ʿヘセㇳ゙）、{{mishpāt|mishpat}}（ミㇱパーㇳ）も同じ道をたどりました。だからONTは、二つの誤った語のどちらかを選ぶ代わりに、そのいくつかをヘブライ語のまま立たせておくのです。",
        "九个词，而且不止这些。{{Řūaḥ|ruaḥ}}（噜¯娅合）、{{bəřīth|berit}}（伯哩¯思）、{{kohén|kohen}}（科亥恩）、{{ḥèsèd|ḥesed}}（鹤赛德）、{{mishpāt|mishpat}}（米什帕¯特） 走的是同一条路。所以 ONT 让其中不少词以希伯来语原样站着，而不在两个错误的词之间二选一。",
    ]),
    // site
    ("Neuf mots, et ce qu'ils sont devenus", [
        "Nine words, and what they became",
        "Nueve palabras, y lo que llegaron a ser",
        "Neun Wörter, und was aus ihnen wurde",
        "תשע מילים, ומה שנעשה מהן",
        "九つの言葉、その行き着いた先",
        "九个词，以及它们变成了什么",
    ]),
    // app
    ("Neutre, elle s'efface derrière le texte", [
        "Neutral, it steps back behind the text",
        "Neutra, se borra detrás del texto",
        "Neutral, sie tritt hinter den Text zurück",
        "ניטרלית, נעלמת מאחורי הטקסט",
        "中立的で、本文の陰に控えます",
        "中性，退居文字之后",
    ]),
    // site
    ("Ni chercheur, ni chaire, ni juif du Second Temple.", [
        "Neither scholar, nor chair, nor Jew of the Second Temple.",
        "Ni investigador, ni cátedra, ni judío del Segundo Templo.",
        "Weder Forscher noch Lehrstuhl noch Jude des Zweiten Tempels.",
        "לא חוקר, לא קתדרה, לא יהודי מימי בית שני.",
        "研究者でも、講座の主でも、第二神殿時代のユダヤ人でもない。",
        "既不是学者，也不是教席，也不是第二圣殿时期的犹太人。",
    ]),
    // site
    ("Ni littéralisme, ni paraphrase, ni traduction confessionnelle. L'ONT affirme, il ne polémique pas.", [
        "Not literalism, not paraphrase, not a confessional translation. The ONT states its case; it does not argue.",
        "Ni literalismo, ni paráfrasis, ni traducción confesional. La ONT expone, no polemiza.",
        "Weder Wörtlichkeit noch Paraphrase noch konfessionelle Übersetzung. Die ONT sagt, was sie sagt; sie polemisiert nicht.",
        "לא מילוליות, לא פרפרזה, לא תרגום של זרם דתי מסוים. ONT אומר את דבריו, ואינו מתפלמס.",
        "逐語主義でも、言い換えでも、宗派の翻訳でもない。ONTは述べる。論争はしない。",
        "既非字面直译，也非意译改写，更非宗派译本。ONT只作陈述，不作论争。",
    ]),
    // site
    ("Ni nom, ni photo, ni liste de contacts, ni identifiant publicitaire. Le mot de passe de votre fournisseur ne transite jamais par l'app.", [
        "No name, no photo, no contact list, no advertising identifier. Your provider's password never passes through the app.",
        "Ni nombre, ni foto, ni lista de contactos, ni identificador publicitario. La contraseña de su proveedor nunca pasa por la aplicación.",
        "Kein Name, kein Foto, keine Kontaktliste, keine Werbe-ID. Das Passwort Ihres Anbieters läuft nie über die App.",
        "לא שם, לא תמונה, לא רשימת אנשי קשר ולא מזהה פרסום. הסיסמה שלכם אצל הספק לעולם אינה עוברת דרך האפליקציה.",
        "名前、写真、連絡先リスト、広告識別子は受け取りません。ご利用のサービスのパスワードがアプリを経由することもありません。",
        "不包括姓名、照片、通讯录或广告标识符。您在服务商处的密码从不经过本应用。",
    ]),
    // app
    ("Niveaux du texte", [
        "Text levels",
        "Niveles del texto",
        "Textebenen",
        "רובדי הטקסט",
        "本文の階層",
        "文本层级",
    ]),
    // app
    ("Nom", [
        "Last name",
        "Apellido",
        "Nachname",
        "שם משפחה",
        "姓",
        "姓",
    ]),
    // app
    ("Nom d'usage", [
        "Username",
        "Nombre de usuario",
        "Benutzername",
        "שם משתמש",
        "ユーザー名",
        "用户名",
    ]),
    // app
    ("Nom de YHWH", [
        "Name of YHWH",
        "Nombre de YHWH",
        "Name von YHWH",
        "משמות יהוה",
        "YHWHの名",
        "YHWH 之名",
    ]),
    // app
    ("Nom de YHWH en araméen", [
        "Name of YHWH in Aramaic",
        "Nombre de YHWH en arameo",
        "Name von YHWH auf Aramäisch",
        "משמות יהוה, בארמית",
        "アラム語表記のYHWHの名",
        "以亚兰文书写的 YHWH 之名",
    ]),
    // app
    ("Nom de YHWH en grec", [
        "Name of YHWH in Greek",
        "Nombre de YHWH en griego",
        "Name von YHWH auf Griechisch",
        "משמות יהוה, ביוונית",
        "ギリシア語表記のYHWHの名",
        "以希腊文书写的 YHWH 之名",
    ]),
    // app
    ("Nom de YHWH en hébreu", [
        "Name of YHWH in Hebrew",
        "Nombre de YHWH en hebreo",
        "Name von YHWH auf Hebräisch",
        "משמות יהוה, בעברית",
        "ヘブライ語表記のYHWHの名",
        "以希伯来文书写的 YHWH 之名",
    ]),
    // app
    ("Nom de YHWH en slavon", [
        "Name of YHWH in Church Slavonic",
        "Nombre de YHWH en eslavo eclesiástico",
        "Name von YHWH auf Kirchenslawisch",
        "משמות יהוה, בסלאבית כנסייתית",
        "教会スラヴ語表記のYHWHの名",
        "以教会斯拉夫文书写的 YHWH 之名",
    ]),
    // app
    ("Nom en araméen", [
        "Name in Aramaic",
        "Nombre en arameo",
        "Name auf Aramäisch",
        "שם בארמית",
        "アラム語表記の名",
        "以亚兰文书写的名字",
    ]),
    // app
    ("Nom en araméen et en grec", [
        "Name in Aramaic and Greek",
        "Nombre en arameo y en griego",
        "Name auf Aramäisch und Griechisch",
        "שם בארמית וביוונית",
        "アラム語・ギリシア語表記の名",
        "以亚兰文和希腊文书写的名字",
    ]),
    // app
    ("Nom en grec", [
        "Name in Greek",
        "Nombre en griego",
        "Name auf Griechisch",
        "שם ביוונית",
        "ギリシア語表記の名",
        "以希腊文书写的名字",
    ]),
    // app
    ("Nom en hébreu", [
        "Name in Hebrew",
        "Nombre en hebreo",
        "Name auf Hebräisch",
        "שם בעברית",
        "ヘブライ語表記の名",
        "以希伯来文书写的名字",
    ]),
    // app
    ("Nom en hébreu et en grec", [
        "Name in Hebrew and Greek",
        "Nombre en hebreo y en griego",
        "Name auf Hebräisch und Griechisch",
        "שם בעברית וביוונית",
        "ヘブライ語・ギリシア語表記の名",
        "以希伯来文和希腊文书写的名字",
    ]),
    // app
    ("Nom en slavon", [
        "Name in Church Slavonic",
        "Nombre en eslavo eclesiástico",
        "Name auf Kirchenslawisch",
        "שם בסלאבית כנסייתית",
        "教会スラヴ語表記の名",
        "以教会斯拉夫文书写的名字",
    ]),
    // site
    ("Nommer n'est pas étiqueter une chose déjà là. C'est {{qāřāʾ|qaraʾ}}, l'acte souverain par excellence : faire entrer dans l'existence fonctionnelle. Ce qui était {{tohū wā-vohū|tohu-wa-vohu}} au verset 2 entre dans son existence accomplie au verset 10, et rien n'a été fabriqué entre les deux.", [
        "Naming is not labeling a thing already there. It is {{qāřāʾ|qaraʾ}}, the sovereign act par excellence: bringing into functional existence. What was {{tohū wā-vohū|tohu-wa-vohu}} in verse 2 enters its accomplished existence in verse 10, and nothing was manufactured in between.",
        "Nombrar no es etiquetar una cosa que ya está ahí. Es {{qāřāʾ|qaraʾ}}, el acto soberano por excelencia: hacer entrar en la existencia funcional. Lo que era {{tohū wā-vohū|tohu-wa-vohu}} en el versículo 2 entra en su existencia cumplida en el versículo 10, y nada ha sido fabricado entre ambos.",
        "Benennen heißt nicht, ein schon vorhandenes Ding zu etikettieren. Es ist {{qāřāʾ|qaraʾ}}, der souveräne Akt schlechthin: in die funktionale Existenz bringen. Was in Vers 2 {{tohū wā-vohū|tohu-wa-vohu}} war, tritt in Vers 10 in seine vollendete Existenz, und dazwischen wurde nichts hergestellt.",
        "לקרוא בשם אינו להדביק תווית על דבר שכבר נמצא. זה {{qāřāʾ|qaraʾ}} (<<קָרָא>>), המעשה הריבוני במיטבו: להכניס אל הקיום, כלומר לתת תפקיד ומקום. מה שהיה {{tohū wā-vohū|tohu-wa-vohu}} (<<תֹהוּ וָבֹהוּ>>) בפסוק 2 נכנס אל קיומו השלם בפסוק 10, ושום דבר לא יוצר בין שני הפסוקים.",
        "名づけるとは、すでにそこにあるものにラベルを貼ることではありません。それは{{qāřāʾ|qaraʾ}}（ʿカーラーʾ）、主権の行為そのもの、機能としての存在へと入らせることです。第2節で{{tohū wā-vohū|tohu-wa-vohu}}（トフー・ワー＝ヴォフー）だったものが、第10節で完成した存在に入ります。そしてそのあいだに、何ひとつ製造されてはいません。",
        "命名不是给一个已经在那里的东西贴标签。它是 {{qāřāʾ|qaraʾ}}（喀¯喇¯′），最典型的主权行为：使之进入功能上的存在。第 2 节里还是 {{tohū wā-vohū|tohu-wa-vohu}}（托胡¯·娃¯-沃胡¯） 的，到第 10 节进入了它完成的存在，而在这两节之间，什么也没有被制造出来。",
    ]),
    // app
    ("Noms complets", [
        "Full names",
        "Nombres completos",
        "Vollständige Namen",
        "שמות מלאים",
        "正式名",
        "完整名称",
    ]),
    // site
    ("Non mesuré. Il faudrait un test réel pour le dire.", [
        "Not measured. It would take a real test to say.",
        "No medido. Haría falta una prueba real para decirlo.",
        "Nicht gemessen. Dafür bräuchte es einen echten Test.",
        "לא נמדד. כדי לקבוע צריך בדיקה אמיתית.",
        "未測定です。判断するには実際のテストが必要です。",
        "尚未测量。要下结论，需要真实测试。",
    ]),
    // app
    ("Noter", [
        "Note",
        "Anotar",
        "Notieren",
        "הערה",
        "メモ",
        "记笔记",
    ]),
    // site
    ("Notes de traduction", [
        "Translation notes",
        "Notas de traducción",
        "Übersetzungsnotizen",
        "הערות תרגום",
        "翻訳ノート",
        "翻译笔记",
    ]),
    // site
    ("Notre pensée pose une question avant toutes les autres, et elle la pose si vite qu'on ne l'entend plus : *qu'est-ce que c'est ?* De quoi est-ce fait. Quelle est sa nature. Ce qu'une chose *est*, indépendamment de ce qu'elle fait et de qui l'entoure.", [
        "Our thought asks one question before all the others, and asks it so fast that we no longer hear it: *what is it?* What is it made of. What is its nature. What a thing *is*, independently of what it does and of who surrounds it.",
        "Nuestro pensamiento plantea una pregunta antes que todas las demás, y la plantea tan rápido que ya no la oímos: *¿qué es?* De qué está hecho. Cuál es su naturaleza. Lo que una cosa *es*, con independencia de lo que hace y de quién la rodea.",
        "Unser Denken stellt eine Frage vor allen anderen, und es stellt sie so schnell, dass man sie nicht mehr hört: *Was ist das?* Woraus ist es gemacht. Was ist seine Natur. Was ein Ding *ist*, unabhängig davon, was es tut und wer es umgibt.",
        "המחשבה שדרכה קוראים היום את הכתוב שואלת שאלה אחת לפני כל האחרות, ושואלת אותה מהר כל כך שכבר לא שומעים אותה: *מה זה?* ממה זה עשוי. מה טבעו. מה הדבר *הוא*, בלי קשר למה שהוא עושה ולמי שסביבו.",
        "私たちの考え方は、ほかのどの問いよりも先に一つの問いを立てます。あまりに速く立てるので、もう聞こえないほどです：*これは何か？*何でできているのか。その本性は何か。ものがしていることや、周りにあるものとは関係なく、そのものが*何であるか*。",
        "我们的思维在一切问题之前先问一个问题，问得那么快，快到我们已经听不见了：*这是什么？*它是由什么构成的。它的本性是什么。一个事物*是*什么，和它做什么、周围有谁都无关。",
    ]),
    // site
    ("Nous croyons poser des questions sans présupposé. Nous posons des questions grecques.", [
        "We think we ask questions without presuppositions. We ask Greek questions.",
        "Creemos plantear preguntas sin presupuestos. Planteamos preguntas griegas.",
        "Wir glauben, voraussetzungslos zu fragen. Wir stellen griechische Fragen.",
        "נדמה שאפשר לשאול שאלות בלי הנחות מוקדמות. שואלים שאלות יווניות.",
        "私たちは前提なしに問いを立てているつもりです。立てているのはギリシアの問いです。",
        "我们以为自己提问时没有预设。我们问的是希腊的问题。",
    ]),
    // site
    ("Nous descendons des Grecs", [
        "We descend from the Greeks",
        "Descendemos de los griegos",
        "Wir stammen von den Griechen ab",
        "המסגרת שהגיעה דרך יוון",
        "聖書の言葉はギリシアを通ってきた",
        "圣经的词语是经过希腊走来的",
    ]),
    // site
    ("Nous ne lisons donc pas un texte hébreu avec un léger accent. Nous lisons une ontologie grecque qui a gardé les noms propres hébreux.", [
        "So we are not reading a Hebrew text with a slight accent. We are reading a Greek ontology that has kept the Hebrew proper names.",
        "No leemos, pues, un texto hebreo con un ligero acento. Leemos una ontología griega que ha conservado los nombres propios hebreos.",
        "Wir lesen also nicht einen hebräischen Text mit leichtem Akzent. Wir lesen eine griechische Ontologie, die die hebräischen Eigennamen behalten hat.",
        "הקריאה המקובלת אינה אפוא כתוב עברי במבטא קל. היא אונטולוגיה יוונית ששמרה על השמות הפרטיים העבריים.",
        "だから私たちは、少しなまりのあるヘブライ語の本文を読んでいるのではありません。ヘブライの固有名詞を残したギリシアの存在論を読んでいるのです。",
        "所以我们读的不是一个带点口音的希伯来文本。我们读的是一个保留了希伯来专有名词的希腊本体论。",
    ]),
    // site
    ("Nous savons ce que cette donnée dit de vous. Un jeton conservé chez nous signifie qu'un appareil lit une Bible, ce qui relève de l'article 9 du RGPD. C'est irréductible : sans ce jeton, aucune notification n'est possible. Ce qui restait décidable, nous l'avons décidé.", [
        "We know what this data says about you. A token kept by us means that a device reads a Bible, which falls under Article 9 of the GDPR. This cannot be reduced: without this token, no notification is possible. What remained ours to decide, we have decided.",
        "Sabemos lo que este dato dice de usted. Un token conservado por nosotros significa que un dispositivo lee una Biblia, lo que entra en el ámbito del artículo 9 del RGPD. Es irreductible: sin este token, ninguna notificación es posible. Lo que aún se podía decidir, lo hemos decidido.",
        "Wir wissen, was diese Angabe über Sie verrät. Ein bei uns gespeichertes Token bedeutet, dass ein Gerät eine Bibel liest, und das fällt unter Artikel 9 der DSGVO. Das lässt sich nicht vermeiden: Ohne dieses Token ist keine Benachrichtigung möglich. Was noch zu entscheiden war, haben wir entschieden.",
        "אנחנו יודעים מה הנתון הזה אומר עליכם. אסימון השמור אצלנו פירושו שמכשיר קורא בתנ״ך, וזה נופל תחת סעיף 9 של ה־GDPR. אי אפשר לצמצם זאת: בלי האסימון הזה, שום התראה אינה אפשרית. את מה שעוד היה בידינו להחליט — החלטנו.",
        "このデータがあなたについて何を語るか、私たちは承知しています。私たちが保存するトークンは、ある端末が聖書を読んでいることを意味し、GDPR第9条の対象となります。これは避けられません。このトークンがなければ、通知は一切送れないからです。私たちの側で決められることは、すべて決めました。",
        "我们清楚这项数据说明了您的什么。我们保存的令牌意味着某台设备在读圣经，这属于 GDPR第9条的范畴。这一点无法再缩减：没有这个令牌，就无法发送任何通知。能由我们决定的，我们都已决定。",
    ]),
    // app
    ("Numérotation des livres", [
        "Book numbering",
        "Numeración de los libros",
        "Nummerierung der Bücher",
        "מספור הספרים",
        "書の番号",
        "书卷编号",
    ]),
    // app
    ("OK", [
        "OK",
        "OK",
        "OK",
        "אישור",
        "OK",
        "好",
    ]),
    // site
    ("On comprend alors pourquoi l'ONT ne peut pas tenir sur une seule ligne. Traduire un champ par une case est ce que fait toute traduction, et c'est exactement là qu'elle perd. Les trois niveaux ne sont pas un ornement d'édition : ils sont la réponse technique à ce problème-là. Le corps donne la région que le passage éclaire, la glose rend le champ, et le niveau 3 pose le mot lui-même pour qu'on puisse aller vérifier.", [
        "One then understands why the ONT cannot hold on a single line. Translating a field by a box is what every translation does, and that is exactly where it loses. The three levels are not an editorial ornament: they are the technical answer to that very problem. The body text gives the region the passage lights up, the gloss renders the field, and level 3 sets down the word itself so that one can go and check.",
        "Se entiende entonces por qué la ONT no puede sostenerse en una sola línea. Traducir un campo por una casilla es lo que hace toda traducción, y es exactamente ahí donde pierde. Los tres niveles no son un adorno editorial: son la respuesta técnica a ese problema. El cuerpo del texto da la región que el pasaje ilumina, la glosa da cuenta del campo, y el nivel 3 pone la palabra misma para que se pueda ir a verificar.",
        "Man versteht dann, warum die ONT nicht auf einer einzigen Zeile Platz finden kann. Ein Feld durch ein Fach zu übersetzen, tut jede Übersetzung, und genau dort verliert sie. Die drei Ebenen sind kein editorischer Schmuck: Sie sind die technische Antwort auf genau dieses Problem. Der Haupttext gibt die Region, die die Stelle beleuchtet, die Glosse gibt das Feld wieder, und Ebene 3 setzt das Wort selbst hin, damit man nachprüfen kann.",
        "מכאן מובן מדוע ה־ONT אינו יכול לעמוד על שורה אחת. לתרגם שדה בתא – זה מה שעושה כל תרגום, ובדיוק שם הוא מפסיד. שלוש הרמות אינן קישוט של מהדורה: הן התשובה הטכנית לבעיה הזאת. גוף הטקסט נותן את האזור שהקטע מאיר, הביאור מחזיר את השדה, והרמה השלישית מציבה את המילה עצמה כדי שאפשר יהיה ללכת ולבדוק.",
        "だから、ONTが一行には収まらない理由が分かります。場を枠で訳すのは、あらゆる翻訳がしていることで、まさにそこで翻訳は失うのです。三つの層は版の飾りではありません。この問題への技術的な答えです。本文はその箇所が照らす部分を示し、注解は場を伝え、第3層は語そのものを置いて、確かめに行けるようにします。",
        "于是就明白为什么 ONT 不能只排成一行。用一个格子去译一个场，是所有译本都在做的事，而它恰恰就在这里失落。三个层次不是版面上的装饰：它们是对这个问题的技术回答。正文给出这段经文照亮的那一块，注解还原整个场，第三层把词本身摆出来，让人可以去查证。",
    ]),
    // site
    ("On explicite, on n'invente jamais", [
        "We make explicit; we never invent",
        "Se explicita, nunca se inventa",
        "Man macht explizit, man erfindet nie",
        "מבארים, לעולם לא ממציאים",
        "明らかにする。決して作り出さない",
        "只阐明，绝不杜撰",
    ]),
    // site
    ("On le vérifie aux problèmes que chaque cadre engendre. Le cadre grec a produit des difficultés qui n'existent que dans lui : comment une âme immatérielle agit-elle sur un corps matériel, où logent les universaux, qu'est-ce qui demeure d'une chose quand ses propriétés changent. Des bibliothèques entières. Dans le cadre hébreu, ces questions ne reçoivent pas une meilleure réponse — elles ne se posent pas. Un cadre qui dissout les énigmes d'un autre au lieu de les résoudre n'est pas son égal.", [
        "You can verify it by the problems each frame generates. The Greek frame has produced difficulties that exist only within it: how does an immaterial soul act on a material body, where do universals reside, what remains of a thing when its properties change. Entire libraries. In the Hebrew frame, these questions do not receive a better answer — they do not arise. A frame that dissolves the riddles of another instead of solving them is not its equal.",
        "Se comprueba en los problemas que cada marco engendra. El marco griego ha producido dificultades que solo existen dentro de él: cómo actúa un alma inmaterial sobre un cuerpo material, dónde residen los universales, qué permanece de una cosa cuando sus propiedades cambian. Bibliotecas enteras. En el marco hebreo, estas preguntas no reciben una respuesta mejor — no se plantean. Un marco que disuelve los enigmas de otro en lugar de resolverlos no es su igual.",
        "Man überprüft es an den Problemen, die jeder Rahmen hervorbringt. Der griechische Rahmen hat Schwierigkeiten erzeugt, die es nur in ihm gibt: Wie wirkt eine immaterielle Seele auf einen materiellen Körper, wo wohnen die Universalien, was bleibt von einem Ding, wenn sich seine Eigenschaften ändern. Ganze Bibliotheken. Im hebräischen Rahmen erhalten diese Fragen keine bessere Antwort — sie stellen sich nicht. Ein Rahmen, der die Rätsel eines anderen auflöst, statt sie zu lösen, ist ihm nicht ebenbürtig.",
        "בודקים זאת לפי הבעיות שכל מסגרת יוצרת. המסגרת היוונית יצרה קשיים שקיימים רק בתוכה: איך נפש לא־חומרית פועלת על גוף חומרי, היכן שוכנים המושגים הכלליים, מה נשאר מדבר כשתכונותיו משתנות. ספריות שלמות. במסגרת העברית, השאלות האלה אינן מקבלות תשובה טובה יותר – הן אינן עולות. מסגרת שממוססת את החידות של מסגרת אחרת במקום לפתור אותן אינה שווה לה.",
        "それは、それぞれの枠組みが生み出す問題で確かめられます。ギリシアの枠組みは、その中にしか存在しない難問を生み出しました。非物質の魂がどうやって物質の体に働きかけるのか、普遍はどこに宿るのか、性質が変わるとき、ものの何が残るのか。図書館がいくつも埋まりました。ヘブライの枠組みでは、これらの問いはよりよい答えを得るのではありません — そもそも立てられないのです。別の枠組みの謎を解くのではなく、解消してしまう枠組みは、それと対等ではありません。",
        "这可以从每个框架产生的问题来验证。希腊框架制造出只在它里面才存在的难题：一个非物质的灵魂怎么作用于一个物质的身体，共相住在哪里，一个事物的属性变了，还剩下什么。一整座整座的图书馆。在希伯来框架里，这些问题得不到更好的答案——它们根本不会被提出。一个框架不是解开、而是消解另一个框架的谜，就不和它平起平坐。",
    ]),
    // site
    ("On mesure alors ce que la traduction en grec a réellement fait. Elle n'a pas transporté un sens d'une langue vers une autre. Elle a fait passer une parole *constituante* dans une langue *descriptive*. Ce qui était un acte est devenu un énoncé au sujet de. Le texte dit encore la même chose, et il ne fait plus rien.", [
        "One then measures what the translation into Greek really did. It did not carry a meaning from one language to another. It moved a *constituting* speech into a *descriptive* language. What was an act became a statement about. The text still says the same thing, and it no longer does anything.",
        "Se mide entonces lo que la traducción al griego hizo realmente. No transportó un sentido de una lengua a otra. Hizo pasar una palabra *constituyente* a una lengua *descriptiva*. Lo que era un acto se convirtió en un enunciado acerca de. El texto sigue diciendo lo mismo, y ya no hace nada.",
        "Man ermisst dann, was die Übersetzung ins Griechische wirklich getan hat. Sie hat nicht eine Bedeutung von einer Sprache in eine andere getragen. Sie hat ein *konstituierendes* Wort in eine *beschreibende* Sprache überführt. Was ein Akt war, wurde zu einer Aussage über. Der Text sagt noch dasselbe, und er tut nichts mehr.",
        "מכאן אפשר למדוד מה עשה באמת התרגום ליוונית. הוא לא העביר משמעות משפה אחת לאחרת. הוא העביר דיבור *מכונן* אל שפה *מתארת*. מה שהיה מעשה נעשה אמירה \"על אודות\". הכתוב עדיין אומר אותו דבר, והוא כבר אינו עושה דבר.",
        "そこで、ギリシア語への翻訳が実際に何をしたのかが測れます。それは一つの意味をある言語から別の言語へ運んだのではありません。*構成する*言葉を、*記述する*言語へと移したのです。行為だったものが、何かについての発言になりました。本文はまだ同じことを言っています。そして、もう何もしていません。",
        "由此可以衡量译成希腊语这件事实际做了什么。它不是把一个意义从一种语言搬到另一种语言。它把一种*构成性*的话语，放进了一种*描述性*的语言里。原本是一个行动的，变成了关于某事的陈述。文本说的还是同样的话，却什么也不再做了。",
    ]),
    // site
    ("On ne discute pas d'une ontologie. On discute à l'intérieur de la sienne, sans savoir qu'on y est.", [
        "An ontology is not debated. One debates inside one's own, without knowing one is there.",
        "Una ontología no se discute. Se discute dentro de la propia, sin saber que se está en ella.",
        "Über eine Ontologie streitet man nicht. Man streitet innerhalb der eigenen, ohne zu wissen, dass man darin ist.",
        "על אונטולוגיה לא מתווכחים. מתווכחים בתוך אונטולוגיה, בלי לדעת שנמצאים בתוכה.",
        "存在論について議論することはありません。自分の存在論の内側で議論するのです。その中にいると知らないまま。",
        "人不会去争论一种本体论。人在自己的本体论里面争论，却不知道自己在里面。",
    ]),
    // site
    ("On ne résout pas ce que le texte ne résout pas", [
        "We do not resolve what the text does not resolve",
        "No se resuelve lo que el texto no resuelve",
        "Man löst nicht, was der Text nicht löst",
        "לא פותרים את מה שהכתוב אינו פותר",
        "本文が決めないことは決めない",
        "文本不下定论的，我们也不下定论",
    ]),
    // site
    ("On rapproche souvent {{ʿŌlām|ʿolam}} d'un verbe qui veut dire être caché : ce qui est au-delà du visible. Le latin *aeternitas* en fait une durée infinie, puis un hors-du-temps. Une promesse « jusqu'à l'horizon » et une promesse « pour l'éternité » ne disent pas la même chose.", [
        "{{ʿŌlām|ʿolam}} is often linked to a verb meaning to be hidden: what lies beyond the visible. The Latin *aeternitas* turns it into an infinite duration, then into something outside time. A promise “unto the horizon” and an “everlasting” promise do not say the same thing.",
        "A {{ʿŌlām|ʿolam}} se le suele relacionar con un verbo que significa estar oculto: lo que está más allá de lo visible. El latín *aeternitas* hace de él una duración infinita, y luego un fuera-del-tiempo. Una promesa «hasta el horizonte» y una promesa «eterna» no dicen lo mismo.",
        "{{ʿŌlām|ʿolam}} wird oft mit einem Verb verbunden, das verborgen sein bedeutet: das, was jenseits des Sichtbaren liegt. Das lateinische *aeternitas* macht daraus eine unendliche Dauer, dann ein Außerhalb der Zeit. Ein Versprechen „bis zum Horizont“ und ein Versprechen „in Ewigkeit“ sagen nicht dasselbe.",
        "את המילה {{ʿŌlām|ʿolam}} (<<עוֹלָם>>) מקרבים לעתים קרובות לפועל שפירושו להיות נסתר: מה שמעבר לנראה. ה־*aeternitas* הלטינית הופכת אותה למשך אינסופי, ואחר כך למה שמחוץ לזמן. הבטחה \"עד האופק\" והבטחה \"לנצח\" אינן אומרות אותו דבר.",
        "{{ʿŌlām|ʿolam}}（ʿオーラ゚ーㇺ）は、隠れているという意味の動詞としばしば結びつけられます。見えるものの向こうにあるもの。ラテン語の*aeternitas*はそれを無限の持続にし、次に時間の外にしました。「地平まで」という約束と「永遠に」という約束は、同じことを言っていません。",
        "{{ʿŌlām|ʿolam}}（俄¯拉¯姆） 常被联系到一个意为隐藏的动词：在可见之物以外的。拉丁语的 *aeternitas* 把它变成无限的延续，再变成时间之外。“直到地平线”的许诺和“直到永远”的许诺，说的不是一回事。",
    ]),
    // site
    ("On signale la démythologisation", [
        "We flag the demythologizing",
        "Se señala la desmitologización",
        "Man kennzeichnet die Entmythologisierung",
        "מסמנים את הדה־מיתולוגיזציה",
        "非神話化を示す",
        "标出去神话化",
    ]),
    // site
    ("On surligne. On note. On reprend où l'on était. Un seul compte, sur l'iPhone, l'iPad, le Mac et le web.", [
        "You highlight. You take notes. You pick up where you left off. One account, on iPhone, iPad, Mac and the web.",
        "Se subraya. Se anota. Se retoma donde se estaba. Una sola cuenta, en iPhone, iPad, Mac y la web.",
        "Man markiert. Man notiert. Man macht dort weiter, wo man war. Ein einziges Konto, auf iPhone, iPad, Mac und im Web.",
        "מסמנים. רושמים. ממשיכים מאיפה שהפסקנו. חשבון אחד, באייפון, באייפד, במק וברשת.",
        "ハイライトする。メモする。読んでいたところから再開する。一つのアカウントで、iPhone、iPad、Mac、そしてウェブで。",
        "画线。做笔记。从上次停下的地方接着读。一个账户，iPhone、iPad、Mac 和网页通用。",
    ]),
    // app
    ("Ouverte et franche, tient les petites tailles", [
        "Open and clear, holds up at small sizes",
        "Abierta y franca, aguanta los tamaños pequeños",
        "Offen und klar, trägt auch kleine Größen",
        "פתוחה וברורה, מחזיקה גם בגדלים קטנים",
        "開放的で明快、小さなサイズでも読みやすい",
        "开阔清晰，小字号也易读",
    ]),
    // site
    ("Ouvrir", [
        "Open",
        "Abrir",
        "Öffnen",
        "פתיחה",
        "開く",
        "打开",
    ]),
    // site
    ("Ouvrir dans l'application", [
        "Open in the app",
        "Abrir en la aplicación",
        "In der App öffnen",
        "לפתוח באפליקציה",
        "アプリで開く",
        "在应用中打开",
    ]),
    // site
    ("Ouvrir dans l’application La Bible ONT ?", [
        "Open in the ONT Bible app?",
        "¿Abrir en la aplicación La Biblia ONT?",
        "In der App ONT-Bibel öffnen?",
        "לפתוח באפליקציה התנ״ך ONT?",
        "ONT聖書アプリで開きますか？",
        "在 ONT圣经 应用中打开？",
    ]),
    // site
    ("Ouvrir la Bible", [
        "Open the Bible",
        "Abrir la Biblia",
        "Die Bibel öffnen",
        "לפתוח את המקרא",
        "聖書を開く",
        "打开圣经",
    ]),
    // site
    ("Ouvrir la webapp", [
        "Open the webapp",
        "Abrir la webapp",
        "Web-App öffnen",
        "לפתוח את אפליקציית הרשת",
        "ウェブアプリを開く",
        "打开网页应用",
    ]),
    // app
    ("Où c'est", [
        "Where it is",
        "Dónde se encuentra",
        "Wo es liegt",
        "היכן זה נמצא",
        "場所",
        "位置",
    ]),
    // app
    ("Où cela se trouve", [
        "Where it is",
        "Dónde se encuentra",
        "Wo es liegt",
        "היכן זה נמצא",
        "場所",
        "位置",
    ]),
    // app
    ("Où elle se trouve", [
        "Where it is",
        "Dónde se encuentra",
        "Wo es liegt",
        "היכן זה נמצא",
        "場所",
        "位置",
    ]),
    // site
    ("Où en est la restitution", [
        "Where the restitution stands",
        "Dónde está la restitución",
        "Wo die Wiedergabe steht",
        "היכן עומד השחזור",
        "復元の現在地",
        "复原进行到哪里",
    ]),
    // app
    ("Où il se trouve", [
        "Where it is",
        "Dónde se encuentra",
        "Wo es liegt",
        "היכן זה נמצא",
        "場所",
        "位置",
    ]),
    // site
    ("Page introuvable", [
        "Page not found",
        "Página no encontrada",
        "Seite nicht gefunden",
        "הדף לא נמצא",
        "ページが見つかりません",
        "页面未找到",
    ]),
    // app
    ("Parchemin", [
        "Parchment",
        "Pergamino",
        "Pergament",
        "קלף",
        "羊皮紙",
        "羊皮纸",
    ]),
    // app
    ("Parcours", [
        "Journeys",
        "Recorridos",
        "Lesewege",
        "מסלולים",
        "読書の道のり",
        "阅读之路",
    ]),
    // site
    ("Partie introuvable", [
        "Part not found",
        "Parte no encontrada",
        "Teil nicht gefunden",
        "החלק לא נמצא",
        "部分が見つかりません",
        "未找到该部分",
    ]),
    // site
    ("Passage introuvable", [
        "Passage not found",
        "Pasaje no encontrado",
        "Stelle nicht gefunden",
        "הקטע לא נמצא",
        "箇所が見つかりません",
        "未找到该经文",
    ]),
    // site
    ("Passkeys", [
        "Passkeys",
        "Llaves de acceso",
        "Passkeys",
        "מפתחות גישה",
        "パスキー",
        "通行密钥",
    ]),
    // app
    ("Personnes", [
        "People",
        "Personas",
        "Personen",
        "אישים",
        "人物",
        "人物",
    ]),
    // site
    ("Philon d'Alexandrie lit la ==Tōřāh== avec les catégories de Platon et des stoïciens. Le grec n'est plus seulement dans le vocabulaire : il est dans la pensée. C'est le seuil que l'ONT tient pour disqualifiant — un texte d'auteur juif écrit en catégories hellénistiques ne dit plus le cosmos hébreu, et il n'entre pas au corpus.", [
        "Philo of Alexandria reads the ==Tōřāh== with the categories of Plato and the Stoics. Greek is no longer only in the vocabulary: it is in the thought. This is the threshold the ONT holds to be disqualifying — a text by a Jewish author written in Hellenistic categories no longer speaks the Hebrew cosmos, and it does not enter the corpus.",
        "Filón de Alejandría lee la ==Tōřāh== con las categorías de Platón y de los estoicos. El griego ya no está solo en el vocabulario: está en el pensamiento. Es el umbral que la ONT considera descalificante — un texto de autor judío escrito en categorías helenísticas ya no dice el cosmos hebreo, y no entra en el corpus.",
        "Philo von Alexandria liest die ==Tōřāh== mit den Kategorien Platons und der Stoiker. Das Griechische steckt nicht mehr nur im Wortschatz: Es steckt im Denken. Das ist die Schwelle, die die ONT für disqualifizierend hält — ein Text eines jüdischen Autors, in hellenistischen Kategorien geschrieben, sagt den hebräischen Kosmos nicht mehr, und er kommt nicht ins Korpus.",
        "פילון האלכסנדרוני קורא את ה־==תורה== בקטגוריות של אפלטון ושל הסטואיקנים. היוונית כבר אינה רק באוצר המילים: היא במחשבה. זה הסף שה־ONT רואה בו פסילה – כתוב של מחבר יהודי שנכתב בקטגוריות הלניסטיות כבר אינו אומר את הקוסמוס העברי, והוא אינו נכנס לכתבים.",
        "アレクサンドリアのフィロンは、プラトンとストア派の範疇で==Tōřāh==（トーラー）を読みます。ギリシアはもう語彙の中だけにあるのではありません。思考の中にあります。これが、ONTが失格とする境目です — ヘレニズムの範疇で書かれたユダヤ人著者の本文は、もうヘブライの宇宙を語っておらず、書物には入りません。",
        "亚历山大的斐洛用柏拉图和斯多葛派的范畴来读 ==Tōřāh==（托¯喇¯°）。希腊已经不只在词汇里：它在思想里。这就是 ONT 视为取消资格的门槛——一个犹太作者用希腊化范畴写成的文本，已经不再说希伯来的宇宙，它不进入经书。",
    ]),
    // site
    ("Philon, et la lecture par Platon", [
        "Philo, and the reading through Plato",
        "Filón, y la lectura a través de Platón",
        "Philo, und die Lektüre durch Platon",
        "פילון, והקריאה דרך אפלטון",
        "フィロン、そしてプラトンによる読み",
        "斐洛，以及透过柏拉图的阅读",
    ]),
    // site
    ("Plus troublant encore que l'histoire de la Septante : le geste qui fonde l'ontologie grecque est décrit dans le corpus lui-même, au deuxième chapitre, et il y est décrit comme une rupture.", [
        "More troubling still than the history of the Septuagint: the gesture that founds Greek ontology is described in the corpus itself, in the second chapter, and it is described there as a rupture.",
        "Más inquietante aún que la historia de la Septuaginta: el gesto que funda la ontología griega está descrito en el propio corpus, en el segundo capítulo, y está descrito allí como una ruptura.",
        "Noch verstörender als die Geschichte der Septuaginta: Die Geste, die die griechische Ontologie begründet, wird im Korpus selbst beschrieben, im zweiten Kapitel, und sie wird dort als Bruch beschrieben.",
        "מטריד עוד יותר מסיפורו של תרגום השבעים: המהלך שמייסד את האונטולוגיה היוונית מתואר בכתבים עצמם, בפרק השני, והוא מתואר שם כשבר.",
        "七十人訳の歴史よりもさらに心を乱すことがあります。ギリシアの存在論を基礎づける身ぶりが、書物そのものの中、第2章に描かれていて、しかも断絶として描かれているのです。",
        "比七十士译本的历史更令人不安的是：奠定希腊本体论的那个动作，就描写在经书本身里，在第二章，而且被描写成一次断裂。",
    ]),
    // site
    ("Pour ajouter une passkey, reconnectez-vous d'abord — la connexion doit dater de moins de dix minutes. Puis touchez « Ajouter » à nouveau.", [
        "To add a passkey, sign in again first — the sign-in must be less than ten minutes old. Then tap “Add” again.",
        "Para añadir una llave de acceso, vuelva a iniciar sesión primero — el inicio de sesión debe tener menos de diez minutos. Luego toque «Añadir» de nuevo.",
        "Um einen Passkey hinzuzufügen, melden Sie sich zuerst erneut an — die Anmeldung darf höchstens zehn Minuten alt sein. Tippen Sie dann erneut auf „Hinzufügen“.",
        "כדי להוסיף מפתח גישה, התחברו שוב קודם — ההתחברות צריכה להיות מלפני פחות מעשר דקות. אחר כך הקישו שוב על ״הוספה״.",
        "パスキーを追加するには、まずサインインし直してください——サインインから10分以内である必要があります。それから「追加」をもう一度タップしてください。",
        "要添加通行密钥，请先重新登录——登录须在十分钟以内。然后再次点按「添加」。",
    ]),
    // site
    ("Pour toute autre demande — accès, rectification, portabilité — écrivez à la même adresse.", [
        "For any other request — access, rectification, portability — write to the same address.",
        "Para cualquier otra solicitud — acceso, rectificación, portabilidad — escriba a la misma dirección.",
        "Für jedes andere Anliegen — Auskunft, Berichtigung, Übertragbarkeit — schreiben Sie an dieselbe Adresse.",
        "לכל בקשה אחרת — עיון, תיקון, ניידות — כתבו לאותה כתובת.",
        "その他のご請求（開示、訂正、データポータビリティ）も、同じアドレスにお送りください。",
        "其他任何请求——查阅、更正、数据可携——请写信至同一地址。",
    ]),
    // site
    ("Pour toute demande : [contact@ontbible.com](mailto:contact@ontbible.com). Vous pouvez aussi saisir la CNIL.", [
        "For any request: [contact@ontbible.com](mailto:contact@ontbible.com). You can also lodge a complaint with the CNIL.",
        "Para cualquier solicitud: [contact@ontbible.com](mailto:contact@ontbible.com). También puede presentar una reclamación ante la CNIL.",
        "Für jedes Anliegen: [contact@ontbible.com](mailto:contact@ontbible.com). Sie können sich auch bei der CNIL beschweren.",
        "לכל בקשה: [contact@ontbible.com](mailto:contact@ontbible.com). אפשר גם לפנות ל־CNIL, הרשות הצרפתית להגנת מידע.",
        "ご請求はすべて[contact@ontbible.com](mailto:contact@ontbible.com)まで。CNIL（フランスのデータ保護機関）に申し立てることもできます。",
        "如有任何请求：[contact@ontbible.com](mailto:contact@ontbible.com)。您也可以向 CNIL（法国数据保护机构）提出申诉。",
    ]),
    // site
    ("Pourquoi ce projet y tient", [
        "Why this project cares",
        "Por qué este proyecto le da importancia",
        "Warum diesem Projekt das wichtig ist",
        "למה הפרויקט הזה מקפיד על כך",
        "このプロジェクトがこだわる理由",
        "这个项目为何如此看重这一点",
    ]),
    // site
    ("Pourquoi certains mots restent debout", [
        "Why some words stay standing",
        "Por qué ciertas palabras quedan en pie",
        "Warum manche Wörter stehen bleiben",
        "מדוע מילים מסוימות נשארות עומדות",
        "なぜいくつかの語は立ったままなのか",
        "为什么有些词原样站着",
    ]),
    // site
    ("Prenez la phrase la plus connue de la littérature mondiale. « Au commencement, Dieu créa les cieux et la terre » suppose un atelier, de la matière première, un avant et un après. Rien de tout cela n'est dans le verbe hébreu.", [
        "Take the most famous sentence in world literature. “In the beginning God created the heaven and the earth” assumes a workshop, raw material, a before and an after. None of that is in the Hebrew verb.",
        "Tome la frase más conocida de la literatura universal. «En el principio crió Dios los cielos y la tierra» supone un taller, materia prima, un antes y un después. Nada de eso está en el verbo hebreo.",
        "Nehmen Sie den bekanntesten Satz der Weltliteratur. „Am Anfang schuf Gott Himmel und Erde“ setzt eine Werkstatt voraus, Rohstoff, ein Vorher und ein Nachher. Nichts davon steht im hebräischen Verb.",
        "קחו את המשפט המפורסם ביותר בספרות העולם: \"בְּרֵאשִׁית בָּרָא אֱלֹהִים אֵת הַשָּׁמַיִם וְאֵת הָאָרֶץ\". היום שומעים בפועל \"ברא\" את \"יצר, עשה\" – ואז המשפט מניח בית מלאכה, חומר גלם, לפני ואחרי. בפועל עצמו, כפי שהוא במקרא, אין שום דבר מכל זה.",
        "世界文学で最も有名な一文を取り上げてください。「はじめに神は天と地とを創造された」という文は、工房と原材料、前と後を前提にしています。そのどれも、ヘブライ語の動詞の中にはありません。",
        "看看世界文学里最有名的那句话。“起初，神创造天地”预设了一个作坊、原材料、一个之前和之后。这些都不在希伯来动词里。",
    ]),
    // site
    ("Prenez la phrase que vous lirez deux sections plus bas : la Terre existait, et elle n'existait pas. Dans une ontologie de la substance, c'est une contradiction — la phrase est fautive, il n'y a rien à comprendre. Dans une ontologie fonctionnelle, c'est une description exacte, et même précise. Le désaccord ne porte pas sur la Terre. Il porte sur ce que veut dire « exister ».", [
        "Take the sentence you will read two sections below: the Earth existed, and it did not exist. In an ontology of substance, that is a contradiction — the sentence is faulty, there is nothing to understand. In a functional ontology, it is an exact description, and even a precise one. The disagreement is not about the Earth. It is about what “to exist” means.",
        "Tome la frase que leerá dos secciones más abajo: la Tierra existía, y no existía. En una ontología de la sustancia, es una contradicción — la frase es errónea, no hay nada que entender. En una ontología funcional, es una descripción exacta, e incluso precisa. El desacuerdo no versa sobre la Tierra. Versa sobre lo que quiere decir «existir».",
        "Nehmen Sie den Satz, den Sie zwei Abschnitte weiter unten lesen werden: Die Erde existierte, und sie existierte nicht. In einer Ontologie der Substanz ist das ein Widerspruch — der Satz ist fehlerhaft, es gibt nichts zu verstehen. In einer funktionalen Ontologie ist es eine genaue Beschreibung, sogar eine präzise. Der Streit betrifft nicht die Erde. Er betrifft, was „existieren“ heißt.",
        "קחו את המשפט שתקראו שני פרקים בהמשך: הארץ הייתה קיימת, והיא לא הייתה קיימת. באונטולוגיה של סובסטנציה זו סתירה – המשפט שגוי, אין מה להבין. בעולם שבו דבר קיים כשיש לו תפקיד ומקום, זה תיאור נכון, ואף מדויק. המחלוקת אינה על הארץ. היא על מה פירוש \"להתקיים\".",
        "二つ先の節で読むことになる文を見てください：地は存在していた、そして存在していなかった。実体の存在論では、これは矛盾です — 文が誤っていて、理解すべきものは何もありません。機能と場所で考える存在論では、これは正確な、しかも精密な描写です。食い違いは地についてではありません。「存在する」が何を意味するかについてです。",
        "请看你在下面两节会读到的那句话：地已经存在，而它又不存在。在实体本体论里，这是一个矛盾——句子错了，没有什么可理解的。在以功能和位置来看的本体论里，这是一个准确、甚至精确的描述。分歧不在地上。分歧在于“存在”是什么意思。",
    ]),
    // site
    ("Presque toutes ses occurrences passent par ~nomos~, le mot de la loi civique grecque. Une instruction qui oriente devient un code qui contraint. Des siècles de discussion sur « la Loi » reposent sur ce seul choix de vocabulaire.", [
        "Almost all its occurrences pass through ~nomos~, the word for Greek civic law. An instruction that orients becomes a code that constrains. Centuries of discussion about “the Law” rest on this single choice of vocabulary.",
        "Casi todas sus apariciones pasan por ~nomos~, la palabra de la ley cívica griega. Una instrucción que orienta se convierte en un código que constriñe. Siglos de discusión sobre «la Ley» descansan en esta sola elección de vocabulario.",
        "Fast alle ihre Vorkommen laufen über ~nomos~, das Wort für das bürgerliche Gesetz der Griechen. Eine Weisung, die ausrichtet, wird zu einem Kodex, der zwingt. Jahrhunderte der Diskussion über „das Gesetz“ beruhen auf dieser einen Wortwahl.",
        "כמעט כל ההופעות שלה עוברות דרך ~nomos~, המילה היוונית לחוק האזרחי. הוראה שמכוונת נעשית קוד שכופה. מאות שנים של ויכוח על \"החוק\" נשענות על בחירה אחת של מילה.",
        "そのほとんどすべての出現が~nomos~、ギリシアの市民法の語を通ります。方向を示す教えが、縛る法典になります。「律法」をめぐる何世紀もの議論は、この一つの語の選択の上に立っているのです。",
        "它几乎每一次出现都经过 ~nomos~，希腊城邦法律的那个词。一个指引方向的教导，变成了一部约束人的法典。几个世纪围绕“律法”的讨论，都建立在这一个用词选择上。",
    ]),
    // app
    ("Profil", [
        "Profile",
        "Perfil",
        "Profil",
        "פרופיל",
        "プロフィール",
        "个人资料",
    ]),
    // site
    ("Prononcer l'hébreu translittéré", [
        "Pronouncing transliterated Hebrew",
        "Pronunciar el hebreo transliterado",
        "Transliteriertes Hebräisch aussprechen",
        "הגיית עברית בתעתיק",
        "翻字されたヘブライ語の発音",
        "音译希伯来文的读法",
    ]),
    // app
    ("Prononciation", [
        "Pronunciation",
        "Pronunciación",
        "Aussprache",
        "הגייה",
        "発音",
        "发音",
    ]),
    // app
    ("Prénom", [
        "First name",
        "Nombre",
        "Vorname",
        "שם פרטי",
        "名",
        "名",
    ]),
    // site
    ("Ptolémée Iᵉʳ prend ==Yəřūshālayim== — Jérusalem — et emmène en Égypte des milliers de captifs de ==Yəhūdāh== et de ==Shoməřōn==, la Judée et la Samarie, qu'il installe comme colons et mercenaires. C'est l'un des actes fondateurs de la grande communauté d'Alexandrie. Une génération plus tard, elle est nombreuse, prospère — et elle ne lit plus l'hébreu.", [
        "Ptolemy I takes ==Yəřūshālayim== — Jerusalem — and carries off to Egypt thousands of captives from ==Yəhūdāh== and ==Shoməřōn==, Judea and Samaria, whom he settles as colonists and mercenaries. It is one of the founding acts of the great community of Alexandria. A generation later, it is numerous, prosperous — and it no longer reads Hebrew.",
        "Ptolomeo I toma ==Yəřūshālayim== — Jerusalén — y se lleva a Egipto a miles de cautivos de ==Yəhūdāh== y de ==Shoməřōn==, Judea y Samaria, a quienes instala como colonos y mercenarios. Es uno de los actos fundadores de la gran comunidad de Alejandría. Una generación más tarde, es numerosa, próspera — y ya no lee el hebreo.",
        "Ptolemaios I. nimmt ==Yəřūshālayim== — Jerusalem — ein und führt Tausende Gefangene aus ==Yəhūdāh== und ==Shoməřōn==, Judäa und Samaria, nach Ägypten, wo er sie als Kolonisten und Söldner ansiedelt. Das ist einer der Gründungsakte der großen Gemeinde von Alexandria. Eine Generation später ist sie zahlreich, wohlhabend — und sie liest kein Hebräisch mehr.",
        "תלמי הראשון כובש את ==ירושלים== – ירושלים – ומגלה למצרים אלפי שבויים מ־==יהודה== ומ־==שומרון==, ומושיב אותם שם כמתיישבים וכשכירי חרב. זה אחד המעשים שייסדו את הקהילה הגדולה של אלכסנדריה. דור אחד אחר כך היא רבה, משגשגת – וכבר אינה קוראת עברית.",
        "プトレマイオス1世が==Yəřūshālayim==（イェ˘ルーシャーラ゚イィㇺ） — エルサレム — を取り、==Yəhūdāh==（イェ˘フーダー）と==Shoməřōn==（ショメ˘ローン）、ユダヤとサマリアから数千人の捕虜をエジプトへ連れて行き、入植者や傭兵として住まわせます。それが、アレクサンドリアの大きな共同体を生んだ出来事の一つです。一世代後、その共同体は大きく、豊かになっています — そして、もうヘブライ語を読みません。",
        "托勒密一世攻取 ==Yəřūshālayim==（耶噜¯沙¯拉易姆）——耶路撒冷——，把成千上万来自 ==Yəhūdāh==（耶胡¯达¯°） 和 ==Shoməřōn==（犹太和撒马利亚）的俘虏带到埃及，安置为殖民者和雇佣兵。这是亚历山大城那个大社群的奠基事件之一。一代人之后，这个社群人数众多、生活富足——却已经不读希伯来语了。",
    ]),
    // app
    ("Qahal", [
        "Qahal",
        "Qahal",
        "Qahal",
        "קהל",
        "カハル",
        "卡哈尔",
    ]),
    // site
    ("Qahal — l'assemblée des lecteurs", [
        "Qahal — the assembly of readers",
        "Qahal — la asamblea de lectores",
        "Qahal — die Versammlung der Lesenden",
        "קהל — עדת הקוראים",
        "カハル——読者の集い",
        "Qahal——读者的聚会",
    ]),
    // site
    ("Quand l'app rencontre une panne, elle envoie un rapport technique à Sentry, dont les serveurs sont en Allemagne. Ce rapport contient la pile d'appels, le modèle d'appareil et la version du système. Il ne contient ni le texte que vous lisiez, ni vos notes.", [
        "When the app hits a failure, it sends a technical report to Sentry, whose servers are in Germany. This report contains the call stack, the device model and the system version. It contains neither the text you were reading nor your notes.",
        "Cuando la aplicación sufre un fallo, envía un informe técnico a Sentry, cuyos servidores están en Alemania. Este informe contiene la pila de llamadas, el modelo de dispositivo y la versión del sistema. No contiene ni el texto que usted leía ni sus notas.",
        "Wenn die App auf einen Fehler stößt, sendet sie einen technischen Bericht an Sentry, dessen Server in Deutschland stehen. Dieser Bericht enthält den Aufrufstapel, das Gerätemodell und die Systemversion. Er enthält weder den Text, den Sie gerade lasen, noch Ihre Notizen.",
        "כשהאפליקציה נתקלת בתקלה, היא שולחת דוח טכני ל־Sentry, ששרתיה נמצאים בגרמניה. הדוח כולל את מחסנית הקריאות, דגם המכשיר וגרסת המערכת. הוא אינו כולל את הטקסט שקראתם, ולא את ההערות שלכם.",
        "アプリで不具合が起きると、技術的なレポートがSentryに送られます。Sentryのサーバーはドイツにあります。レポートに含まれるのは、コールスタック、端末のモデル、OSのバージョンです。読んでいた本文やメモは含まれません。",
        "应用出现故障时，会向 Sentry 发送一份技术报告，其服务器位于德国。报告包含调用栈、设备型号和系统版本，不包含您当时阅读的文本，也不包含您的笔记。",
    ]),
    // site
    ("Quand une construction hébraïque est structurellement ambiguë, l'ambiguïté est une information. Les traductions tranchent, souvent sans le dire. L'ONT restitue les lectures disponibles et laisse ouvert ce que l'hébreu laisse ouvert.", [
        "When a Hebrew construction is structurally ambiguous, the ambiguity is information. Translations decide, often without saying so. The ONT restores the available readings and leaves open what the Hebrew leaves open.",
        "Cuando una construcción hebrea es estructuralmente ambigua, la ambigüedad es una información. Las traducciones zanjan, a menudo sin decirlo. La ONT restituye las lecturas disponibles y deja abierto lo que el hebreo deja abierto.",
        "Wenn eine hebräische Konstruktion strukturell mehrdeutig ist, ist die Mehrdeutigkeit eine Information. Die Übersetzungen entscheiden, oft ohne es zu sagen. Die ONT stellt die verfügbaren Lesarten wieder her und lässt offen, was das Hebräische offenlässt.",
        "כשמבנה עברי עמום מעצם מבנהו, העמימות היא מידע. התרגומים מכריעים, לעיתים קרובות בלי לומר זאת. ה־ONT משחזר את הקריאות האפשריות ומשאיר פתוח את מה שהכתוב העברי משאיר פתוח.",
        "ヘブライ語の構文が構造的にあいまいなとき、そのあいまいさは一つの情報です。翻訳はしばしば、そうと言わずに決めてしまいます。ONTは可能な読みを復元し、ヘブライ語が開いたままにしているものを開いたままにします。",
        "当一个希伯来语结构在结构上就有歧义时，这歧义本身就是信息。译本往往不声不响就下了定论。ONT 复原可能的读法，希伯来语留着不定的，它也留着不定。",
    ]),
    // site
    ("Quarante-et-une étiquettes d'accessibilité sont posées, sur neuf fichiers. C'est insuffisant pour affirmer que les quatre tâches se font sans voir l'écran. Ce qui reste : étendre les étiquettes, puis tester l'application VoiceOver allumé, et publier le résultat ici.", [
        "Forty-one accessibility labels are in place, across nine files. That is not enough to claim that the four tasks can be done without seeing the screen. What remains: extend the labels, then test the app with VoiceOver on, and publish the result here.",
        "Hay cuarenta y una etiquetas de accesibilidad colocadas, en nueve archivos. Es insuficiente para afirmar que las cuatro tareas se hacen sin ver la pantalla. Lo que queda: ampliar las etiquetas, luego probar la aplicación con VoiceOver activado y publicar el resultado aquí.",
        "Einundvierzig Barrierefreiheits-Labels sind gesetzt, verteilt auf neun Dateien. Das reicht nicht, um zu behaupten, dass sich die vier Aufgaben ohne Blick auf den Bildschirm erledigen lassen. Was bleibt: die Labels erweitern, dann die App mit eingeschaltetem VoiceOver testen und das Ergebnis hier veröffentlichen.",
        "ארבעים ואחת תוויות נגישות הוצבו, בתשעה קבצים. זה לא מספיק כדי לטעון שאפשר לבצע את ארבע המשימות בלי לראות את המסך. מה שנותר: להרחיב את התוויות, לבדוק את האפליקציה כש־VoiceOver פועל, ולפרסם כאן את התוצאה.",
        "アクセシビリティラベルは、9つのファイルに41個設定しています。これでは、画面を見ずに4つのタスクを行えるとは言えません。残る作業は、ラベルを増やし、VoiceOverをオンにしてアプリをテストし、その結果をここで公開することです。",
        "目前在九个文件中设置了四十一个无障碍标签。这还不足以断言四项任务可以在不看屏幕的情况下完成。接下来要做的是：扩充标签，然后在开启 VoiceOver 的状态下测试应用，并在此公布结果。",
    ]),
    // site
    ("Quatre règles gouvernent ce que ces niveaux ont le droit de porter, et ce sont elles qui empêchent la restitution de devenir un commentaire.", [
        "Four rules govern what these levels are allowed to carry, and it is they that keep the restoration from becoming a commentary.",
        "Cuatro reglas gobiernan lo que estos niveles tienen derecho a llevar, y son ellas las que impiden que la restitución se convierta en un comentario.",
        "Vier Regeln bestimmen, was diese Ebenen tragen dürfen, und sie verhindern, dass die Wiederherstellung zum Kommentar wird.",
        "ארבעה כללים קובעים מה מותר לרמות האלה לשאת, והם שמונעים מן השחזור להפוך לפירוש.",
        "これらの層が何を担ってよいかは、四つの規則が定めています。そして復元が注釈になってしまうのを防いでいるのは、この規則です。",
        "四条规则规定这些层次有权承载什么，正是它们防止复原变成注释。",
    ]),
    // site
    ("Quelque chose s'est mal passé de notre côté. Réessayez.", [
        "Something went wrong on our side. Try again.",
        "Algo salió mal de nuestro lado. Inténtelo de nuevo.",
        "Bei uns ist etwas schiefgelaufen. Versuchen Sie es erneut.",
        "משהו השתבש אצלנו. נסו שוב.",
        "こちら側で問題が発生しました。もう一度お試しください。",
        "我们这边出了点问题。请重试。",
    ]),
    // app
    ("Qui porte quel droit", [
        "Who holds which right",
        "Quién tiene qué permiso",
        "Wer welches Recht hat",
        "מי מחזיק באיזו הרשאה",
        "誰がどの権限を持つか",
        "谁拥有哪项权限",
    ]),
    // site
    ("Qui traduit", [
        "Who translates",
        "Quién traduce",
        "Wer übersetzt",
        "מי מתרגם",
        "誰が訳しているか",
        "谁在翻译",
    ]),
    // site
    ("Ramener ce qui a été perdu depuis d'anciens temps — les choses dont le monde n'a même pas conscience qu'il ne sait pas.", [
        "To bring back what has been lost since ancient times — the things the world is not even aware it does not know.",
        "Traer de vuelta lo que se perdió desde tiempos antiguos — las cosas que el mundo ni siquiera es consciente de no saber.",
        "Zurückbringen, was seit alten Zeiten verloren ist — die Dinge, von denen die Welt nicht einmal weiß, dass sie sie nicht weiß.",
        "להשיב את מה שאבד מימי קדם – את הדברים שהעולם אינו מודע אפילו לכך שאינו יודע אותם.",
        "古の時代から失われたものを取り戻すこと — 世界が、自分の知らないことにさえ気づいていないものを。",
        "把自古以来失落的带回来——那些世界甚至没有意识到自己不知道的东西。",
    ]),
    // site
    ("Rapports calculés sur la palette réelle, et **recalculés pour cette page** avant d'y être écrits :", [
        "Ratios calculated on the real palette, and **recalculated for this page** before being written here:",
        "Proporciones calculadas sobre la paleta real, y **recalculadas para esta página** antes de escribirse aquí:",
        "Verhältnisse, berechnet auf der echten Palette und **für diese Seite neu berechnet**, bevor sie hier stehen:",
        "יחסים שחושבו על הפלטה האמיתית, ו**חושבו מחדש עבור הדף הזה** לפני שנכתבו בו:",
        "実際のパレットで計算し、ここに記す前に**このページのために再計算した**比率です：",
        "以下比值基于实际配色计算，并在写入前**为本页重新计算**过：",
    ]),
    // app
    ("Rechercher", [
        "Search",
        "Buscar",
        "Suchen",
        "חיפוש",
        "検索",
        "搜索",
    ]),
    // site
    ("Rechercher dans le corpus", [
        "Search the corpus",
        "Buscar en el corpus",
        "Im Korpus suchen",
        "חיפוש בקורפוס",
        "コーパスを検索",
        "在语料中搜索",
    ]),
    // site
    ("Rechercher dans le corpus hébreu", [
        "Search the Hebrew corpus",
        "Buscar en el corpus hebreo",
        "Im hebräischen Korpus suchen",
        "חיפוש בקורפוס העברי",
        "ヘブライ語コーパスを検索",
        "在希伯来语料中搜索",
    ]),
    // site
    ("Rechercher dans le lexique", [
        "Search the lexicon",
        "Buscar en el léxico",
        "Im Lexikon suchen",
        "חיפוש בלקסיקון",
        "語彙を検索",
        "在词汇中搜索",
    ]),
    // site
    ("Regardez ce que vous pouvez constater. Personne n'a jamais rencontré une essence. On rencontre des choses qui tiennent un rôle, ou qui ont cessé de le tenir. Un cœur est un cœur parce qu'il bat. Une eau est potable par ce qu'elle fait. Une monnaie vaut par ce qu'elle permet, une loi par ce qu'elle ordonne, un outil par ce qu'il accomplit. Retirez la fonction et il ne reste pas une substance nue : il reste un débris, et l'on change son nom.", [
        "Look at what you can observe. No one has ever met an essence. One meets things that hold a role, or that have stopped holding it. A heart is a heart because it beats. Water is drinkable by what it does. A currency is worth what it allows, a law what it orders, a tool what it accomplishes. Remove the function and what remains is not a bare substance: what remains is debris, and its name changes.",
        "Mire lo que puede constatar. Nadie se ha encontrado jamás con una esencia. Uno se encuentra con cosas que desempeñan un papel, o que han dejado de desempeñarlo. Un corazón es un corazón porque late. Un agua es potable por lo que hace. Una moneda vale por lo que permite, una ley por lo que ordena, una herramienta por lo que cumple. Retire la función y no queda una sustancia desnuda: queda un desecho, y se le cambia el nombre.",
        "Sehen Sie sich an, was Sie feststellen können. Niemand ist je einer Essenz begegnet. Man begegnet Dingen, die eine Rolle innehaben oder aufgehört haben, sie innezuhaben. Ein Herz ist ein Herz, weil es schlägt. Wasser ist trinkbar durch das, was es tut. Eine Münze gilt durch das, was sie ermöglicht, ein Gesetz durch das, was es anordnet, ein Werkzeug durch das, was es vollbringt. Nehmen Sie die Funktion weg, und es bleibt keine nackte Substanz: Es bleibt ein Trümmerstück, und man gibt ihm einen anderen Namen.",
        "הביטו במה שאפשר לבדוק בעצמכם. אף אחד לא פגש מעולם מהות. פוגשים דברים שממלאים תפקיד, או שחדלו למלא אותו. לב הוא לב כי הוא פועם. מים ראויים לשתייה בזכות מה שהם עושים. מטבע שווה בזכות מה שהוא מאפשר, חוק בזכות מה שהוא מצווה, כלי בזכות מה שהוא מבצע. הסירו את התפקיד, ולא נשארת סובסטנציה עירומה: נשאר שבר, ומחליפים לו את השם.",
        "自分で確かめられることを見てください。本質に出会った人は誰もいません。出会うのは、役割を担っているもの、あるいは担うのをやめたものです。心臓は打つから心臓です。水は、それがすることによって飲めます。貨幣はそれが可能にすることで、法はそれが命じることで、道具はそれが成し遂げることで価値を持ちます。機能を取り去ると、裸の実体が残るのではありません。残骸が残り、人はその名を変えます。",
        "看看你自己能确认的。从没有人遇见过一个本质。人遇见的是担当着某个角色、或已不再担当的东西。心脏是心脏，因为它跳动。水能喝，是因为它所起的作用。钱币的价值在于它使什么成为可能，法律在于它规定什么，工具在于它完成什么。拿掉功能，剩下的不是一个赤裸的实体：剩下的是残骸，人们就给它换个名字。",
    ]),
    // app
    ("Registre des droits", [
        "Rights registry",
        "Registro de permisos",
        "Rechteregister",
        "מרשם ההרשאות",
        "権限の登録簿",
        "权限登记册",
    ]),
    // app
    ("Reprendre", [
        "Resume",
        "Continuar",
        "Weiterlesen",
        "המשך קריאה",
        "続きを読む",
        "继续阅读",
    ]),
    // site
    ("Restituer n'est donc pas un travail d'archive. C'est un redressement. Et quand le cadre est remis d'aplomb, le texte cesse d'être obscur — il devient cohérent de bout en bout, ce qu'aucune lecture en substance ne parvient à le rendre.", [
        "Restoring is therefore not archival work. It is a straightening. And when the frame is set upright again, the text stops being obscure — it becomes coherent from end to end, which no reading in terms of substance manages to make it.",
        "Restituir no es, pues, un trabajo de archivo. Es un enderezamiento. Y cuando el marco vuelve a estar a plomo, el texto deja de ser oscuro — se vuelve coherente de principio a fin, cosa que ninguna lectura en términos de sustancia logra.",
        "Wiederherstellen ist also keine Archivarbeit. Es ist ein Geraderichten. Und wenn der Rahmen wieder im Lot ist, hört der Text auf, dunkel zu sein — er wird durchgehend stimmig, was keine Lektüre in Substanzbegriffen aus ihm zu machen vermag.",
        "השחזור אינו אפוא עבודת ארכיון. זה יישור. וכשהמסגרת מוחזרת למקומה, הכתוב חדל להיות סתום – הוא נעשה קוהרנטי מתחילתו ועד סופו, דבר שאף קריאה של סובסטנציה אינה מצליחה לעשות.",
        "だから復元は、古文書の仕事ではありません。立て直しです。そして枠組みがまっすぐに戻されると、本文は分かりにくいものであることをやめ、始めから終わりまで一貫したものになります — 実体で読むどんな読み方も、そうすることはできません。",
        "所以复原不是档案工作。它是扶正。框架一被扶正，文本就不再晦涩——它从头到尾都连贯一致，这是任何从实体出发的读法都做不到的。",
    ]),
    // site
    ("Restituer un cadre demande plus qu'un bon vocabulaire. Le lecteur français ne possède pas les réalités hébraïques en tête, et une traduction sur une seule ligne doit choisir entre dire le texte et l'expliquer. L'ONT refuse ce choix : elle sépare les niveaux au lieu de les fondre.", [
        "Restoring a frame takes more than good vocabulary. The English-speaking reader does not carry Hebrew realities in mind, and a translation on a single line must choose between saying the text and explaining it. The ONT refuses that choice: it separates the levels instead of merging them.",
        "Restituir un marco exige más que un buen vocabulario. El lector hispanohablante no tiene en la cabeza las realidades hebreas, y una traducción en una sola línea debe elegir entre decir el texto y explicarlo. La ONT rechaza esa elección: separa los niveles en lugar de fundirlos.",
        "Einen Rahmen wiederherzustellen verlangt mehr als einen guten Wortschatz. Der deutschsprachige Leser hat die hebräischen Wirklichkeiten nicht im Kopf, und eine Übersetzung auf einer einzigen Zeile muss wählen, ob sie den Text sagt oder erklärt. Die ONT verweigert diese Wahl: Sie trennt die Ebenen, statt sie zu verschmelzen.",
        "שחזור של מסגרת דורש יותר מאוצר מילים טוב. הקורא הצרפתי אינו נושא בראשו את המציאויות העבריות, ותרגום על שורה אחת חייב לבחור בין לומר את הכתוב לבין להסביר אותו. ה־ONT מסרב לבחירה הזאת: הוא מפריד בין הרמות במקום להתיך אותן.",
        "枠組みを復元するには、よい語彙だけでは足りません。日本の読者はヘブライの現実を頭の中に持っておらず、一行だけの翻訳は、本文を言うか、それを説明するかを選ばなければなりません。ONTはこの選択を拒みます。層を溶かし合わせる代わりに、分けるのです。",
        "复原一个框架，光有好词汇是不够的。中文读者脑中没有希伯来的那些实在，而只排一行的译本，必须在说出文本和解释文本之间二选一。ONT 拒绝这个选择：它把层次分开，而不是把它们熔在一起。",
    ]),
    // site
    ("Restitution", [
        "Restitution",
        "Restitución",
        "Wiedergabe",
        "שחזור",
        "復元",
        "复原",
    ]),
    // app
    ("Retirer", [
        "Remove",
        "Quitar",
        "Entfernen",
        "הסרה",
        "外す",
        "移除",
    ]),
    // site
    ("Retirer définitivement", [
        "Remove for good",
        "Quitar definitivamente",
        "Endgültig entfernen",
        "הסרה לצמיתות",
        "完全に削除",
        "永久移除",
    ]),
    // app
    ("Retirer le surlignage", [
        "Remove highlight",
        "Quitar el resaltado",
        "Markierung entfernen",
        "הסרת ההדגשה",
        "ハイライトを削除",
        "移除高亮",
    ]),
    // app
    ("Retour", [
        "Back",
        "Atrás",
        "Zurück",
        "חזרה",
        "戻る",
        "返回",
    ]),
    // site
    ("Revenir à l'accueil", [
        "Back to home",
        "Volver al inicio",
        "Zur Startseite",
        "חזרה לדף הבית",
        "ホームに戻る",
        "返回首页",
    ]),
    // site
    ("Rien de ce que vous lisez n'est transmis — ni le passage, ni l'heure, ni la fréquence. La notification est **la même pour tout le monde** : il n'y a pas de ciblage, et il ne peut pas y en avoir.", [
        "Nothing you read is transmitted — not the passage, not the time, not the frequency. The notification is **the same for everyone**: there is no targeting, and there cannot be.",
        "Nada de lo que usted lee se transmite — ni el pasaje, ni la hora, ni la frecuencia. La notificación es **la misma para todos**: no hay segmentación, y no puede haberla.",
        "Nichts von dem, was Sie lesen, wird übertragen — weder die Stelle noch die Uhrzeit noch die Häufigkeit. Die Benachrichtigung ist **für alle gleich**: Es gibt keine Zielgruppenausrichtung, und es kann keine geben.",
        "דבר ממה שאתם קוראים אינו מועבר — לא הקטע, לא השעה ולא התדירות. ההתראה **זהה לכולם**: אין פילוח, ולא יכול להיות.",
        "読んでいる内容は何も送信されません。箇所も、時刻も、頻度もです。通知は**全員に同じもの**が届きます。ターゲティングはなく、ありえません。",
        "您阅读的任何内容都不会被传送——无论是段落、时间还是频率。通知**对所有人都相同**：没有定向推送，也不可能有。",
    ]),
    // site
    ("Rien n'est d'ailleurs perdu : le mot reste, sa translittération et son hébreu sont donnés, et la glose dit ce qu'il porte. Le lecteur reçoit davantage que dans une traduction ordinaire — il reçoit aussi de quoi vérifier.", [
        "Nothing is lost, moreover: the word remains, its transliteration and its Hebrew are given, and the gloss says what it carries. The reader receives more than in an ordinary translation — he also receives the means to verify.",
        "Por lo demás, nada se pierde: la palabra queda, se dan su transliteración y su hebreo, y la glosa dice lo que lleva. El lector recibe más que en una traducción ordinaria — recibe también con qué verificar.",
        "Verloren geht übrigens nichts: Das Wort bleibt, seine Transliteration und sein Hebräisch werden gegeben, und die Glosse sagt, was es trägt. Der Leser erhält mehr als in einer gewöhnlichen Übersetzung — er erhält auch die Mittel, nachzuprüfen.",
        "שום דבר אינו הולך לאיבוד: המילה נשארת, התעתיק שלה והאותיות העבריות שלה ניתנים, והביאור אומר מה היא נושאת. הקורא מקבל יותר מאשר בתרגום רגיל – הוא מקבל גם את מה שצריך כדי לבדוק.",
        "そもそも何も失われていません。語は残り、その翻字とヘブライ文字が示され、注解がその担うものを言います。読み手は普通の翻訳より多くを受け取ります — 確かめるための手立てまで受け取るのです。",
        "况且什么也没有丢失：词留着，它的音译和希伯来原文都给出了，注解说出它承载什么。读者得到的比一般译本更多——他还得到了查证的依据。",
    ]),
    // site
    ("Rien pour « {0} ». Le corpus compte {1} livres sur {2} : ce mot est peut-être dans un livre qui n'est pas encore traduit.", [
        "Nothing for “{0}”. The corpus holds {1} books out of {2}: this word may be in a book not yet translated.",
        "Nada para «{0}». El corpus cuenta con {1} libros de {2}: esta palabra quizá esté en un libro aún no traducido.",
        "Nichts für „{0}“. Das Korpus umfasst {1} von {2} Büchern: Dieses Wort steht vielleicht in einem noch nicht übersetzten Buch.",
        "אין תוצאות עבור ״{0}״. בקורפוס {1} ספרים מתוך {2}: ייתכן שהמילה נמצאת בספר שעוד לא תורגם.",
        "「{0}」は見つかりませんでした。コーパスには{2}書のうち{1}書が入っています。この語は、まだ翻訳されていない書にあるのかもしれません。",
        "没有找到「{0}」。语料目前收录 {2} 卷中的 {1} 卷：这个词也许在尚未译出的书卷中。",
    ]),
    // app
    ("Rien à lire pour l'instant", [
        "Nothing to read yet",
        "Nada que leer por ahora",
        "Noch nichts zu lesen",
        "אין עדיין מה לקרוא",
        "まだ読めるものはありません",
        "暂时没有可读的内容",
    ]),
    // app
    ("Réglages de lecture", [
        "Reading settings",
        "Ajustes de lectura",
        "Leseeinstellungen",
        "הגדרות קריאה",
        "読書設定",
        "阅读设置",
    ]),
    // site
    ("S'y ajoute une décision qui surprend souvent : les noms propres restent hébreux. ==Qayin== et non Caïn, ==Noaḥ== et non Noé, ==Mitsřayim== et non Égypte. Ce n'est pas une coquetterie : un nom hébreu est sémantiquement chargé, son étymologie fait partie du récit, et le texte joue constamment dessus. Traduire le nom efface l'argument.", [
        "Added to this is a decision that often surprises: proper names stay Hebrew. ==Qayin== and not Cain, ==Noaḥ== and not Noah, ==Mitsřayim== and not Egypt. This is not affectation: a Hebrew name is semantically loaded, its etymology is part of the story, and the text constantly plays on it. Translating the name erases the argument.",
        "A ello se suma una decisión que a menudo sorprende: los nombres propios siguen siendo hebreos. ==Qayin== y no Caín, ==Noaḥ== y no Noé, ==Mitsřayim== y no Egipto. No es una coquetería: un nombre hebreo está cargado semánticamente, su etimología forma parte del relato, y el texto juega constantemente con ella. Traducir el nombre borra el argumento.",
        "Dazu kommt eine Entscheidung, die oft überrascht: Die Eigennamen bleiben hebräisch. ==Qayin== und nicht Kain, ==Noaḥ== und nicht Noah, ==Mitsřayim== und nicht Ägypten. Das ist keine Koketterie: Ein hebräischer Name ist semantisch geladen, seine Etymologie gehört zur Erzählung, und der Text spielt ständig damit. Den Namen zu übersetzen löscht das Argument.",
        "בתרגום לצרפתית נוספת החלטה שמפתיעה לעיתים קרובות: השמות הפרטיים נשארים עבריים. ==קין== ולא Caïn, ו־==נח== ולא Noé, ו־==מצרים== ולא Égypte. אין זו גנדרנות: שם עברי טעון משמעות, האטימולוגיה שלו היא חלק מן הסיפור, והכתוב משחק בה בלי הרף. לתרגם את השם פירושו למחוק את הטיעון.",
        "そこに、しばしば驚かれる決定が加わります。固有名詞はヘブライ語のままです。カインではなく==Qayin==（ʿカイィン）、ノアではなく==Noaḥ==（ノァʿㇵ）、エジプトではなく==Mitsřayim==（ミツライィㇺ）。これは気取りではありません。ヘブライの名は意味を帯びていて、その語源は物語の一部であり、本文は絶えずそれで言葉遊びをしています。名を訳せば、論証が消えます。",
        "此外还有一个常常令人意外的决定：专有名词保留希伯来语。是 ==Qayin==（喀易恩） 而不是该隐，是 ==Noaḥ==（诺娅合） 而不是挪亚，是 ==Mitsřayim==（米茨喇易姆） 而不是埃及。这不是故作姿态：一个希伯来名字带着意义，它的词源是故事的一部分，文本不断在上面做文章。把名字译掉，论证就消失了。",
    ]),
    // site
    ("Sans compte, **rien ne quitte votre appareil**. La lecture, les surlignages, les notes et le rappel quotidien fonctionnent hors ligne. Le verset du jour est calculé à partir de la date, pas demandé à un serveur.", [
        "Without an account, **nothing leaves your device**. Reading, highlights, notes and the daily reminder work offline. The verse of the day is computed from the date, not requested from a server.",
        "Sin cuenta, **nada sale de su dispositivo**. La lectura, los resaltados, las notas y el recordatorio diario funcionan sin conexión. El versículo del día se calcula a partir de la fecha, no se pide a un servidor.",
        "Ohne Konto **verlässt nichts Ihr Gerät**. Lesen, Markierungen, Notizen und die tägliche Erinnerung funktionieren offline. Der Vers des Tages wird aus dem Datum berechnet, nicht von einem Server abgefragt.",
        "בלי חשבון, **דבר אינו יוצא מהמכשיר שלכם**. הקריאה, הסימונים, ההערות והתזכורת היומית פועלים בלי חיבור לרשת. פסוק היום מחושב לפי התאריך, ואינו מתבקש משרת.",
        "アカウントがなければ、**端末の外には何も出ません**。閲覧、マーカー、メモ、毎日のリマインダーはオフラインで動きます。今日の聖句は日付から計算され、サーバーに問い合わせることはありません。",
        "没有账户时，**任何数据都不会离开您的设备**。阅读、划重点、笔记和每日提醒都可离线使用。每日经文根据日期计算，而不是向服务器索取。",
    ]),
    // app
    ("Sans empattement, franche", [
        "Sans serif, straightforward",
        "Sin serifa, franca",
        "Serifenlos, geradlinig",
        "ללא תגים, ישירה",
        "サンセリフ、率直",
        "无衬线，直率",
    ]),
    // app
    ("Sans empattement, nette et légère", [
        "Sans serif, crisp and light",
        "Sin serifa, nítida y ligera",
        "Serifenlos, klar und leicht",
        "ללא תגים, חדה וקלה",
        "サンセリフ、明快で軽やか",
        "无衬线，清晰轻盈",
    ]),
    // app
    ("Sans empattement, ronde", [
        "Sans serif, rounded",
        "Sin serifa, redondeada",
        "Serifenlos, rund",
        "ללא תגים, מעוגלת",
        "サンセリフ、丸みのある",
        "无衬线，圆润",
    ]),
    // site
    ("Se connecter avec une passkey", [
        "Sign in with a passkey",
        "Iniciar sesión con una llave de acceso",
        "Mit einem Passkey anmelden",
        "התחברות עם מפתח גישה",
        "パスキーでサインイン",
        "使用通行密钥登录",
    ]),
    // app
    ("Se déconnecter", [
        "Sign out",
        "Cerrar sesión",
        "Abmelden",
        "התנתקות",
        "サインアウト",
        "退出登录",
    ]),
    // app
    ("Seules ces deux fontes posent la voyelle et l'accent de cantillation côte à côte sous une même lettre.", [
        "Only these two fonts set the vowel and the cantillation mark side by side under the same letter.",
        "Solo estas dos fuentes colocan la vocal y el acento de cantilación uno junto a otro bajo una misma letra.",
        "Nur diese beiden Schriften setzen Vokal und Kantillationszeichen unter demselben Buchstaben nebeneinander.",
        "רק שני הגופנים האלה מציבים את הניקוד ואת הטעם זה לצד זה מתחת לאותה אות.",
        "同じ文字の下で母音記号とカンティレーション記号を並べて置けるのは、この2書体だけです。",
        "只有这两种字体能将同一字母下的元音符号与诵读符号并排放置。",
    ]),
    // app
    ("Shemot", [
        "Shemot",
        "Shemot",
        "Shemot",
        "שמות",
        "シェモート",
        "谢莫特",
    ]),
    // site
    ("Shəʾōl", [
        "Shəʾōl",
        "Shəʾōl",
        "Shəʾōl",
        "Shəʾōl",
        "Shəʾōl（シェ˘オーㇽ゚）",
        "Shəʾōl（舍奥¯勒）",
    ]),
    // site
    ("Si cette valeur vous gêne, les deux peaux sombres tiennent 9,83 et 10,42 — et le dire ici sert à ce que vous sachiez quoi choisir.", [
        "If this value bothers you, the two dark themes reach 9.83 and 10.42 — and saying so here is so that you know what to choose.",
        "Si este valor le molesta, los dos temas oscuros alcanzan 9,83 y 10,42 — y decirlo aquí sirve para que sepa qué elegir.",
        "Wenn Sie dieser Wert stört: Die zwei dunklen Designs erreichen 9,83 und 10,42 — und es hier zu sagen, dient dazu, dass Sie wissen, was Sie wählen können.",
        "אם הערך הזה מפריע לכם, שתי ערכות המראה הכהות עומדות על 9.83 ועל 10.42 — ואנחנו אומרים את זה כאן כדי שתדעו מה לבחור.",
        "この値が見づらい場合、2つのダークスキンは9.83と10.42です——ここに書くのは、どれを選べばよいかわかるようにするためです。",
        "如果这个数值让您不适，两种深色外观分别达到 9.83 和 10.42——写在这里，是为了让您知道该选哪种。",
    ]),
    // site
    ("Si quelque chose vous bloque", [
        "If something blocks you",
        "Si algo le bloquea",
        "Wenn Sie etwas blockiert",
        "אם משהו חוסם אתכם",
        "何かが妨げになっている場合",
        "如果有什么阻碍了您",
    ]),
    // site
    ("Si quelque chose vous bloque, écrivez à [contact@ontbible.com](mailto:contact@ontbible.com). Dites ce que vous utilisiez et ce qui n'a pas marché. Un blocage d'accessibilité passe avant le reste.", [
        "If something blocks you, write to [contact@ontbible.com](mailto:contact@ontbible.com). Say what you were using and what did not work. An accessibility blocker comes before everything else.",
        "Si algo le bloquea, escriba a [contact@ontbible.com](mailto:contact@ontbible.com). Diga qué estaba usando y qué no funcionó. Un bloqueo de accesibilidad pasa por delante de todo lo demás.",
        "Wenn Sie etwas blockiert, schreiben Sie an [contact@ontbible.com](mailto:contact@ontbible.com). Sagen Sie, was Sie benutzt haben und was nicht funktioniert hat. Ein Barrierefreiheitsproblem geht allem anderen vor.",
        "אם משהו חוסם אתכם, כתבו אל [contact@ontbible.com](mailto:contact@ontbible.com). ספרו במה השתמשתם ומה לא עבד. חסם נגישות קודם לכל השאר.",
        "何かが妨げになっている場合は、[contact@ontbible.com](mailto:contact@ontbible.com)までご連絡ください。何を使っていて、何がうまくいかなかったかをお書きください。アクセシビリティの問題は、ほかの何よりも優先します。",
        "如果有什么阻碍了您，请写信至 [contact@ontbible.com](mailto:contact@ontbible.com)。请说明您当时在用什么，以及哪里出了问题。无障碍方面的障碍优先于其他一切。",
    ]),
    // site
    ("Si vous l'activez, l'app envoie à La Bible ONT **un identifiant d'appareil fourni par Apple** — un jeton, et rien d'autre. Il permet à Apple de vous livrer une notification au moment où un texte paraît.", [
        "If you turn it on, the app sends ONT Bible **a device identifier provided by Apple** — a token, and nothing else. It lets Apple deliver a notification to you when a text is published.",
        "Si lo activa, la aplicación envía a La Biblia ONT **un identificador de dispositivo proporcionado por Apple** — un token, y nada más. Permite a Apple entregarle una notificación en el momento en que se publica un texto.",
        "Wenn Sie sie einschalten, sendet die App an die ONT-Bibel **eine von Apple bereitgestellte Gerätekennung** — ein Token, sonst nichts. Damit kann Apple Ihnen eine Benachrichtigung zustellen, sobald ein Text erscheint.",
        "כשמפעילים את ההגדרה, האפליקציה שולחת אל התנ״ך ONT **מזהה מכשיר שמספקת Apple** — אסימון, ותו לא. הוא מאפשר ל־Apple למסור התראה ברגע שטקסט מתפרסם.",
        "この設定をオンにすると、アプリはONT聖書に**Appleが発行する端末識別子**を送ります。トークンだけで、それ以外は何も送りません。これにより、本文が公開された時点で、Appleが通知を届けられます。",
        "如果您开启此设置，应用会向 ONT圣经发送**一个由 Apple 提供的设备标识符**——一个令牌，别无其他。它让 Apple 能在有文本发布时向您推送通知。",
    ]),
    // site
    ("Signaler une faute dans le texte", [
        "Report an error in the text",
        "Señalar un error en el texto",
        "Einen Fehler im Text melden",
        "דיווח על טעות בנוסח",
        "本文の誤りを報告する",
        "报告文本中的错误",
    ]),
    // site
    ("Signaler une faute, poser une question, demander l'effacement de ses données — où écrire et quoi attendre.", [
        "Report an error, ask a question, request the erasure of your data — where to write and what to expect.",
        "Señalar un error, hacer una pregunta, solicitar el borrado de sus datos — dónde escribir y qué esperar.",
        "Einen Fehler melden, eine Frage stellen, die Löschung Ihrer Daten verlangen — wohin Sie schreiben und was Sie erwarten können.",
        "לדווח על טעות, לשאול שאלה, לבקש מחיקת נתונים — לאן לכתוב ולמה לצפות.",
        "誤りの報告、質問、データ削除の依頼。どこに連絡し、何を期待できるかをまとめています。",
        "报告错误、提出问题、要求删除个人数据——写信到哪里，可以期待什么。",
    ]),
    // app
    ("Slavon", [
        "Church Slavonic",
        "Eslavo eclesiástico",
        "Kirchenslawisch",
        "סלאבית כנסייתית",
        "教会スラヴ語",
        "教会斯拉夫文",
    ]),
    // app
    ("Slots rédigés", [
        "Slots written",
        "Espacios redactados",
        "Verfasste Slots",
        "משבצות שנכתבו",
        "執筆済みの枠",
        "已撰写的位置",
    ]),
    // app
    ("Sombre", [
        "Dark",
        "Oscuro",
        "Dunkel",
        "כהה",
        "ダーク",
        "深色",
    ]),
    // site
    ("Son", [
        "Sound",
        "Sonido",
        "Ton",
        "צליל",
        "音",
        "声音",
    ]),
    // site
    ("Son coupé", [
        "Sound off",
        "Sonido apagado",
        "Ton aus",
        "צליל כבוי",
        "消音",
        "已静音",
    ]),
    // site
    ("Son nom est l'hellénisation. Et il faut d'emblée défaire l'image qu'on s'en fait : ce n'est pas une invasion culturelle imposée à un peuple qui résiste. C'est une adoption. Après Alexandre, le grec n'est pas la langue de l'occupant — c'est celle de la réussite. On l'apprend pour commercer, pour plaider, pour être lu. Le monde entier veut y entrer, et une partie de ==Yəhūdāh== — la Judée — la première.", [
        "Its name is Hellenization. And the image people have of it must be undone at once: it is not a cultural invasion imposed on a resisting people. It is an adoption. After Alexander, Greek is not the language of the occupier — it is the language of success. People learn it to trade, to plead, to be read. The whole world wants in, and part of ==Yəhūdāh== — Judea — first of all.",
        "Su nombre es la helenización. Y hay que deshacer de entrada la imagen que se tiene de ella: no es una invasión cultural impuesta a un pueblo que resiste. Es una adopción. Después de Alejandro, el griego no es la lengua del ocupante — es la del éxito. Se aprende para comerciar, para pleitear, para ser leído. El mundo entero quiere entrar en ella, y una parte de ==Yəhūdāh== — Judea — la primera.",
        "Ihr Name ist Hellenisierung. Und man muss gleich das Bild zerstören, das man sich von ihr macht: Sie ist keine kulturelle Invasion, die einem widerstrebenden Volk aufgezwungen wird. Sie ist eine Übernahme. Nach Alexander ist das Griechische nicht die Sprache des Besatzers — es ist die des Erfolgs. Man lernt es, um Handel zu treiben, um vor Gericht zu sprechen, um gelesen zu werden. Die ganze Welt will hinein, und ein Teil von ==Yəhūdāh== — Judäa — als Erster.",
        "שמה ההתייוונות. וצריך לפרק מיד את התמונה המקובלת עליה: אין זו פלישה תרבותית שנכפתה על עם שמתנגד. זה אימוץ. אחרי אלכסנדר, היוונית אינה שפת הכובש – היא שפת ההצלחה. לומדים אותה כדי לסחור, כדי לטעון בבית המשפט, כדי שיקראו אותך. העולם כולו רוצה להיכנס אליה, וחלק מ־==יהודה== – יהודה – ראשון לכולם.",
        "その名はヘレニズム化です。そしてまず、それについての思い込みを解いておかなければなりません。これは、抵抗する民に押しつけられた文化の侵略ではありません。採用です。アレクサンドロスの後、ギリシア語は占領者の言語ではありません — 成功者の言語です。商売のため、弁論のため、読まれるために、人はそれを学びます。世界中がそこに入りたがり、==Yəhūdāh==（イェ˘フーダー） — ユダヤ — の一部は、真っ先にそうしました。",
        "它的名字是希腊化。首先得拆掉人们对它的想象：这不是强加在一个抗拒的民族身上的文化入侵。这是一种采纳。亚历山大之后，希腊语不是占领者的语言——而是成功者的语言。人们学它，为了做生意，为了打官司，为了被人读。全世界都想进去，而 ==Yəhūdāh==（耶胡¯达¯°）——犹太——的一部分人抢在最前头。",
    ]),
    // site
    ("Sortie depuis sur iPhone et iPad. Sur Mac, pas encore.", [
        "Since released on iPhone and iPad. Not yet on Mac.",
        "Publicada después en iPhone y iPad. Todavía no en el Mac.",
        "Inzwischen für iPhone und iPad erschienen. Für den Mac noch nicht.",
        "יצאה מאז ל-iPhone ול-iPad. ל-Mac עדיין לא.",
        "その後 iPhone と iPad で公開されました。Mac 版はまだです。",
        "之后已在 iPhone 和 iPad 上发布，Mac 版尚未发布。",
    ]),
    // site
    ("Sortie depuis sur l'App Store.", [
        "Since released on the App Store.",
        "Publicada después en el App Store.",
        "Inzwischen im App Store erschienen.",
        "מאז שוחררה ב־App Store.",
        "その後App Storeで公開されました。",
        "此后已在 App Store 上架。",
    ]),
    // site
    ("Sous Ptolémée II, la ==Tōřāh== est traduite en grec à Alexandrie. Le reste suivra au siècle suivant. Ce n'est ni une trahison ni une négligence : c'est une nécessité. Un peuple entier ne comprend plus le texte qui le constitue, et il fallait qu'il l'entende.", [
        "Under Ptolemy II, the ==Tōřāh== is translated into Greek in Alexandria. The rest will follow in the next century. It is neither a betrayal nor a negligence: it is a necessity. An entire people no longer understands the text that constitutes it, and it had to hear it.",
        "Bajo Ptolomeo II, la ==Tōřāh== se traduce al griego en Alejandría. El resto seguirá en el siglo siguiente. No es ni una traición ni una negligencia: es una necesidad. Un pueblo entero ya no comprende el texto que lo constituye, y era necesario que lo oyera.",
        "Unter Ptolemaios II. wird die ==Tōřāh== in Alexandria ins Griechische übersetzt. Der Rest folgt im nächsten Jahrhundert. Das ist weder Verrat noch Nachlässigkeit: Es ist eine Notwendigkeit. Ein ganzes Volk versteht den Text nicht mehr, der es konstituiert, und es musste ihn hören.",
        "בימי תלמי השני מתורגמת ה־==תורה== ליוונית באלכסנדריה. השאר יבוא במאה שאחריה. אין זו בגידה ואין זו רשלנות: זה הכרח. ציבור שלם כבר אינו מבין את הכתוב שמכונן אותו, והיה עליו לשמוע אותו.",
        "プトレマイオス2世のもと、アレクサンドリアで==Tōřāh==（トーラー）がギリシア語に訳されます。残りは次の世紀に続きます。それは裏切りでも怠慢でもありません。必要だったのです。一つの民全体が、自分を形づくる本文をもう理解できなくなっていて、それを聞き取れるようにしなければならなかったのです。",
        "在托勒密二世治下，==Tōřāh==（托¯喇¯°） 在亚历山大城被译成希腊语。其余部分在下一个世纪陆续译出。这既不是背叛，也不是疏忽：这是必需。一整个民族已经读不懂构成它的那部文本，必须让它听得懂。",
    ]),
    // app
    ("Supprimer mon compte", [
        "Delete my account",
        "Eliminar mi cuenta",
        "Mein Konto löschen",
        "מחיקת החשבון שלי",
        "アカウントを削除",
        "删除我的账户",
    ]),
    // site
    ("Sur Mac, le réglage système de taille de texte d'iOS n'existe pas — c'est le curseur de l'application qui s'en charge, et il fonctionne des deux côtés. L'application y ajoute son propre réglage d'échelle d'interface, au clavier.", [
        "On Mac, the iOS system text size setting does not exist — the app's slider takes care of it, and it works on both. The app adds its own interface scale setting, from the keyboard.",
        "En Mac, el ajuste de tamaño de texto del sistema de iOS no existe — el control deslizante de la aplicación se encarga de ello, y funciona en ambos. La aplicación añade su propio ajuste de escala de interfaz, con el teclado.",
        "Auf dem Mac gibt es die Systemeinstellung für die Textgröße von iOS nicht — der Schieberegler der App übernimmt das, und er funktioniert auf beiden. Die App ergänzt eine eigene Einstellung für die Skalierung der Oberfläche, per Tastatur.",
        "ב־Mac אין את הגדרת גודל הטקסט של המערכת שקיימת ב־iOS — המחוון של האפליקציה ממלא את התפקיד הזה, והוא עובד בשתי הפלטפורמות. שם האפליקציה מוסיפה גם הגדרה משלה לקנה המידה של הממשק, מהמקלדת.",
        "Macには、iOSにあるシステムの文字サイズ設定がありません。その役目はアプリのスライダーが担い、どちらでも機能します。さらにMacでは、キーボードで操作する独自のインターフェイス拡大設定も加わります。",
        "Mac 上没有 iOS 那样的系统文字大小设置——由应用的滑块来承担，而且它在两边都能用。应用还在 Mac 上加入了自己的界面缩放设置，可用键盘操作。",
    ]),
    // site
    ("Sur chaque écran", [
        "On every screen",
        "En cada pantalla",
        "Auf jedem Bildschirm",
        "בכל מסך",
        "すべての画面で",
        "在每块屏幕上",
    ]),
    // site
    ("Sur l'App Store", [
        "On the App Store",
        "En el App Store",
        "Im App Store",
        "ב־App Store",
        "App Storeで公開中",
        "App Store 版本",
    ]),
    // site
    ("Sur l'écran d'accueil, en widget, et en notification si vous la voulez. Le même verset que ce site, le même jour.", [
        "On the home screen, as a widget, and as a notification if you want one. The same verse as this site, on the same day.",
        "En la pantalla de inicio, como widget, y como notificación si la quieres. El mismo versículo que este sitio, el mismo día.",
        "Auf dem Home-Bildschirm, als Widget, und als Mitteilung, wenn Sie wollen. Derselbe Vers wie auf dieser Website, am selben Tag.",
        "במסך הבית, כווידג׳ט, וכהתראה אם תרצו. אותו פסוק כמו באתר הזה, באותו יום.",
        "ホーム画面に、ウィジェットとして、お望みなら通知でも。このサイトと同じ一節を、同じ日に。",
        "在主屏幕上，作为小组件，如果你愿意，也可以作为通知。和本网站同一节经文，同一天。",
    ]),
    // site
    ("Sur parchemin, l'or des titres de section donne 3,12:1. C'est sous AA, et il porte du texte courant : ce n'est pas une dette d'ornement.", [
        "On parchment, the gold of the section titles gives 3.12:1. That is below AA, and it carries running text: this is not an ornamental debt.",
        "Sobre pergamino, el oro de los títulos de sección da 3,12:1. Está por debajo de AA, y lleva texto corriente: no es una deuda de ornamento.",
        "Auf Pergament ergibt das Gold der Abschnittstitel 3,12:1. Das liegt unter AA, und es trägt Fließtext: Das ist keine dekorative Schuld.",
        "על ערכת הקלף, הזהב של כותרות הסעיפים נותן 3.12:1. זה מתחת ל־AA, והוא נושא טקסט רגיל: זה לא חוב של קישוט.",
        "羊皮紙のスキンでは、セクション見出しの金色が3.12:1です。AAを下回り、しかも通常のテキストに使われています。装飾の負債ではありません。",
        "在羊皮纸外观上，章节标题的金色只有 3.12:1。这低于 AA，而且它承载的是正文文字：这不是装饰上的欠账。",
    ]),
    // site
    ("Sur votre appareil", [
        "On your device",
        "En tu dispositivo",
        "Auf Ihrem Gerät",
        "במכשיר שלך",
        "あなたの端末で",
        "在你的设备上",
    ]),
    // app
    ("Surlignages", [
        "Highlights",
        "Resaltados",
        "Markierungen",
        "סימונים",
        "ハイライト",
        "标记",
    ]),
    // site
    ("Surlignages et notes sur les versets, gardés sur l'appareil. Un compte, facultatif, les porte d'un appareil à l'autre.", [
        "Highlights and notes on verses, kept on the device. An account, optional, carries them from one device to another.",
        "Subrayados y notas en los versículos, guardados en el dispositivo. Una cuenta, opcional, los lleva de un dispositivo a otro.",
        "Markierungen und Notizen zu den Versen, auf dem Gerät gespeichert. Ein Konto, freiwillig, trägt sie von einem Gerät zum anderen.",
        "סימונים והערות על הפסוקים, שמורים במכשיר. חשבון, לא חובה, מעביר אותם ממכשיר למכשיר.",
        "節へのハイライトとメモは端末に保存されます。任意のアカウントで、端末から端末へ持ち運べます。",
        "经文上的高亮和笔记保存在设备上。一个可选的账户，把它们从一台设备带到另一台。",
    ]),
    // site
    ("Taille du texte", [
        "Text size",
        "Tamaño del texto",
        "Textgröße",
        "גודל הטקסט",
        "文字サイズ",
        "文字大小",
    ]),
    // site
    ("Texte agrandi", [
        "Larger Text",
        "Texto más grande",
        "Größerer Text",
        "טקסט גדול יותר",
        "さらに大きな文字",
        "更大字体",
    ]),
    // app
    ("Thème", [
        "Theme",
        "Tema",
        "Design",
        "ערכת נושא",
        "テーマ",
        "主题",
    ]),
    // site
    ("Thème sombre", [
        "Dark Interface",
        "Interfaz oscura",
        "Dunkle Oberfläche",
        "ממשק כהה",
        "ダークインターフェイス",
        "深色界面",
    ]),
    // site
    ("Thème, fonte, taille, niveaux du texte", [
        "Theme, font, size, text levels",
        "Tema, fuente, tamaño, niveles del texto",
        "Design, Schrift, Größe, Textebenen",
        "ערכת נושא, גופן, גודל, רמות הטקסט",
        "テーマ、フォント、サイズ、本文の階層",
        "主题、字体、字号、文本层级",
    ]),
    // app
    ("Titres", [
        "Headings",
        "Títulos",
        "Überschriften",
        "כותרות",
        "見出し",
        "标题",
    ]),
    // site
    ("Toujours ouvrir dans l’app", [
        "Always open in the app",
        "Abrir siempre en la app",
        "Immer in der App öffnen",
        "לפתוח תמיד באפליקציה",
        "常にアプリで開く",
        "始终在应用中打开",
    ]),
    // app
    ("Tout", [
        "All",
        "Todo",
        "Alle",
        "הכול",
        "すべて",
        "全部",
    ]),
    // site
    ("Toute modification de ce document est visible dans l'historique public du dépôt, avec sa date et sa raison. La date en haut de cette page est celle de la dernière.", [
        "Every change to this document is visible in the repository's public history, with its date and its reason. The date at the top of this page is that of the latest change.",
        "Toda modificación de este documento es visible en el historial público del repositorio, con su fecha y su motivo. La fecha en la parte superior de esta página es la de la última.",
        "Jede Änderung dieses Dokuments ist im öffentlichen Verlauf des Repositorys sichtbar, mit Datum und Grund. Das Datum oben auf dieser Seite ist das der letzten Änderung.",
        "כל שינוי במסמך זה גלוי בהיסטוריה הציבורית של המאגר, עם תאריכו וסיבתו. התאריך בראש הדף הוא תאריך השינוי האחרון.",
        "この文書の変更はすべて、日付と理由とともに、リポジトリの公開履歴で確認できます。このページ上部の日付は、最後の変更の日付です。",
        "本文件的每一次修改都可在代码仓库的公开历史中查看，并附有日期和原因。本页顶部的日期即最近一次修改的日期。",
    ]),
    // app
    ("Toutes", [
        "All",
        "Todas",
        "Alle",
        "הכול",
        "すべて",
        "全部",
    ]),
    // app
    ("Traduction", [
        "Translation",
        "Traducción",
        "Übersetzung",
        "תרגום",
        "翻訳",
        "翻译",
    ]),
    // site
    ("Traduction en cours", [
        "Translation in progress",
        "Traducción en curso",
        "Übersetzung im Gange",
        "תרגום בעבודה",
        "翻訳中",
        "翻译中",
    ]),
    // site
    ("Transitions", [
        "Transitions",
        "Transiciones",
        "Übergänge",
        "מעברים",
        "画面移動",
        "过渡",
    ]),
    // site
    ("Transitions coupées", [
        "Transitions off",
        "Transiciones apagadas",
        "Übergänge aus",
        "מעברים כבויים",
        "画面移動なし",
        "过渡已关闭",
    ]),
    // app
    ("Translittération et hébreu", [
        "Transliteration and Hebrew",
        "Transliteración y hebreo",
        "Transliteration und Hebräisch",
        "תעתיק ועברית",
        "翻字とヘブライ語",
        "音译与希伯来文",
    ]),
    // site
    ("Trois des neuf catégories de l'étiquette d'Apple sont déclarées, et chacune repose sur un relevé dans le code, pas sur une impression.", [
        "Three of the nine categories on Apple's label are declared, and each rests on a check in the code, not on an impression.",
        "Tres de las nueve categorías de la etiqueta de Apple están declaradas, y cada una se apoya en una verificación en el código, no en una impresión.",
        "Drei der neun Kategorien von Apples Label sind deklariert, und jede beruht auf einer Prüfung im Code, nicht auf einem Eindruck.",
        "שלוש מתוך תשע הקטגוריות של התווית של Apple מוצהרות, וכל אחת מהן נשענת על בדיקה בקוד, לא על התרשמות.",
        "Appleのラベルにある9つのカテゴリのうち、3つを申告しています。いずれも印象ではなく、コードの確認に基づいています。",
        "Apple 标签的九个类别中，有三个已申报，每一个都基于对代码的核查，而不是凭印象。",
    ]),
    // site
    ("Trois niveaux, jamais confondus", [
        "Three levels, never confused",
        "Tres niveles, nunca confundidos",
        "Drei Ebenen, nie vermischt",
        "שלוש רמות, לעולם לא מתערבבות",
        "三つの層、決して混ざらない",
        "三个层次，从不混淆",
    ]),
    // site
    ("Trois versions réelles ont été mises sous l'œil de l'auteur — 3,11, puis 4,50 qui passe AA, puis 6,40 qui tient le plancher, à teinte et saturation constantes. **Il a gardé la première**, en demandant qu'elle soit notée. C'est son œil qui tranche, puisque c'est lui qui lit.", [
        "Three real versions were put before the author's eyes — 3.11, then 4.50 which passes AA, then 6.40 which meets the floor, at constant hue and saturation. **He kept the first**, and asked that it be noted. His eye decides, since he is the one who reads.",
        "Se pusieron ante los ojos del autor tres versiones reales — 3,11, luego 4,50 que pasa AA, luego 6,40 que cumple el umbral, con tono y saturación constantes. **Se quedó con la primera**, y pidió que se dejara constancia. Es su ojo el que decide, puesto que es él quien lee.",
        "Drei echte Versionen wurden dem Autor vorgelegt — 3,11, dann 4,50, das AA besteht, dann 6,40, das die Untergrenze hält, bei gleichem Farbton und gleicher Sättigung. **Er hat die erste behalten** und darum gebeten, dass dies vermerkt wird. Sein Auge entscheidet, denn er ist es, der liest.",
        "שלוש גרסאות אמיתיות הוצגו לעיני המחבר — 3.11, אחר כך 4.50 שעוברת AA, ואחר כך 6.40 שעומדת ברף, בגוון וברוויה קבועים. **הוא בחר בראשונה**, וביקש שזה יירשם. העין שלו מכריעה, כי הוא זה שקורא.",
        "色相と彩度を変えずに作った実際の3つの版を、作者に見てもらいました。3.11、AAを満たす4.50、下限を満たす6.40です。**作者は最初の版を選び**、そのことを記録するよう求めました。読むのは作者なので、判断するのは作者の目です。",
        "我们把三个真实版本摆到作者眼前——3.11，然后是通过 AA 的 4.50，再是达到下限的 6.40，色相和饱和度保持不变。**他留下了第一个**，并要求把这一点记下来。由他的眼睛来定，因为读的人是他。",
    ]),
    // site
    ("Télécharger dans l'App Store", [
        "Download on the App Store",
        "Descargar en el App Store",
        "Laden im App Store",
        "להורדה ב־App Store",
        "App Storeからダウンロード",
        "在 App Store 下载",
    ]),
    // site
    ("Télécharger l'app", [
        "Download the app",
        "Descargar la app",
        "App laden",
        "להוריד את האפליקציה",
        "アプリをダウンロード",
        "下载应用",
    ]),
    // site
    ("Un brouillon peut changer, y compris sur un terme. Ne le citez pas comme un texte établi.", [
        "A draft can change, including on a term. Do not cite it as an established text.",
        "Un borrador puede cambiar, incluso en un término. No lo cite como un texto establecido.",
        "Ein Entwurf kann sich ändern, auch bei einem Begriff. Zitieren Sie ihn nicht als gesicherten Text.",
        "טיוטה עשויה להשתנות, גם במונח מסוים. אל תצטטו אותה כנוסח קבוע.",
        "草稿は変わることがあります。用語が変わることもあります。確定した本文として引用しないでください。",
        "草稿可能会改动，甚至某个词语的译法也会改。请不要把它当作定本引用。",
    ]),
    // site
    ("Un cadre ne se voit pas. On ne le regarde pas : on regarde avec. C'est ce qui le rend si difficile à déposer — il ne se présente jamais comme un point de vue, il se présente comme le réel.", [
        "A frame cannot be seen. You do not look at it: you look with it. That is what makes it so hard to set down — it never presents itself as a point of view, it presents itself as reality.",
        "Un marco no se ve. No se lo mira: se mira con él. Es lo que lo hace tan difícil de dejar a un lado — nunca se presenta como un punto de vista, se presenta como lo real.",
        "Einen Rahmen sieht man nicht. Man schaut ihn nicht an: Man schaut mit ihm. Das macht es so schwer, ihn abzulegen — er gibt sich nie als Standpunkt aus, er gibt sich als das Wirkliche aus.",
        "מסגרת אינה נראית. לא מסתכלים עליה: מסתכלים דרכה. זה מה שעושה אותה קשה כל כך להנחה בצד – היא אף פעם אינה מציגה את עצמה כנקודת מבט, היא מציגה את עצמה כמציאות.",
        "枠組みは目に見えません。人はそれを見るのではなく、それを通して見ます。だからこそ、手放すのがこれほど難しいのです — 枠組みは決して一つの視点として現れず、現実そのものとして現れます。",
        "框架是看不见的。我们不是看它，而是透过它看。正因如此，它才那么难以放下——它从不以一种观点的面目出现，它以实在本身的面目出现。",
    ]),
    // site
    ("Un compte peut être fermé sans préavis en cas d'usage manifestement abusif — sollicitation automatisée du serveur, tentative d'atteinte au service.", [
        "An account can be closed without notice in case of manifestly abusive use — automated requests to the server, attempts to harm the service.",
        "Una cuenta puede cerrarse sin previo aviso en caso de uso manifiestamente abusivo — solicitudes automatizadas al servidor, intentos de atentar contra el servicio.",
        "Ein Konto kann ohne Vorankündigung geschlossen werden, wenn es offensichtlich missbräuchlich genutzt wird — automatisierte Anfragen an den Server, Versuche, den Dienst zu beeinträchtigen.",
        "חשבון עשוי להיסגר ללא הודעה מוקדמת במקרה של שימוש לרעה מובהק — פנייה אוטומטית לשרת, ניסיון לפגוע בשירות.",
        "明らかな不正利用（サーバーへの自動的なアクセス、サービスを妨害しようとする行為）があった場合、アカウントを予告なく閉鎖することがあります。",
        "如有明显滥用行为——自动化地频繁请求服务器、企图破坏服务——账户可能在不经通知的情况下被关闭。",
    ]),
    // site
    ("Un intraduisible n'est pas un mot difficile. C'est un mot dont chaque équivalent français disponible est *faux* — pas approximatif : faux, parce qu'il importe une ontologie étrangère. La section VIII le montre neuf fois. Devant deux mots faux, on peut en choisir un et taire le problème, ou laisser le mot debout et donner au lecteur son champ complet.", [
        "An untranslatable is not a difficult word. It is a word for which every available English equivalent is *false* — not approximate: false, because it imports a foreign ontology. Section VIII shows it nine times. Faced with two false words, one can choose one and keep quiet about the problem, or leave the word standing and give the reader its full field.",
        "Un intraducible no es una palabra difícil. Es una palabra para la que cada equivalente español disponible es *falso* — no aproximado: falso, porque importa una ontología extranjera. La sección VIII lo muestra nueve veces. Ante dos palabras falsas, se puede elegir una y callar el problema, o dejar la palabra en pie y dar al lector su campo completo.",
        "Ein unübersetzbares Wort ist kein schwieriges Wort. Es ist ein Wort, bei dem jede verfügbare deutsche Entsprechung *falsch* ist — nicht ungefähr: falsch, weil sie eine fremde Ontologie einführt. Abschnitt VIII zeigt es neunmal. Vor zwei falschen Wörtern kann man eines wählen und das Problem verschweigen, oder das Wort stehen lassen und dem Leser sein ganzes Feld geben.",
        "מילה בלתי־מתורגמת אינה מילה קשה. זו מילה שכל מקבילה צרפתית זמינה לה היא *שגויה* – לא מקורבת: שגויה, כי היא מביאה איתה אונטולוגיה זרה. פרק VIII מראה זאת תשע פעמים. מול שתי מילים שגויות, אפשר לבחור באחת ולהשתיק את הבעיה, או להשאיר את המילה עומדת ולתת לקורא את השדה המלא שלה.",
        "翻訳不能語とは、難しい語のことではありません。手に入る日本語の訳語がどれも*誤っている*語のことです — おおよそではなく、誤り。よその存在論を持ち込むからです。第VIII節はそれを九回示しています。二つの誤った語を前にしたとき、一つを選んで問題に口をつぐむことも、語を立たせたまま読み手にその場のすべてを渡すこともできます。",
        "不可译词不是难词。它是一个每个可用的中文对等词都*错*了的词——不是近似，是错，因为它带进了一种外来的本体论。第 VIII 节把这一点展示了九次。面对两个错的词，可以挑一个然后对问题闭口不提，也可以让这个词原样站着，把它完整的语义场交给读者。",
    ]),
    // site
    ("Un mot qu'aucun mot français ne rend sans perte. Il reste en hébreu, en or — et il mène à sa fiche. L'or promet une explication, et il la tient.", [
        "A word no French word renders without loss. It stays in Hebrew, in gold — and it leads to its entry. Gold promises an explanation, and keeps it.",
        "Una palabra que ninguna palabra francesa traduce sin pérdida. Queda en hebreo, en oro — y lleva a su ficha. El oro promete una explicación, y la cumple.",
        "Ein Wort, das kein französisches Wort ohne Verlust wiedergibt. Es bleibt hebräisch, in Gold — und führt zu seinem Eintrag. Das Gold verspricht eine Erklärung und hält sie.",
        "מילה שאף מילה צרפתית אינה מעבירה בלי אובדן. היא נשארת בעברית, בזהב — ומובילה לערך שלה. הזהב מבטיח הסבר, ומקיים.",
        "フランス語のどの語でも欠けずには訳せない語。ヘブライ語のまま金色で残り、その項目へと導きます。金色は説明を約束し、その約束を守ります。",
        "任何法语词都无法无损译出的词。它保留希伯来原文，以金色标出——并通向它的词条。金色许诺一个解释，并兑现这个许诺。",
    ]),
    // site
    ("Un mot qui porte le poids de la phrase, mais qui se traduit. Il est marqué, et il ne promet rien : il ne mène nulle part.", [
        "A word that carries the weight of the sentence, but translates. It is marked, and promises nothing: it leads nowhere.",
        "Una palabra que lleva el peso de la frase, pero que se traduce. Está marcada, y no promete nada: no lleva a ninguna parte.",
        "Ein Wort, das das Gewicht des Satzes trägt, sich aber übersetzen lässt. Es ist markiert und verspricht nichts: Es führt nirgendwohin.",
        "מילה שנושאת את משקל המשפט, אבל מתורגמת. היא מסומנת, ואינה מבטיחה דבר: היא אינה מובילה לשום מקום.",
        "文の重みを担いながら、訳せる語。印はついていますが、何も約束しません。どこにも導きません。",
        "承载整句分量、却可以翻译的词。它被标出，但不作任何许诺：它不通向任何地方。",
    ]),
    // site
    ("Un problème technique", [
        "A technical problem",
        "Un problema técnico",
        "Ein technisches Problem",
        "בעיה טכנית",
        "技術的な問題",
        "技术问题",
    ]),
    // app
    ("Un terme, un mot français, de l'hébreu…", [
        "A term, a French word, Hebrew…",
        "Un término, una palabra francesa, hebreo…",
        "Ein Begriff, ein französisches Wort, Hebräisch …",
        "מונח, מילה בצרפתית, עברית…",
        "用語、フランス語の単語、ヘブライ語…",
        "术语、法语单词、希伯来文…",
    ]),
    // app
    ("Un énoncé permanent ne se publie pas « en attente » : il se contredirait lui-même.", [
        "A permanent statement is not published as “pending”: it would contradict itself.",
        "Un enunciado permanente no se publica «pendiente»: se contradiría a sí mismo.",
        "Eine bleibende Aussage wird nicht „vorläufig“ veröffentlicht: Sie würde sich selbst widersprechen.",
        "קביעה קבועה אינה מתפרסמת ״בהמתנה״: היא הייתה סותרת את עצמה.",
        "恒久の言明を「保留中」のまま公開することはありません。それ自体と矛盾してしまうからです。",
        "永久的陈述不会以“待定”状态发布：那样会自相矛盾。",
    ]),
    // site
    ("Une Bible qu'on habite", [
        "A Bible you live in",
        "Una Biblia que se habita",
        "Eine Bibel, die man bewohnt",
        "מקרא שגרים בו",
        "住まう聖書",
        "可以栖居的圣经",
    ]),
    // site
    ("Une chose n'existe pas parce qu'elle a une substance, mais parce qu'elle tient une fonction dans un ordre. Ce que l'hellénisation a recouvert.", [
        "A thing does not exist because it has a substance, but because it holds a function in an order. What Hellenization covered over.",
        "Una cosa no existe porque tenga una sustancia, sino porque cumple una función en un orden. Lo que la helenización recubrió.",
        "Ein Ding existiert nicht, weil es eine Substanz hat, sondern weil es eine Funktion in einer Ordnung innehat. Was die Hellenisierung überdeckt hat.",
        "דבר אינו קיים משום שיש לו סובסטנציה, אלא משום שהוא ממלא תפקיד בתוך סדר. וזה מה שההתייוונות כיסתה.",
        "ものは実体を持つから存在するのではありません。ある秩序の中で機能を担うから存在するのです。ヘレニズム化が覆い隠したもの。",
        "一个事物存在，不是因为它有实体，而是因为它在一个秩序里担当一个功能。这正是希腊化所掩盖的。",
    ]),
    // site
    ("Une correction acceptée atteint l'application **en quelques minutes**. Le texte n'est pas figé dans la version installée : l'app va le chercher toute seule.", [
        "An accepted correction reaches the app **within minutes**. The text is not frozen in the installed version: the app fetches it on its own.",
        "Una corrección aceptada llega a la aplicación **en pocos minutos**. El texto no está fijado en la versión instalada: la aplicación lo busca por sí sola.",
        "Eine angenommene Korrektur erreicht die App **innerhalb weniger Minuten**. Der Text ist nicht in der installierten Version festgeschrieben: Die App holt ihn sich selbst.",
        "תיקון שהתקבל מגיע לאפליקציה **תוך דקות ספורות**. הנוסח אינו קפוא בגרסה המותקנת: האפליקציה מורידה אותו בעצמה.",
        "採用された訂正は、**数分で**アプリに反映されます。本文はインストールされたバージョンに固定されておらず、アプリが自分で取りに行きます。",
        "被采纳的更正**几分钟内**就会出现在应用中。文本并不固定在已安装的版本里：应用会自行获取。",
    ]),
    // site
    ("Une correction de traduction arrive en quelques minutes, sans passer par une mise à jour de l'App Store.", [
        "A translation fix arrives within minutes, without going through an App Store update.",
        "Una corrección de traducción llega en pocos minutos, sin pasar por una actualización del App Store.",
        "Eine Übersetzungskorrektur kommt in wenigen Minuten an, ohne Umweg über ein App-Store-Update.",
        "תיקון בתרגום מגיע תוך דקות, בלי לעבור דרך עדכון ב־App Store.",
        "訳の修正は数分で届きます。App Storeのアップデートを経ずに。",
        "译文的更正几分钟内就到，不必经过 App Store 更新。",
    ]),
    // site
    ("Une fonction de la date, non un tirage : le site, l'application et son widget tombent sur le même verset le même matin, sans jamais se parler.", [
        "A function of the date, not a draw: the site, the app and its widget land on the same verse on the same morning, without ever talking to each other.",
        "Una función de la fecha, no un sorteo: el sitio, la aplicación y su widget caen en el mismo versículo la misma mañana, sin hablarse nunca.",
        "Eine Funktion des Datums, keine Ziehung: Website, App und Widget treffen am selben Morgen auf denselben Vers, ohne je miteinander zu sprechen.",
        "פונקציה של התאריך, לא הגרלה: האתר, האפליקציה והווידג׳ט שלה נוחתים על אותו פסוק באותו בוקר, בלי לדבר זה עם זה לעולם.",
        "くじ引きではなく、日付の関数です。サイトもアプリもウィジェットも、互いに通信することなく、同じ朝に同じ一節にたどり着きます。",
        "是日期的函数，不是抽签：网站、应用和它的小组件在同一个早晨落在同一节经文上，彼此从不通信。",
    ]),
    // site
    ("Une langue qui constitue, non qui définit", [
        "A language that constitutes, not one that defines",
        "Una lengua que constituye, no que define",
        "Eine Sprache, die konstituiert, nicht definiert",
        "שפה שמכוננת, לא שפה שמגדירה",
        "定義する言語ではなく、構成する言語",
        "一种构成而非定义的语言",
    ]),
    // app
    ("Une lettre de livre, fine", [
        "A book letter, delicate",
        "Una letra de libro, fina",
        "Eine Buchschrift, fein",
        "אות של ספר, עדינה",
        "本のための書体、繊細",
        "书籍字体，纤细",
    ]),
    // app
    ("Une lettre de livre, sobre", [
        "A book letter, restrained",
        "Una letra de libro, sobria",
        "Eine Buchschrift, schlicht",
        "אות של ספר, מאופקת",
        "本のための書体、簡素",
        "书籍字体，朴素",
    ]),
    // site
    ("Une machine entraînée sur presque tout ce que l'humanité a écrit retombe donc par défaut dans le cadre grec. Elle ne le choisit pas ; elle ne sait même pas qu'elle en a un. Si elle n'en sort pas seule, un lecteur n'en sortira pas non plus.", [
        "A machine trained on almost everything humanity has written therefore falls back by default into the Greek frame. It does not choose it; it does not even know it has one. If it does not get out on its own, a reader will not get out either.",
        "Una máquina entrenada con casi todo lo que la humanidad ha escrito recae, pues, por defecto en el marco griego. No lo elige; ni siquiera sabe que tiene uno. Si no sale de él por sí sola, un lector tampoco saldrá.",
        "Eine Maschine, die mit fast allem trainiert wurde, was die Menschheit geschrieben hat, fällt also standardmäßig in den griechischen Rahmen zurück. Sie wählt ihn nicht; sie weiß nicht einmal, dass sie einen hat. Wenn sie nicht von allein herausfindet, findet auch ein Leser nicht heraus.",
        "מכונה שאומנה על כמעט כל מה שהאנושות כתבה חוזרת אפוא, כברירת מחדל, אל המסגרת היוונית. היא אינה בוחרת בה; היא אפילו אינה יודעת שיש לה מסגרת. אם היא אינה יוצאת ממנה לבדה, גם קורא לא ייצא ממנה.",
        "人類が書いたほとんどすべてのもので訓練された機械は、だから何もしなければギリシアの枠組みに戻ってしまいます。それを選んでいるのではありません。自分が枠組みを持っていることさえ知らないのです。機械がひとりでそこから出られないなら、読む人もまた出られないでしょう。",
        "所以，一台用人类写下的几乎一切训练出来的机器，默认就会落回希腊的框架里。它没有选择这个框架；它甚至不知道自己有一个框架。它若不能自己走出来，读者也走不出来。",
    ]),
    // site
    ("Une passkey vous connecte d'un regard ou d'un doigt — Face ID, Touch ID, ou le code de l'appareil —, sur ce site comme dans l'app. Elle s'ajoute au compte ouvert par Apple, Google ou GitHub, qui reste votre secours si vous la perdez.", [
        "A passkey signs you in with a glance or a finger — Face ID, Touch ID, or the device passcode — on this site as in the app. It adds to the account opened with Apple, Google or GitHub, which remains your fallback if you lose it.",
        "Una llave de acceso le conecta con una mirada o un dedo — Face ID, Touch ID o el código del dispositivo —, en este sitio como en la app. Se añade a la cuenta abierta con Apple, Google o GitHub, que sigue siendo su respaldo si la pierde.",
        "Ein Passkey meldet Sie mit einem Blick oder einem Finger an — Face ID, Touch ID oder der Gerätecode —, auf dieser Website wie in der App. Er kommt zum mit Apple, Google oder GitHub eröffneten Konto hinzu, das Ihr Ausweg bleibt, wenn Sie ihn verlieren.",
        "מפתח גישה מחבר אתכם במבט או במגע אצבע — Face ID, ‏Touch ID או קוד המכשיר — באתר הזה כמו באפליקציה. הוא מתווסף לחשבון שנפתח דרך Apple, ‏Google או GitHub, שנשאר הגיבוי שלכם אם תאבדו אותו.",
        "パスキーを使えば、視線ひとつ、指ひとつでサインインできます——Face ID、Touch ID、またはデバイスのパスコードで。このサイトでもアプリでも同じです。Apple、Google、GitHub で開いたアカウントに追加され、パスキーを失くしたときはそのアカウントが頼りになります。",
        "通行密钥让您一瞥或一触即可登录——Face ID、触控 ID 或设备密码——在本网站和应用中都一样。它附加在通过 Apple、Google 或 GitHub 开设的账户上，万一丢失，那个账户仍是您的后备。",
    ]),
    // site
    ("Une précaution particulière", [
        "A specific precaution",
        "Una precaución particular",
        "Besondere Vorsicht",
        "זהירות מיוחדת",
        "特別な配慮",
        "特别的防护",
    ]),
    // site
    ("Une restitution ne peut pas tout dire dans la même ligne. L'ONT sépare ce que l'hébreu dit, ce qu'il portait implicitement pour son lecteur, et ce qu'il dit littéralement.", [
        "A restitution cannot say everything on the same line. The ONT separates what the Hebrew says, what it carried implicitly for its reader, and what it says literally.",
        "Una restitución no puede decirlo todo en la misma línea. La ONT separa lo que el hebreo dice, lo que llevaba implícito para su lector, y lo que dice literalmente.",
        "Eine Wiedergabe kann nicht alles in derselben Zeile sagen. Die ONT trennt, was das Hebräische sagt, was es für seinen Leser unausgesprochen mittrug, und was es wörtlich sagt.",
        "שחזור אינו יכול לומר הכול באותה שורה. ה־ONT מפריד בין מה שהעברית אומרת, מה שנשאה במשתמע עבור קוראה, ומה שהיא אומרת מילולית.",
        "復元は、すべてを同じ一行で言うことはできません。ONTは、ヘブライ語が言っていること、読み手にとって暗に担っていたこと、字義どおりに言っていることを分けます。",
        "复原不能在同一行里说出一切。ONT 把希伯来文所说的、它对读者暗含的、以及它字面所说的分开。",
    ]),
    // site
    ("Une règle en est sortie, et elle vaut au-delà du chiffre : **distinguer deux niveaux de texte par l'inclinaison est le pire choix possible**. Un italique se lit à la pente de ses jambages — exactement ce qu'un halo efface. Ce qui tient est la couleur, la taille, l'air autour.", [
        "A rule came out of it, and it holds beyond the figure: **distinguishing two levels of text by slant is the worst possible choice**. An italic reads by the angle of its strokes — exactly what a halo erases. What holds is color, size, space around.",
        "De ahí salió una regla, y vale más allá de la cifra: **distinguir dos niveles de texto por la inclinación es la peor elección posible**. Una cursiva se lee por la pendiente de sus astas — justo lo que un halo borra. Lo que funciona es el color, el tamaño, el aire alrededor.",
        "Daraus ist eine Regel entstanden, und sie gilt über die Zahl hinaus: **Zwei Textebenen durch Neigung zu unterscheiden, ist die schlechteste mögliche Wahl**. Eine Kursive liest man an der Schräge ihrer Striche — genau das, was ein Lichthof auslöscht. Was trägt, sind Farbe, Größe, Raum drumherum.",
        "יצא מזה כלל, והוא תקף מעבר למספר: **להבחין בין שתי רמות טקסט באמצעות הטיה זו הבחירה הגרועה ביותר**. אות נטויה נקראת לפי שיפוע הקווים שלה — בדיוק מה שהילה מוחקת. מה שעובד הוא הצבע, הגודל, והמרווח מסביב.",
        "ここから一つの規則が生まれました。この数値を超えて通用する規則です。**2つの階層のテキストを傾きで区別するのは、考えうる最悪の選択です**。イタリック体は縦画の傾きで読まれます——それこそ、光のにじみが消してしまうものです。有効なのは、色、大きさ、周りの余白です。",
        "由此得出一条规则，它的意义超出这个数字：**用倾斜来区分两个层级的文字，是最糟糕的选择**。斜体靠笔画的倾斜来辨认——而这恰恰是光晕会抹掉的。真正管用的是颜色、大小和周围的留白。",
    ]),
    // site
    ("Une seule adresse, pour tout : [contact@ontbible.com](mailto:contact@ontbible.com).", [
        "One address, for everything: [contact@ontbible.com](mailto:contact@ontbible.com).",
        "Una sola dirección, para todo: [contact@ontbible.com](mailto:contact@ontbible.com).",
        "Eine einzige Adresse für alles: [contact@ontbible.com](mailto:contact@ontbible.com).",
        "כתובת אחת, לכל דבר: [contact@ontbible.com](mailto:contact@ontbible.com).",
        "連絡先はひとつだけです：[contact@ontbible.com](mailto:contact@ontbible.com)。",
        "只有一个地址，用于一切事务：[contact@ontbible.com](mailto:contact@ontbible.com)。",
    ]),
    // site
    ("Une traduction en cours", [
        "A translation in progress",
        "Una traducción en curso",
        "Eine Übersetzung im Werden",
        "תרגום בעבודה",
        "翻訳は進行中",
        "翻译仍在进行中",
    ]),
    // site
    ("Une unité manque, ou porte « brouillon »", [
        "A unit is missing, or is marked “draft”",
        "Falta una unidad, o está marcada como «borrador»",
        "Eine Einheit fehlt oder ist als „Entwurf“ markiert",
        "יחידה חסרה, או מסומנת \"טיוטה\"",
        "単位が見つからない、または「草稿」と表示される",
        "某个单元缺失，或标着“草稿”",
    ]),
    // site
    ("Une unité verrouillée a été relue et validée : elle fait référence. Une unité qui ne l'est pas est un brouillon, et le dit.", [
        "A locked unit has been reviewed and validated: it is authoritative. A unit that is not locked is a draft, and says so.",
        "Una unidad bloqueada ha sido revisada y validada: es de referencia. Una unidad que no lo está es un borrador, y lo dice.",
        "Eine gesperrte Einheit wurde durchgesehen und bestätigt: Sie ist maßgeblich. Eine Einheit, die es nicht ist, ist ein Entwurf und sagt es.",
        "יחידה נעולה נבדקה ואושרה: היא מחייבת. יחידה שאינה נעולה היא טיוטה, ואומרת זאת.",
        "ロックされた単位は、見直され、承認されています。それが基準です。ロックされていない単位は下書きで、そう表示されます。",
        "锁定的单元已经审阅并确认：它可作依据。未锁定的单元是草稿，并且标明了这一点。",
    ]),
    // site
    ("Unités", [
        "Units",
        "Unidades",
        "Einheiten",
        "יחידות",
        "単位",
        "单元",
    ]),
    // app
    ("Verbe araméen", [
        "Aramaic verb",
        "Verbo arameo",
        "Aramäisches Verb",
        "פועל ארמי",
        "アラム語の動詞",
        "亚兰文动词",
    ]),
    // app
    ("Verbe grec", [
        "Greek verb",
        "Verbo griego",
        "Griechisches Verb",
        "פועל יווני",
        "ギリシア語の動詞",
        "希腊文动词",
    ]),
    // app
    ("Verbe hébreu", [
        "Hebrew verb",
        "Verbo hebreo",
        "Hebräisches Verb",
        "פועל עברי",
        "ヘブライ語の動詞",
        "希伯来文动词",
    ]),
    // app
    ("Verbes", [
        "Verbs",
        "Verbos",
        "Verben",
        "פעלים",
        "動詞",
        "动词",
    ]),
    // app
    ("Verset du jour", [
        "Verse of the Day",
        "Versículo del día",
        "Vers des Tages",
        "פסוק היום",
        "今日の一節",
        "每日经文",
    ]),
    // app
    ("Versets", [
        "Verses",
        "Versículos",
        "Verse",
        "פסוקים",
        "節",
        "经节",
    ]),
    // site
    ("Versets sélectionnés", [
        "Selected verses",
        "Versículos seleccionados",
        "Ausgewählte Verse",
        "פסוקים נבחרים",
        "選択した節",
        "已选经节",
    ]),
    // app
    ("Versets à la suite", [
        "Continuous verses",
        "Versículos seguidos",
        "Fortlaufende Verse",
        "פסוקים ברצף",
        "節を続けて表示",
        "经文连排",
    ]),
    // site
    ("Version {0}", [
        "Version {0}",
        "Versión {0}",
        "Version {0}",
        "גרסה {0}",
        "バージョン {0}",
        "版本 {0}",
    ]),
    // site
    ("Visez avec l'appareil photo", [
        "Aim with the camera",
        "Apunta con la cámara",
        "Mit der Kamera anvisieren",
        "כוונו עם המצלמה",
        "カメラを向けてください",
        "用相机扫描",
    ]),
    // app
    ("Vocabulaire fixé", [
        "Fixed Vocabulary",
        "Vocabulario fijo",
        "Festes Vokabular",
        "אוצר מילים קבוע",
        "固定訳語",
        "固定词汇",
    ]),
    // app
    ("Vocabulaire fixé — traduit dans le corps du texte", [
        "Fixed vocabulary — translated in the body of the text",
        "Vocabulario fijo: traducido en el cuerpo del texto",
        "Festes Vokabular — im Grundtext übersetzt",
        "אוצר מילים קבוע — מתורגם בגוף הטקסט",
        "固定訳語 — 本文で翻訳されています",
        "固定词汇——在正文中译出",
    ]),
    // site
    ("VoiceOver", [
        "VoiceOver",
        "VoiceOver",
        "VoiceOver",
        "VoiceOver",
        "VoiceOver",
        "VoiceOver",
    ]),
    // site
    ("Voici comment nous l'avons mesuré. Nous avons demandé à une intelligence artificielle de juger ce site. Le retour a été sévère : les choix paraissaient arbitraires, la terminologie inutilement opaque, la démarche discutable. Nous lui avons ensuite demandé de relire la même chose depuis l'ontologie hébraïque antique fonctionnelle.", [
        "Here is how we measured it. We asked an artificial intelligence to judge this site. The verdict was harsh: the choices seemed arbitrary, the terminology needlessly opaque, the approach questionable. We then asked it to reread the same thing from the ancient Hebrew functional ontology.",
        "Así es como lo medimos. Le pedimos a una inteligencia artificial que juzgara este sitio. La respuesta fue severa: las decisiones parecían arbitrarias, la terminología innecesariamente opaca, el planteamiento discutible. Después le pedimos que releyera lo mismo desde la ontología funcional hebrea antigua.",
        "So haben wir es gemessen. Wir haben eine künstliche Intelligenz gebeten, diese Website zu beurteilen. Das Urteil fiel streng aus: Die Entscheidungen wirkten willkürlich, die Terminologie unnötig undurchsichtig, das Vorgehen fragwürdig. Dann haben wir sie gebeten, dasselbe noch einmal aus der althebräischen funktionalen Ontologie heraus zu lesen.",
        "כך מדדנו זאת. ביקשנו מבינה מלאכותית לשפוט את האתר הזה. התגובה הייתה קשה: הבחירות נראו שרירותיות, המינוח אטום שלא לצורך, הדרך מפוקפקת. אחר כך ביקשנו ממנה לקרוא שוב את אותו הדבר מתוך האונטולוגיה העברית הקדומה – אונטולוגיה תפקודית, כזו ששואלת לשם מה הדבר קיים.",
        "私たちはそれをこう確かめました。人工知能に、このサイトを評価させたのです。返ってきた評価は厳しいものでした。選択は恣意的に見え、用語は不必要に分かりにくく、やり方には疑問がある、と。そこで私たちは、同じものを古代ヘブライの機能的存在論 — ものが何のためにあり、秩序の中でどの場所を占めるかで存在をとらえる考え方 — から読み直すよう頼みました。",
        "我们是这样测出来的。我们请一个人工智能来评判这个网站。回馈很严厉：选择显得武断，术语无谓地晦涩，做法值得商榷。然后我们请它从古代希伯来的功能本体论——看一个事物为什么而存在、在秩序中占什么位置的看法——把同样的内容重新读一遍。",
    ]),
    // site
    ("Voici l'hellénisation dans un seul fait, et c'est le plus parlant de toute cette page. ==Iasōn== — que l'histoire appelle Jason — achète le grand-sacerdoce à Antiochus IV, puis achète le droit d'ouvrir un ~gymnasion~ et un ~ephēbeion~ à ==Yəřūshālayim==, et de faire enregistrer les habitants comme citoyens d'Antioche. La ville devient une ~polis~ grecque.", [
        "Here is Hellenization in a single fact, and it is the most telling one on this whole page. ==Iasōn== — whom history calls Jason — buys the high priesthood from Antiochus IV, then buys the right to open a ~gymnasion~ and an ~ephēbeion~ in ==Yəřūshālayim==, and to register the inhabitants as citizens of Antioch. The city becomes a Greek ~polis~.",
        "He aquí la helenización en un solo hecho, y es el más elocuente de toda esta página. ==Iasōn== — a quien la historia llama Jasón — compra el sumo sacerdocio a Antíoco IV, luego compra el derecho de abrir un ~gymnasion~ y un ~ephēbeion~ en ==Yəřūshālayim==, y de inscribir a los habitantes como ciudadanos de Antioquía. La ciudad se convierte en una ~polis~ griega.",
        "Hier ist die Hellenisierung in einer einzigen Tatsache, und sie ist die sprechendste dieser ganzen Seite. ==Iasōn== — den die Geschichte Jason nennt — kauft das Hohepriesteramt von Antiochos IV., dann kauft er das Recht, in ==Yəřūshālayim== ein ~gymnasion~ und ein ~ephēbeion~ zu eröffnen und die Einwohner als Bürger Antiochias eintragen zu lassen. Die Stadt wird eine griechische ~polis~.",
        "הנה ההתייוונות בעובדה אחת, והיא המדברת ביותר בכל הדף הזה. ==יאסון== – שההיסטוריה קוראת לו יאסון – קונה את הכהונה הגדולה מאנטיוכוס הרביעי, אחר כך קונה את הזכות לפתוח ~gymnasion~ ו־~ephēbeion~ ב־==ירושלים==, ולרשום את התושבים כאזרחי אנטיוכיה. העיר נעשית ~polis~ יוונית.",
        "ヘレニズム化を一つの事実で示します。このページ全体で最も雄弁な事実です。==Iasōn==（イアソーン′） — 歴史がヤソンと呼ぶ人 — はアンティオコス4世から大祭司職を買い、続いて==Yəřūshālayim==（イェ˘ルーシャーラ゚イィㇺ）に~gymnasion~と~ephēbeion~を開く権利、そして住民をアンティオキアの市民として登録させる権利を買います。町はギリシアの~polis~になります。",
        "希腊化浓缩在一个事实里，而且是这一整页最有说服力的一个。==Iasōn==（怡娅索¯恩）——历史上称他为雅松——从安条克四世手里买下大祭司职，又买下在 ==Yəřūshālayim==（耶噜¯沙¯拉易姆） 开设 ~gymnasion~ 和 ~ephēbeion~ 的权利，以及把居民登记为安提阿公民的权利。这座城成了一个希腊的 ~polis~。",
    ]),
    // site
    ("Voilà le pourquoi. Ce n'est pas une traduction de plus, et ce n'est pas un exercice d'histoire. C'est une restitution : remettre le cadre d'aplomb, et laisser le texte dire ce qu'il a toujours dit.", [
        "That is the why. It is not one more translation, and it is not an exercise in history. It is a restoration: setting the frame upright again, and letting the text say what it has always said.",
        "Ese es el porqué. No es una traducción más, y no es un ejercicio de historia. Es una restitución: volver a poner el marco a plomo, y dejar que el texto diga lo que siempre ha dicho.",
        "Das ist das Warum. Es ist keine weitere Übersetzung, und es ist keine Geschichtsübung. Es ist eine Wiederherstellung: den Rahmen wieder ins Lot bringen und den Text sagen lassen, was er immer gesagt hat.",
        "זו התשובה ל\"למה\". אין זה עוד תרגום, ואין זה תרגיל בהיסטוריה. זה שחזור: להחזיר את המסגרת למקומה, ולתת לכתוב לומר את מה שהוא אמר תמיד.",
        "これが「なぜ」です。もう一つの翻訳ではなく、歴史の練習でもありません。復元です。枠組みをまっすぐに戻し、本文がいつも言ってきたことを言わせることです。",
        "这就是“为什么”。它不是又一个译本，也不是一次历史练习。它是一个复原：把框架扶正，让文本说出它一直在说的话。",
    ]),
    // app
    ("Voir aussi", [
        "See also",
        "Véase también",
        "Siehe auch",
        "ראו גם",
        "関連項目",
        "另见",
    ]),
    // site
    ("Vos données", [
        "Your data",
        "Sus datos",
        "Ihre Daten",
        "הנתונים שלכם",
        "あなたのデータ",
        "您的数据",
    ]),
    // site
    ("Vos droits", [
        "Your rights",
        "Sus derechos",
        "Ihre Rechte",
        "הזכויות שלכם",
        "あなたの権利",
        "您的权利",
    ]),
    // site
    ("Vos notes", [
        "Your notes",
        "Tus notas",
        "Ihre Notizen",
        "ההערות שלך",
        "あなたのメモ",
        "你的笔记",
    ]),
    // site
    ("Vos versets", [
        "Your verses",
        "Sus versículos",
        "Ihre Verse",
        "הפסוקים שלך",
        "あなたの節",
        "您的经节",
    ]),
    // site
    ("Votre compte", [
        "Your account",
        "Su cuenta",
        "Ihr Konto",
        "החשבון שלך",
        "アカウント",
        "您的账户",
    ]),
    // site
    ("Votre compte est ouvert. Vos surlignages suivent entre ce site et l'application.", [
        "Your account is open. Your highlights follow you between this site and the app.",
        "Su cuenta está abierta. Sus resaltados le siguen entre este sitio y la aplicación.",
        "Ihr Konto ist eröffnet. Ihre Markierungen folgen Ihnen zwischen dieser Website und der App.",
        "החשבון שלך פתוח. הסימונים שלך עוברים בין האתר הזה לאפליקציה.",
        "アカウントが開かれました。ハイライトはこのサイトとアプリの間で同期されます。",
        "您的账户已开通。您的标记会在本网站与应用之间同步。",
    ]),
    // app
    ("Vous", [
        "You",
        "Usted",
        "Sie",
        "את/ה",
        "あなた",
        "您",
    ]),
    // site
    ("Vous avez une réponse. Elle est en vous depuis avant que vous sachiez lire, vous ne l'avez pas choisie, et vous ne vous souvenez pas de l'avoir apprise. C'est précisément ce qui la rend puissante.", [
        "You have an answer. It has been in you since before you could read, you did not choose it, and you do not remember learning it. That is precisely what makes it powerful.",
        "Usted tiene una respuesta. Está en usted desde antes de que supiera leer, no la eligió y no recuerda haberla aprendido. Es precisamente lo que la hace poderosa.",
        "Sie haben eine Antwort. Sie ist in Ihnen, schon bevor Sie lesen konnten, Sie haben sie nicht gewählt, und Sie erinnern sich nicht, sie gelernt zu haben. Genau das macht sie mächtig.",
        "יש לכם תשובה. היא בתוככם עוד מלפני שידעתם לקרוא, לא בחרתם בה, ואינכם זוכרים שלמדתם אותה. זה בדיוק מה שנותן לה את כוחה.",
        "あなたには答えがあります。字が読めるようになる前からあなたの中にあり、あなたが選んだものではなく、学んだ覚えもありません。まさにそれが、その答えを強くしているのです。",
        "你有一个答案。在你识字之前它就在你里面了，不是你选的，你也不记得自己学过。正是这一点让它如此有力。",
    ]),
    // site
    ("Vous lisiez {0}. Reprendre là où vous en étiez ?", [
        "You were reading {0}. Pick up where you left off?",
        "Estaba leyendo {0}. ¿Seguir donde lo dejó?",
        "Sie haben {0} gelesen. Dort weitermachen, wo Sie waren?",
        "קראת את {0}. להמשיך מהמקום שבו הפסקת?",
        "{0}を読んでいました。続きから読みますか？",
        "您上次读到{0}。要从那里继续吗？",
    ]),
    // site
    ("Vous n'avez encore rien surligné. Ouvrez un chapitre, touchez un verset, et choisissez une couleur.", [
        "You have not highlighted anything yet. Open a chapter, tap a verse, and choose a color.",
        "Aún no ha resaltado nada. Abra un capítulo, toque un versículo y elija un color.",
        "Sie haben noch nichts markiert. Öffnen Sie ein Kapitel, tippen Sie auf einen Vers und wählen Sie eine Farbe.",
        "עוד לא סימנת דבר. פתחו פרק, הקישו על פסוק ובחרו צבע.",
        "まだ何もハイライトしていません。章を開き、節をタップして、色を選んでください。",
        "您还没有标记任何内容。打开一章，点按一节经文，再选一种颜色。",
    ]),
    // site
    ("Vous n'avez rien écrit de vous. Ce que vous mettrez ici vous suivra dans l'application.", [
        "You have not written anything about yourself. What you put here will follow you into the app.",
        "No ha escrito nada sobre usted. Lo que ponga aquí le seguirá en la aplicación.",
        "Sie haben nichts über sich geschrieben. Was Sie hier eintragen, folgt Ihnen in die App.",
        "עוד לא כתבת דבר על עצמך. מה שתכתבו כאן ילווה אתכם באפליקציה.",
        "自己について、まだ何も書いていません。ここに書いたことはアプリにも引き継がれます。",
        "您还没有写下任何关于自己的内容。在这里填写的内容也会同步到应用中。",
    ]),
    // site
    ("Vous ne l’avez pas ? ", [
        "Don't have it? ",
        "¿No la tiene? ",
        "Sie haben sie nicht? ",
        "אין לך אותה? ",
        "お持ちでない場合は",
        "还没有安装？",
    ]),
    // site
    ("Vous pouvez demander l'accès à vos données, leur rectification, leur effacement, ou leur export dans un format lisible. Supprimer votre compte depuis l'app efface les données synchronisées ; celles restées sur votre appareil disparaissent avec l'app.", [
        "You can request access to your data, its rectification, its erasure, or its export in a readable format. Deleting your account from the app erases the synced data; the data left on your device disappears with the app.",
        "Puede solicitar el acceso a sus datos, su rectificación, su supresión o su exportación en un formato legible. Eliminar su cuenta desde la aplicación borra los datos sincronizados; los que quedan en su dispositivo desaparecen con la aplicación.",
        "Sie können Auskunft über Ihre Daten, ihre Berichtigung, ihre Löschung oder ihren Export in einem lesbaren Format verlangen. Wenn Sie Ihr Konto in der App löschen, werden die synchronisierten Daten gelöscht; die auf Ihrem Gerät verbliebenen verschwinden mit der App.",
        "אפשר לבקש עיון בנתונים שלכם, תיקונם, מחיקתם או ייצואם בפורמט קריא. מחיקת החשבון מתוך האפליקציה מוחקת את הנתונים המסונכרנים; אלה שנשארו במכשיר נעלמים יחד עם האפליקציה.",
        "ご自身のデータについて、開示、訂正、削除、読み取り可能な形式での書き出しを請求できます。アプリからアカウントを削除すると、同期されたデータは消去されます。端末に残ったデータは、アプリとともに消えます。",
        "您可以要求查阅、更正、删除您的数据，或以可读格式导出。在应用中删除账户会清除已同步的数据；留在您设备上的数据会随应用一同消失。",
    ]),
    // site
    ("WCAG demande 4,5:1 pour du texte courant. Les trois passent.", [
        "WCAG asks for 4.5:1 for running text. All three pass.",
        "WCAG pide 4,5:1 para texto corriente. Las tres pasan.",
        "WCAG verlangt 4,5:1 für Fließtext. Alle drei bestehen.",
        "WCAG דורש 4.5:1 לטקסט רגיל. שלושתם עוברים.",
        "WCAGは通常のテキストに4.5:1を求めています。3つともこれを満たしています。",
        "WCAG 要求正文文字达到 4.5:1。三项都达标。",
    ]),
    // site
    ("XVIᵉ siècle → nos jours", [
        "16th century → today",
        "siglo XVI → hoy",
        "16. Jh. → heute",
        "המאה ה־16 ← ימינו",
        "16世紀 → 現在",
        "16世纪 → 今天",
    ]),
    // site
    ("[La glose]", [
        "[The gloss]",
        "[La glosa]",
        "[Die Glosse]",
        "[הביאור]",
        "［注解］",
        "［注解］",
    ]),
    // site
    ("[contact@ontbible.com](mailto:contact@ontbible.com)", [
        "[contact@ontbible.com](mailto:contact@ontbible.com)",
        "[contact@ontbible.com](mailto:contact@ontbible.com)",
        "[contact@ontbible.com](mailto:contact@ontbible.com)",
        "[contact@ontbible.com](mailto:contact@ontbible.com)",
        "[contact@ontbible.com](mailto:contact@ontbible.com)",
        "[contact@ontbible.com](mailto:contact@ontbible.com)",
    ]),
    // site
    ("ange", [
        "angel",
        "ángel",
        "Engel",
        "יצור שמימי עם כנפיים; אדם טוב מאוד",
        "天使",
        "天使",
    ]),
    // site
    ("aucun blanc pur : sur une dalle OLED, un texte blanc sur du noir déborde et les lettres se dédoublent", [
        "no pure white: on an OLED panel, white text on black bleeds and the letters double",
        "ningún blanco puro: en una pantalla OLED, un texto blanco sobre negro se desborda y las letras se desdoblan",
        "kein reines Weiß: Auf einem OLED-Display überstrahlt weißer Text auf Schwarz, und die Buchstaben verdoppeln sich",
        "אין לבן טהור: על מסך OLED, טקסט לבן על רקע שחור זולג והאותיות נראות כפולות",
        "純白は使いません：OLEDパネルでは、黒地の白い文字がにじみ、文字が二重に見えます",
        "不用纯白：在 OLED 屏幕上，黑底白字会溢出，字母会出现重影",
    ]),
    // site
    ("bon", [
        "good",
        "bueno",
        "gut",
        "טוב, בסדר, אוקיי",
        "良し",
        "好",
    ]),
    // site
    ("brouillon", [
        "draft",
        "borrador",
        "Entwurf",
        "טיוטה",
        "草稿",
        "草稿",
    ]),
    // app
    ("commenter un passage", [
        "comment on a passage",
        "comentar un pasaje",
        "eine Stelle kommentieren",
        "להגיב על קטע",
        "箇所にコメントする",
        "评论一段经文",
    ]),
    // site
    ("fiches grecques", [
        "Greek entries",
        "fichas griegas",
        "griechische Einträge",
        "ערכים יווניים",
        "ギリシア語の項目",
        "希腊语词条",
    ]),
    // site
    ("fiches hébraïques", [
        "Hebrew entries",
        "fichas hebreas",
        "hebräische Einträge",
        "ערכים עבריים",
        "ヘブライ語の項目",
        "希伯来语词条",
    ]),
    // site
    ("gloire", [
        "glory",
        "gloria",
        "Herrlichkeit",
        "הערכה, יוקרה; \"כל הכבוד\"",
        "栄光",
        "荣耀",
    ]),
    // app
    ("glose", [
        "gloss",
        "glosa",
        "Glosse",
        "ביאור",
        "注解",
        "注释",
    ]),
    // site
    ("iPhone et iPad", [
        "iPhone and iPad",
        "iPhone y iPad",
        "iPhone und iPad",
        "iPhone ו־iPad",
        "iPhone と iPad",
        "iPhone 和 iPad",
    ]),
    // site
    ("justice", [
        "righteousness",
        "justicia",
        "Gerechtigkeit",
        "הצדק כאידיאל",
        "義",
        "义",
    ]),
    // site
    ("kāvōd", [
        "kāvōd",
        "kāvōd",
        "kāvōd",
        "kāvōd",
        "kāvōd（カーヴォーㇳ゙）",
        "kāvōd（卡¯沃¯德）",
    ]),
    // site
    ("l'enfer", [
        "hell",
        "el infierno",
        "die Hölle",
        "העולם התחתון",
        "陰府",
        "阴间",
    ]),
    // site
    ("l'envoyé mandaté — défini par sa mission, non par sa nature", [
        "the mandated envoy — defined by his mission, not by his nature",
        "el enviado mandatado — definido por su misión, no por su naturaleza",
        "der beauftragte Gesandte — bestimmt durch seinen Auftrag, nicht durch seine Natur",
        "השליח שהוטלה עליו משימה – מוגדר לפי שליחותו, לא לפי טבעו",
        "務めを託された遣わされた者 — 本性ではなく使命によって定まる",
        "受托差遣的使者——由使命而非本性来界定",
    ]),
    // site
    ("l'horizon qui se dérobe — la limite que le regard ne discerne pas", [
        "the horizon that slips away — the limit the eye cannot make out",
        "el horizonte que se escabulle — el límite que la mirada no discierne",
        "der Horizont, der sich entzieht — die Grenze, die der Blick nicht erkennt",
        "האופק שמתחמק – הגבול שהעין אינה מבחינה בו",
        "遠ざかる地平 — 目が見分けられない境",
        "退去的地平线——目光分辨不出的界限",
    ]),
    // site
    ("l'instruction, la direction visée — de yāřāh, viser", [
        "instruction, the direction aimed at — from yāřāh, to aim",
        "la instrucción, la dirección apuntada — de yāřāh, apuntar",
        "die Weisung, die angezielte Richtung — von yāřāh, zielen",
        "ההוראה, הכיוון שאליו מכוונים – מן השורש ירה, לכוון אל מטרה",
        "教え、目指す方向 — yāřāh、狙うことから",
        "教导，所瞄准的方向——来自 yāřāh，瞄准",
    ]),
    // site
    ("l'intraduisible hébreu", [
        "the Hebrew untranslatable",
        "el intraducible hebreo",
        "das hebräische Unübersetzbare",
        "הבלתי־מתורגם העברי",
        "ヘブライ語の翻訳不能語",
        "希伯来不可译词",
    ]),
    // site
    ("la Loi", [
        "the Law",
        "la Ley",
        "das Gesetz",
        "חמישה חומשי תורה; החוק",
        "律法",
        "律法",
    ]),
    // site
    ("la conformité structurelle au bon fonctionnement du réel", [
        "structural conformity to the right functioning of reality",
        "la conformidad estructural con el buen funcionamiento de lo real",
        "die strukturelle Übereinstimmung mit dem rechten Funktionieren des Wirklichen",
        "ההתאמה המבנית לפעולה התקינה של המציאות",
        "現実の正しい働きへの構造的な合致",
        "在结构上合乎实在的正常运作",
    ]),
    // site
    ("la déviation — de ḥātāʾ, rater sa cible", [
        "deviation — from ḥātāʾ, to miss one's target",
        "la desviación — de ḥātāʾ, errar el blanco",
        "die Abweichung — von ḥātāʾ, sein Ziel verfehlen",
        "הסטייה – מן השורש חטא, להחטיא את המטרה",
        "逸れること — ḥātāʾ、的を外すことから",
        "偏离——来自 ḥātāʾ，射偏目标",
    ]),
    // site
    ("la gorge, le souffle — le principe vital concret et incarné", [
        "the throat, the breath — the concrete, embodied vital principle",
        "la garganta, el aliento — el principio vital concreto y encarnado",
        "die Kehle, der Atem — das konkrete, verkörperte Lebensprinzip",
        "הגרון, הנשימה – עקרון החיים המוחשי, שבגוף",
        "喉、息 — 具体的で身体を持った生命の原理",
        "喉咙、气息——具体而有血肉的生命原理",
    ]),
    // site
    ("la source", [
        "the source",
        "la fuente",
        "die Quelle",
        "המקור",
        "原語",
        "原文",
    ]),
    // site
    ("le **corps à 21 px** et non 16, parce que la fonte a une chasse étroite et que du texte clair sur un fond sombre paraît plus petit qu'il ne l'est", [
        "**body text at 21 px** rather than 16, because the typeface is narrow and light text on a dark background looks smaller than it is",
        "el **cuerpo a 21 px** y no a 16, porque la tipografía es estrecha y un texto claro sobre fondo oscuro parece más pequeño de lo que es",
        "der **Fließtext in 21 px** statt 16, weil die Schrift schmal läuft und heller Text auf dunklem Grund kleiner wirkt, als er ist",
        "**גוף טקסט ב־21 px** ולא 16, כי לגופן יש רוחב צר, וטקסט בהיר על רקע כהה נראה קטן ממה שהוא באמת",
        "**本文は21 px**で、16ではありません。このフォントは字幅が狭く、暗い背景の明るい文字は実際より小さく見えるからです",
        "**正文 21 px**，而不是 16，因为这款字体字宽较窄，而深色背景上的浅色文字看起来比实际更小",
    ]),
    // site
    ("le corpus entier", [
        "the whole corpus",
        "el corpus entero",
        "das ganze Korpus",
        "הקורפוס כולו",
        "コーパス全体",
        "整个语料",
    ]),
    // site
    ("le domaine bas du silence et de l'attente, où descend tout mort", [
        "the low realm of silence and waiting, where every dead person goes down",
        "el dominio bajo del silencio y de la espera, adonde desciende todo muerto",
        "das untere Reich der Stille und des Wartens, in das jeder Tote hinabsteigt",
        "התחום התחתון של הדממה וההמתנה, שאליו יורד כל מת",
        "沈黙と待機の低い領域、すべての死者が下るところ",
        "沉默与等待的低处，一切死者都下到那里",
    ]),
    // site
    ("le nom propre hébreu", [
        "the Hebrew proper name",
        "el nombre propio hebreo",
        "der hebräische Eigenname",
        "השם הפרטי העברי",
        "ヘブライ語の固有名詞",
        "希伯来专有名词",
    ]),
    // site
    ("le poids — de kāvéd, être lourd : la pesanteur d'une réalité dans l'ordre", [
        "weight — from kāvéd, to be heavy: the heaviness of a reality within the order",
        "el peso — de kāvéd, ser pesado: la gravedad de una realidad en el orden",
        "das Gewicht — von kāvéd, schwer sein: die Schwere einer Wirklichkeit in der Ordnung",
        "המשקל – מן השורש כבד, להיות כבד: כובדה של מציאות בתוך הסדר",
        "重み — kāvéd、「重い」から。秩序の中での現実の重さ",
        "分量——来自 kāvéd，重：一个实在在秩序里的重量",
    ]),
    // site
    ("le rappel quotidien est une **notification locale**. Il est préparé sur l'appareil à partir de la date : rien n'est demandé à un serveur, et il n'existe nulle part de liste de qui lit une Bible et à quelle heure ;", [
        "the daily reminder is a **local notification**. It is prepared on the device from the date: nothing is requested from a server, and nowhere is there a list of who reads a Bible and at what time;",
        "el recordatorio diario es una **notificación local**. Se prepara en el dispositivo a partir de la fecha: no se pide nada a un servidor, y no existe en ningún lugar una lista de quién lee una Biblia y a qué hora;",
        "die tägliche Erinnerung ist eine **lokale Benachrichtigung**. Sie wird auf dem Gerät aus dem Datum erzeugt: Nichts wird von einem Server abgefragt, und nirgends gibt es eine Liste, wer eine Bibel liest und zu welcher Uhrzeit;",
        "התזכורת היומית היא **התראה מקומית**. היא מוכנה במכשיר לפי התאריך: שום דבר אינו מתבקש משרת, ואין בשום מקום רשימה של מי קורא בתנ״ך ובאיזו שעה;",
        "毎日のリマインダーは**ローカル通知**です。日付をもとに端末上で用意されるため、サーバーには何も問い合わせません。誰が何時に聖書を読んでいるかの一覧は、どこにも存在しません。",
        "每日提醒是**本地通知**。它在设备上根据日期生成：不向服务器索取任何内容，任何地方都不存在“谁在几点读圣经”的名单；",
    ]),
    // site
    ("le rapport d'erreur **ne joint ni capture d'écran, ni hiérarchie de vues, ni donnée personnelle** — ces options sont désactivées explicitement dans le code, qui est public ;", [
        "the error report **attaches no screenshot, no view hierarchy and no personal data** — these options are explicitly disabled in the code, which is public;",
        "el informe de error **no adjunta ni captura de pantalla, ni jerarquía de vistas, ni datos personales** — estas opciones están desactivadas explícitamente en el código, que es público;",
        "der Fehlerbericht **hängt weder Bildschirmfoto noch Ansichtshierarchie noch personenbezogene Daten an** — diese Optionen sind im Code, der öffentlich ist, ausdrücklich deaktiviert;",
        "דוח השגיאה **אינו מצרף צילום מסך, היררכיית תצוגות או מידע אישי** — אפשרויות אלה מושבתות במפורש בקוד, שהוא פומבי;",
        "エラーレポートには**スクリーンショット、ビュー階層、個人データを一切添付しません**。これらのオプションは、公開されているコードの中で明示的に無効にしています。",
        "错误报告**不附带截图、视图层级或任何个人数据**——这些选项已在公开的代码中明确关闭；",
    ]),
    // site
    ("le widget et la lecture fonctionnent en mode avion.", [
        "the widget and reading work in airplane mode.",
        "el widget y la lectura funcionan en modo avión.",
        "das Widget und das Lesen funktionieren im Flugmodus.",
        "הווידג׳ט והקריאה פועלים במצב טיסה.",
        "ウィジェットと閲覧は機内モードでも動きます。",
        "小组件和阅读在飞行模式下也能使用。",
    ]),
    // site
    ("les animations s'effacent quand le système demande moins de mouvement", [
        "animations turn off when the system asks for less motion",
        "las animaciones se desactivan cuando el sistema pide menos movimiento",
        "Animationen werden ausgeblendet, wenn das System weniger Bewegung verlangt",
        "האנימציות נעלמות כשהמערכת מבקשת פחות תנועה",
        "システムが動きを減らすよう求めると、アニメーションは消えます",
        "当系统要求减少动态效果时，动画随之消失",
    ]),
    // site
    ("les parutions vous sont signalées **sans rien envoyer**, tant que vous n'activez pas les notifications distantes : l'app compare le corpus qu'elle vient de télécharger à ce qu'elle en savait, et vous prévient elle-même ;", [
        "new releases are announced to you **without sending anything**, as long as you do not turn on remote notifications: the app compares the corpus it has just downloaded with what it knew of it, and tells you itself;",
        "las nuevas publicaciones se le señalan **sin enviar nada**, mientras no active las notificaciones remotas: la aplicación compara el corpus que acaba de descargar con lo que sabía de él, y le avisa ella misma;",
        "neue Veröffentlichungen werden Ihnen gemeldet, **ohne dass etwas gesendet wird**, solange Sie keine Remote-Benachrichtigungen einschalten: Die App vergleicht das gerade heruntergeladene Korpus mit dem, was sie davon wusste, und benachrichtigt Sie selbst;",
        "הודעות על פרסומים חדשים מגיעות אליכם **בלי לשלוח דבר**, כל עוד לא הפעלתם התראות מרוחקות: האפליקציה משווה את הכתבים שהורידה זה עתה למה שידעה עליהם, ומודיעה לכם בעצמה;",
        "リモート通知をオンにしないかぎり、新しい公開は**何も送信せずに**お知らせします。アプリが、ダウンロードしたばかりの書物を、それまでに把握していた内容と比べ、自分で通知します。",
        "只要您不开启远程通知，新发布的内容会在**不发送任何数据**的情况下通知您：应用会把刚下载的语料与它此前所知的内容进行比较，然后自己提醒您；",
    ]),
    // app
    ("les versets les plus repris", [
        "the most-shared verses",
        "los versículos más compartidos",
        "die meistgeteilten Verse",
        "הפסוקים שחוזרים אליהם הכי הרבה",
        "最もよく引かれる節",
        "最常被引用的经节",
    ]),
    // app
    ("lire le corpus à plusieurs", [
        "read the corpus together",
        "leer el corpus en grupo",
        "den Korpus gemeinsam lesen",
        "לקרוא את הקורפוס יחד",
        "皆で本文を読む",
        "一起阅读语料",
    ]),
    // site
    ("livres", [
        "books",
        "libros",
        "Bücher",
        "ספרים",
        "書",
        "书卷",
    ]),
    // site
    ("malʾākh", [
        "malʾākh",
        "malʾākh",
        "malʾākh",
        "malʾākh",
        "malʾākh（マㇽ゚アーッㇵ）",
        "malʾākh（玛勒阿¯赫）",
    ]),
    // site
    ("mot hébreu", [
        "Hebrew word",
        "palabra hebrea",
        "hebräisches Wort",
        "מילה עברית",
        "ヘブライ語の単語",
        "希伯来词",
    ]),
    // site
    ("nom propre hébreu", [
        "Hebrew proper name",
        "nombre propio hebreo",
        "hebräischer Eigenname",
        "שם פרטי עברי",
        "ヘブライ語の固有名詞",
        "希伯来专有名词",
    ]),
    // site
    ("nèfèsh", [
        "nèfèsh",
        "nèfèsh",
        "nèfèsh",
        "nèfèsh",
        "nèfèsh（ネフェㇱ）",
        "nèfèsh（聂斐什）",
    ]),
    // site
    ("or sombre sur le fond profond — **5,72:1**, niveau AA", [
        "dark gold on the deep background — **5.72:1**, level AA",
        "oro oscuro sobre el fondo profundo — **5,72:1**, nivel AA",
        "dunkles Gold auf dem tiefen Hintergrund — **5,72:1**, Stufe AA",
        "זהב כהה על הרקע העמוק — **5.72:1**, רמת AA",
        "濃い背景の上の暗い金色——**5.72:1**、AAレベル",
        "深色底上的暗金色——**5.72:1**，AA 级",
    ]),
    // site
    ("pleinement ajusté à sa destination dans l'ordre", [
        "fully fitted to its purpose within the order",
        "plenamente ajustado a su destino en el orden",
        "voll auf seine Bestimmung in der Ordnung abgestimmt",
        "מותאם לגמרי לייעודו בתוך הסדר",
        "秩序の中で、その行き先に完全に合っている",
        "在秩序中完全合乎它的去向",
    ]),
    // site
    ("publics", [
        "public",
        "públicos",
        "öffentlich",
        "פתוחים לציבור",
        "公開",
        "公开",
    ]),
    // site
    ("péché", [
        "sin",
        "pecado",
        "Sünde",
        "עבירה על הדת או על המוסר",
        "罪",
        "罪",
    ]),
    // site
    ("texte or sur le bordeaux de la marque — **7,97:1**, niveau AAA", [
        "gold text on the brand burgundy — **7.97:1**, level AAA",
        "texto oro sobre el burdeos de la marca — **7,97:1**, nivel AAA",
        "goldener Text auf dem Bordeaux der Marke — **7,97:1**, Stufe AAA",
        "טקסט זהוב על הבורדו של המותג — **7.97:1**, רמת AAA",
        "ブランドのボルドー上の金色の文字——**7.97:1**、AAAレベル",
        "品牌酒红色上的金色文字——**7.97:1**，AAA 级",
    ]),
    // site
    ("texte or sur le fond profond — **10,42:1**, niveau AAA", [
        "gold text on the deep background — **10.42:1**, level AAA",
        "texto oro sobre el fondo profundo — **10,42:1**, nivel AAA",
        "goldener Text auf dem tiefen Hintergrund — **10,42:1**, Stufe AAA",
        "טקסט זהוב על הרקע העמוק — **10.42:1**, רמת AAA",
        "濃い背景の上の金色の文字——**10.42:1**、AAAレベル",
        "深色底上的金色文字——**10.42:1**，AAA 级",
    ]),
    // site
    ("toute la feuille de style en unités relatives : le zoom et la taille de police du navigateur commandent réellement", [
        "the whole stylesheet in relative units: the browser's zoom and font size are really in control",
        "toda la hoja de estilos en unidades relativas: el zoom y el tamaño de letra del navegador mandan de verdad",
        "das gesamte Stylesheet in relativen Einheiten: Zoom und Schriftgröße des Browsers greifen wirklich",
        "כל גיליון הסגנונות ביחידות יחסיות: הזום וגודל הגופן של הדפדפן באמת שולטים",
        "スタイルシートはすべて相対単位です：ブラウザのズームとフォントサイズの設定が、実際に効きます",
        "整个样式表都使用相对单位：浏览器的缩放和字号设置真正起作用",
    ]),
    // site
    ("tsèdèq", [
        "tsèdèq",
        "tsèdèq",
        "tsèdèq",
        "tsèdèq",
        "tsèdèq（ツェデʿㇰ）",
        "tsèdèq（蔡戴刻）",
    ]),
    // site
    ("tōv", [
        "tōv",
        "tōv",
        "tōv",
        "tōv",
        "tōv（トーヴ）",
        "tōv（托¯弗）",
    ]),
    // site
    ("tōřāh", [
        "tōřāh",
        "tōřāh",
        "tōřāh",
        "tōřāh",
        "tōřāh（トーラー）",
        "tōřāh（托¯喇¯°）",
    ]),
    // site
    ("un **curseur de taille** pour le corpus, et pour le corpus seulement — agrandir le texte ne doit pas faire enfler les boutons autour", [
        "a **size slider** for the corpus, and for the corpus only — enlarging the text must not make the buttons around it swell",
        "un **control de tamaño** para el corpus, y solo para el corpus — agrandar el texto no debe hinchar los botones de alrededor",
        "ein **Größenregler** für den Korpus, und nur für den Korpus — den Text zu vergrößern, darf die Schaltflächen ringsum nicht aufblähen",
        "**מחוון גודל** לקורפוס, ולקורפוס בלבד — הגדלת הטקסט לא אמורה לנפח את הכפתורים שמסביב",
        "コーパスのための、コーパスだけの**サイズスライダー**——文字を大きくしても、周りのボタンまで大きくなってはいけません",
        "供语料使用、且只供语料使用的**字号滑块**——放大文字不应让周围的按钮跟着变大",
    ]),
    // site
    ("un **identifiant stable** chez ce fournisseur — une chaîne opaque qui ne dit rien de vous ;", [
        "a **stable identifier** at that provider — an opaque string that says nothing about you;",
        "un **identificador estable** en ese proveedor — una cadena opaca que no dice nada de usted;",
        "eine **stabile Kennung** bei diesem Anbieter — eine opake Zeichenkette, die nichts über Sie aussagt;",
        "**מזהה קבוע** אצל אותו ספק — מחרוזת אטומה שאינה אומרת דבר עליכם;",
        "そのサービスでの**固定の識別子**。あなたについて何も語らない、意味を持たない文字列です。",
        "该服务商处的**固定标识符**——一串不透露您任何信息的不透明字符；",
    ]),
    // site
    ("un réglage d'interligne, et un pour couper ou non les mots", [
        "a line spacing setting, and one to hyphenate words or not",
        "un ajuste de interlineado, y otro para cortar o no las palabras",
        "eine Einstellung für den Zeilenabstand und eine, um Wörter zu trennen oder nicht",
        "הגדרה של מרווח בין שורות, ואחת שקובעת אם לחלק מילים בסוף שורה",
        "行間の設定と、単語をハイフンで区切るかどうかの設定",
        "行距设置，以及是否断词的设置",
    ]),
    // site
    ("unités", [
        "units",
        "unidades",
        "Einheiten",
        "יחידות",
        "区分",
        "单元",
    ]),
    // site
    ("versets", [
        "verses",
        "versículos",
        "Verse",
        "פסוקים",
        "節",
        "节经文",
    ]),
    // site
    ("vos notes ;", [
        "your notes;",
        "sus notas;",
        "Ihre Notizen;",
        "ההערות שלכם;",
        "メモ",
        "您的笔记；",
    ]),
    // site
    ("vos surlignages — le passage, la couleur ;", [
        "your highlights — the passage, the color;",
        "sus resaltados — el pasaje, el color;",
        "Ihre Markierungen — die Stelle, die Farbe;",
        "הסימונים שלכם — הקטע, הצבע;",
        "マーカー（箇所と色）",
        "您划的重点——段落和颜色；",
    ]),
    // site
    ("votre **adresse électronique**, et seulement si le fournisseur la transmet. Apple ne la donne qu'à la première autorisation, GitHub uniquement si elle est publique.", [
        "your **email address**, and only if the provider passes it on. Apple gives it only at the first authorization, GitHub only if it is public.",
        "su **dirección de correo electrónico**, y solo si el proveedor la transmite. Apple solo la da en la primera autorización; GitHub, únicamente si es pública.",
        "Ihre **E-Mail-Adresse**, und nur, wenn der Anbieter sie übermittelt. Apple gibt sie nur bei der ersten Autorisierung heraus, GitHub nur, wenn sie öffentlich ist.",
        "**כתובת הדוא״ל** שלכם, ורק אם הספק מעביר אותה. Apple מוסרת אותה רק בהרשאה הראשונה, ו־GitHub רק אם היא ציבורית.",
        "**メールアドレス**。ただし、サービス側が渡す場合に限ります。Appleは最初の許可のときにだけ、GitHubは公開されている場合にだけ渡します。",
        "您的**电子邮箱地址**，且仅在服务商提供时才会收到。Apple 只在首次授权时提供，GitHub 只在地址公开时提供。",
    ]),
    // site
    ("votre position de lecture.", [
        "your reading position.",
        "su posición de lectura.",
        "Ihre Leseposition.",
        "מיקום הקריאה שלכם.",
        "読んでいる位置",
        "您的阅读位置。",
    ]),
    // site
    ("{0} dans le lexique de La Bible ONT.", [
        "{0} in the lexicon of the ONT Bible.",
        "{0} en el léxico de la Biblia ONT.",
        "{0} im Lexikon der ONT-Bibel.",
        "{0} בלקסיקון של התנ״ך ONT.",
        "ONT聖書の語彙集における{0}。",
        "ONT 圣经词汇表中的{0}。",
    ]),
    // site
    ("{0} des {1} livres attendent leur restitution. Le sommaire dit lesquels se lisent aujourd'hui.", [
        "{0} of the {1} books await their restoration. The contents say which can be read today.",
        "{0} de los {1} libros esperan su restitución. El índice dice cuáles se pueden leer hoy.",
        "{0} der {1} Bücher warten auf ihre Wiederherstellung. Das Inhaltsverzeichnis sagt, welche sich heute lesen lassen.",
        "{0} מתוך {1} הספרים ממתינים לשחזורם. התוכן מראה אילו אפשר לקרוא היום.",
        "{1}書のうち{0}書が復元を待っています。いま読める書は目次にあります。",
        "{1} 卷书中有 {0} 卷等待复原。目录列出了现在可读的书卷。",
    ]),
    // site
    ("{0} livres sur {1}. Le compte est public, et il est tenu par le pipeline lui-même — ces chiffres viennent du corpus, ils ne sont pas recopiés à la main.", [
        "{0} books out of {1}. The count is public, and it is kept by the pipeline itself — these numbers come from the corpus, they are not copied by hand.",
        "{0} libros de {1}. La cuenta es pública, y la lleva el propio pipeline — estas cifras vienen del corpus, no se copian a mano.",
        "{0} von {1} Büchern. Die Zählung ist öffentlich, und die Pipeline selbst führt sie — diese Zahlen kommen aus dem Korpus, sie werden nicht von Hand abgeschrieben.",
        "{0} ספרים מתוך {1}. הספירה פומבית, והצינור עצמו מנהל אותה – המספרים האלה באים מהקורפוס, הם אינם מועתקים ביד.",
        "{1}書のうち{0}書。この数は公開されていて、パイプラインそのものが数えています — 数字はコーパスから来ており、手で写したものではありません。",
        "{1}卷中的{0}卷。这个数字是公开的，由流水线本身记录——这些数字来自语料，不是手抄的。",
    ]),
    // site
    ("{0}. {1} dans le lexique de La Bible ONT : ce qu'il porte, les formes où il paraît, et ce qu'il devient en français.", [
        "{0}. {1}, in the lexicon of La Bible ONT: what it carries, the forms it appears in, and what it becomes in French.",
        "{0}. {1}, en el léxico de La Bible ONT: lo que lleva en sí, las formas en que aparece y en qué se convierte en francés.",
        "{0}. {1}, im Lexikon von La Bible ONT: was es trägt, in welchen Formen es vorkommt und was im Französischen daraus wird.",
        "{0}. {1}, בלקסיקון של La Bible ONT: מה הוא נושא, באילו צורות הוא מופיע, ומה נעשה ממנו בצרפתית.",
        "{0}。{1}。La Bible ONTの語彙より、この語が何を担い、どの形で現れ、フランス語でどう訳されるかを示します。",
        "{0}。{1}，收于 La Bible ONT 词汇：它承载着什么，以哪些词形出现，译成法语时又成为什么。",
    ]),
    // site
    ("{0}. {1} dans le lexique de La Bible ONT : qui le porte, ce que ce nom dit de lui, et où le texte l'écrit.", [
        "{0}. {1}, in the lexicon of La Bible ONT: who bears it, what the name says of its bearer, and where the text writes it.",
        "{0}. {1}, en el léxico de La Bible ONT: quién lo lleva, qué dice de él ese nombre y dónde lo escribe el texto.",
        "{0}. {1}, im Lexikon von La Bible ONT: wer ihn trägt, was der Name über ihn sagt und wo der Text ihn schreibt.",
        "{0}. {1}, בלקסיקון של La Bible ONT: מי נושא אותו, מה השם אומר על נושאו, והיכן הטקסט כותב אותו.",
        "{0}。{1}。La Bible ONTの語彙より、だれの名か、その名が担い手について何を語るか、本文のどこに書かれているかを示します。",
        "{0}。{1}，收于 La Bible ONT 词汇：谁拥有这个名字，它诉说了什么，经文又在哪里写下它。",
    ]),
    // site
    ("{{Baraʾ|baraʾ}} n'est pas un acte d'artisan. C'est un acte de roi : inaugurer un espace, attribuer des rôles, mettre en fonction. Le cosmos ne sort pas d'une usine — il est inauguré comme on inaugure un Temple.", [
        "{{Baraʾ|baraʾ}} is not a craftsman's act. It is a king's act: to inaugurate a space, assign roles, put into function. The cosmos does not come out of a factory — it is inaugurated the way a Temple is inaugurated.",
        "{{Baraʾ|baraʾ}} no es un acto de artesano. Es un acto de rey: inaugurar un espacio, asignar funciones, poner en funcionamiento. El cosmos no sale de una fábrica — se inaugura como se inaugura un Templo.",
        "{{Baraʾ|baraʾ}} ist keine Handwerkertat. Es ist eine Königstat: einen Raum einweihen, Rollen zuweisen, in Funktion setzen. Der Kosmos kommt nicht aus einer Fabrik — er wird eingeweiht, wie man einen Tempel einweiht.",
        "{{Baraʾ|baraʾ}} (<<בָּרָא>>) אינו מעשה של בעל מלאכה. זה מעשה של מלך: לחנוך מרחב, להקצות תפקידים, להכניס לפעולה. הקוסמוס אינו יוצא מבית חרושת – הוא נחנך כמו שחונכים מקדש.",
        "{{Baraʾ|baraʾ}}（バーラーʾ）は職人の行為ではありません。王の行為です。空間を開き、役割を割り当て、働きに就かせること。宇宙は工場から出てくるのではありません — 神殿が奉献されるように、奉献されるのです。",
        "{{Baraʾ|baraʾ}}（巴¯喇¯′）不是工匠的行为。它是君王的行为：开启一个空间，分派角色，使之运作。宇宙不是从工厂里出来的——它像圣殿落成那样被开启。",
    ]),
    // site
    ("{{Bāřāʾ|baraʾ}} n'est pas un acte d'artisan. C'est un acte de roi : inaugurer un espace, attribuer des rôles, mettre en fonction. Le cosmos ne sort pas d'une usine — il est inauguré comme on inaugure un Temple. Et un Temple commence à exister le jour où l'on y entre pour y résider.", [
        "{{Bāřāʾ|baraʾ}} is not a craftsman's act. It is a king's act: inaugurating a space, assigning roles, putting into function. The cosmos does not come out of a factory — it is inaugurated as a Temple is inaugurated. And a Temple begins to exist on the day one enters it to dwell there.",
        "{{Bāřāʾ|baraʾ}} no es un acto de artesano. Es un acto de rey: inaugurar un espacio, atribuir papeles, poner en función. El cosmos no sale de una fábrica — es inaugurado como se inaugura un Templo. Y un Templo empieza a existir el día en que se entra en él para residir allí.",
        "{{Bāřāʾ|baraʾ}} ist kein Akt eines Handwerkers. Es ist ein Akt eines Königs: einen Raum einweihen, Rollen zuweisen, in Funktion setzen. Der Kosmos kommt nicht aus einer Fabrik — er wird eingeweiht, wie man einen Tempel einweiht. Und ein Tempel beginnt an dem Tag zu existieren, an dem man ihn betritt, um darin zu wohnen.",
        "הפועל {{Bāřāʾ|baraʾ}} (<<בָּרָא>>) אינו מעשה של בעל מלאכה. זה מעשה של מלך: לחנוך מרחב, להקצות תפקידים, להכניס לפעולה. הקוסמוס אינו יוצא ממפעל – הוא נחנך כמו שחונכים מקדש. ומקדש מתחיל להתקיים ביום שנכנסים אליו כדי לשכון בו.",
        "{{Bāřāʾ|baraʾ}}（バーラーʾ）は職人の行為ではありません。王の行為です。空間を開き、役割を割り当て、機能させること。宇宙は工場から出てくるのではありません — 神殿が開かれるように、開かれるのです。そして神殿は、そこに住むために入るその日に、存在し始めます。",
        "{{Bāřāʾ|baraʾ}}（巴¯喇¯′） 不是工匠的动作。它是君王的动作：开启一个空间，分派角色，使之运作。宇宙不是从工厂里出来的——它像圣殿落成那样被开启。而一座圣殿，是在有人进去住下的那天才开始存在的。",
    ]),
    // site
    ("{{Bāřāʾ|baraʾ}} — orchestrer. Inaugurer dans l'existence fonctionnelle, attribuer des rôles. Son sujet est toujours {{ʾĔlohīm|ʾelohim}}, et jamais aucune matière première n'est mentionnée.", [
        "{{Bāřāʾ|baraʾ}} — to orchestrate. To inaugurate into functional existence, to assign roles. Its subject is always {{ʾĔlohīm|ʾelohim}}, and no raw material is ever mentioned.",
        "{{Bāřāʾ|baraʾ}} — orquestar. Inaugurar en la existencia funcional, atribuir papeles. Su sujeto es siempre {{ʾĔlohīm|ʾelohim}}, y nunca se menciona materia prima alguna.",
        "{{Bāřāʾ|baraʾ}} — orchestrieren. In die funktionale Existenz einführen, Rollen zuweisen. Sein Subjekt ist immer {{ʾĔlohīm|ʾelohim}}, und nie wird ein Rohstoff erwähnt.",
        "הפועל {{Bāřāʾ|baraʾ}} (<<בָּרָא>>) – לערוך, לתת לכול תפקיד. לחנוך אל הקיום, להקצות תפקידים. הנושא שלו הוא תמיד {{ʾĔlohīm|ʾelohim}} (<<אֱלֹהִים>>), ואף פעם אין אזכור של חומר גלם.",
        "{{Bāřāʾ|baraʾ}}（バーラーʾ） — 指揮して整える。機能としての存在へと始動させ、役割を割り当てること。その主語はいつも{{ʾĔlohīm|ʾelohim}}（エ˘ロ゚ヒーㇺ）で、原材料が述べられることは一度もありません。",
        "{{Bāřāʾ|baraʾ}}（巴¯喇¯′）——统筹安排。开启进入功能上的存在，分派角色。它的主语总是 {{ʾĔlohīm|ʾelohim}}（艾˘罗熙¯姆），而且从不提到任何原材料。",
    ]),
    // site
    ("{{Yātsař|yatsar}} — façonner. Le verbe du potier : donner une forme. En Genèse 2:7, la matière est nommée.", [
        "{{Yātsař|yatsar}} — to shape. The potter's verb: to give a form. In Genesis 2:7, the material is named.",
        "{{Yātsař|yatsar}} — modelar. El verbo del alfarero: dar una forma. En Génesis 2:7, la materia se nombra.",
        "{{Yātsař|yatsar}} — formen. Das Verb des Töpfers: eine Form geben. In Genesis 2,7 wird der Stoff genannt.",
        "הפועל {{Yātsař|yatsar}} (<<יָצַר>>) – לעצב. פועלו של הקדר: לתת צורה. בבראשית ב, ז החומר נקרא בשמו.",
        "{{Yātsař|yatsar}}（ヤーツァㇽ） — 形づくる。陶工の動詞で、形を与えることです。創世記2章7節では、その素材の名が挙げられています。",
        "{{Yātsař|yatsar}}（雅¯察尔）——塑造。陶匠的动词：赋予形状。在创世记2章7节，材料被点了名。",
    ]),
    // site
    ("{{ʿĀsāh|ʿasah}} — mettre en place. La dimension structurelle de la parole : sa réalisation concrète.", [
        "{{ʿĀsāh|ʿasah}} — to set in place. The structural dimension of speech: its concrete realization.",
        "{{ʿĀsāh|ʿasah}} — poner en su lugar. La dimensión estructural de la palabra: su realización concreta.",
        "{{ʿĀsāh|ʿasah}} — einrichten. Die strukturelle Dimension des Wortes: seine konkrete Verwirklichung.",
        "הפועל {{ʿĀsāh|ʿasah}} (<<עָשָׂה>>) – להעמיד במקום. הממד המבני של הדיבור: מימושו המוחשי.",
        "{{ʿĀsāh|ʿasah}}（ʿアーサー） — 据える。言葉の構造的な面、その具体的な実現。",
        "{{ʿĀsāh|ʿasah}}（亚¯萨¯°）——安置到位。话语在结构上的一面：它具体的实现。",
    ]),
    // site
    ("~Dikaiosunē~ est une vertu de la cité, une qualité morale du sujet. {{Tsèdèq|tsedeq}} est un état du monde : l'ordre juste, ce qui est ajusté. Tout le droit divin hébraïque se lit de travers dès qu'on remplace un état de l'ordre par une qualité de la personne.", [
        "~Dikaiosunē~ is a virtue of the city, a moral quality of the subject. {{Tsèdèq|tsedeq}} is a state of the world: the right order, what is adjusted. All of Hebrew divine law is misread as soon as a state of the order is replaced by a quality of the person.",
        "~Dikaiosunē~ es una virtud de la ciudad, una cualidad moral del sujeto. {{Tsèdèq|tsedeq}} es un estado del mundo: el orden justo, lo que está ajustado. Todo el derecho divino hebreo se lee al revés en cuanto se sustituye un estado del orden por una cualidad de la persona.",
        "~Dikaiosunē~ ist eine Tugend der Stadt, eine moralische Eigenschaft des Subjekts. {{Tsèdèq|tsedeq}} ist ein Zustand der Welt: die rechte Ordnung, das Zurechtgefügte. Das ganze hebräische göttliche Recht wird schief gelesen, sobald man einen Zustand der Ordnung durch eine Eigenschaft der Person ersetzt.",
        "המילה ~Dikaiosunē~ היא מידה טובה של העיר, תכונה מוסרית של האדם. {{Tsèdèq|tsedeq}} (<<צֶדֶק>>) הוא מצב של העולם: הסדר הנכון, מה שמכוונן. כל המשפט האלוהי שבמקרא נקרא בעיוות ברגע שמחליפים מצב של הסדר בתכונה של האדם.",
        "~Dikaiosunē~は都市の徳、主体の道徳的な性質です。{{Tsèdèq|tsedeq}}（ツェデʿㇰ）は世界の状態です。正しい秩序、整えられたもの。秩序の状態を人の性質に置きかえたとたん、ヘブライの神の法のすべてが歪んで読まれます。",
        "~Dikaiosunē~ 是城邦的美德，是主体的道德品质。{{Tsèdèq|tsedeq}}（蔡戴刻） 是世界的一种状态：公正的秩序，调准了的东西。一旦把秩序的状态换成人的品质，希伯来的整套神圣律法就全读歪了。",
    ]),
    // site
    ("« Créer » ne veut pas dire fabriquer", [
        "“Create” does not mean manufacture",
        "«Crear» no quiere decir fabricar",
        "„Schaffen“ heißt nicht herstellen",
        "\"ברא\" אינו \"ייצר\"",
        "「創造する」は製造することではない",
        "“创造”不等于制造",
    ]),
    // site
    ("À la suite, les versets coulent en prose et leurs numéros passent en exposant — c'est la lecture suivie. En blocs, chaque verset se tient seul : c'est le mode d'étude.", [
        "Continuous, the verses flow as prose and their numbers move to superscript: this is continuous reading. In blocks, each verse stands alone: this is study mode.",
        "Seguidos, los versículos fluyen como prosa y sus números pasan a superíndice: es la lectura continua. En bloques, cada versículo está solo: es el modo de estudio.",
        "Fortlaufend fließen die Verse als Prosa, und ihre Nummern rücken hoch: Das ist die fortlaufende Lektüre. In Blöcken steht jeder Vers für sich: Das ist der Studienmodus.",
        "ברצף, הפסוקים זורמים כפרוזה ומספריהם עולים לכתב עילי: זו הקריאה הרציפה. בגושים, כל פסוק עומד לבדו: זה מצב הלימוד.",
        "続けて表示すると、節は散文のように流れ、節番号は上付きになります。これが通読です。ブロック表示では、一節ずつが独立します。これが学習モードです。",
        "连续排列时，经节如散文般流动，节号变为上标：这是通读。分块排列时，每节独立成段：这是研读模式。",
    ]),
    // app
    ("À venir", [
        "Coming Soon",
        "Próximamente",
        "Demnächst",
        "בקרוב",
        "近日公開",
        "即将推出",
    ]),
    // app
    ("Échanges", [
        "Discussions",
        "Conversaciones",
        "Austausch",
        "שיח",
        "対話",
        "交流",
    ]),
    // site
    ("Écrire une note", [
        "Write a note",
        "Escribir una nota",
        "Eine Notiz schreiben",
        "כתיבת הערה",
        "メモを書く",
        "写笔记",
    ]),
    // site
    ("Écrivez à [contact@ontbible.com](mailto:contact@ontbible.com). Aucun délai n'est promis — le projet est porté par une personne — mais tout ce qui arrive est lu, et un blocage d'accessibilité passe devant le reste.", [
        "Write to [contact@ontbible.com](mailto:contact@ontbible.com). No response time is promised — the project is carried by one person — but everything that arrives is read, and an accessibility blocker goes ahead of everything else.",
        "Escriba a [contact@ontbible.com](mailto:contact@ontbible.com). No se promete ningún plazo — el proyecto lo lleva una sola persona — pero todo lo que llega se lee, y un bloqueo de accesibilidad pasa delante de todo lo demás.",
        "Schreiben Sie an [contact@ontbible.com](mailto:contact@ontbible.com). Eine Frist wird nicht versprochen — das Projekt wird von einer Person getragen —, aber alles, was ankommt, wird gelesen, und ein Barrierefreiheitsproblem geht allem anderen vor.",
        "כתבו אל [contact@ontbible.com](mailto:contact@ontbible.com). לא מובטח זמן תגובה — את הפרויקט מוביל אדם אחד — אבל כל מה שמגיע נקרא, וחסם נגישות קודם לכל השאר.",
        "[contact@ontbible.com](mailto:contact@ontbible.com)までご連絡ください。返信の期限はお約束できません——このプロジェクトは一人で運営しています——が、届いたものはすべて読みます。アクセシビリティの問題は、ほかより先に対応します。",
        "请写信至 [contact@ontbible.com](mailto:contact@ontbible.com)。我们不承诺回复时限——这个项目由一个人维持——但收到的每一封都会阅读，无障碍方面的障碍会优先处理。",
    ]),
    // app
    ("Élancée, une lettre de titre", [
        "Slender, a display letter",
        "Esbelta, una letra de título",
        "Schlank, eine Titelschrift",
        "תמירה, אות לכותרות",
        "すらりとした見出し用書体",
        "修长，标题字体",
    ]),
    // app
    ("Étroite, plus de texte par écran", [
        "Narrow, more text per screen",
        "Estrecha, más texto por pantalla",
        "Schmal, mehr Text pro Bildschirm",
        "צרה, יותר טקסט בכל מסך",
        "幅が狭く、一画面により多くの文字",
        "窄体，每屏显示更多文字",
    ]),
    // app
    ("Être prévenu des parutions", [
        "Get notified of new releases",
        "Recibir avisos de publicaciones",
        "Über Neuerscheinungen benachrichtigen",
        "קבלת הודעה על פרסומים",
        "新しい公開を通知",
        "接收新发布通知",
    ]),
    // app
    ("à venir", [
        "coming soon",
        "próximamente",
        "demnächst",
        "בקרוב",
        "近日公開",
        "即将推出",
    ]),
    // site
    ("âme", [
        "soul",
        "alma",
        "Seele",
        "החלק הרוחני, בניגוד לגוף",
        "魂",
        "灵魂",
    ]),
    // site
    ("éternité", [
        "everlasting",
        "eterno",
        "Ewigkeit",
        "העולם, היקום; ורק אחר כך – זמן",
        "永遠",
        "永远",
    ]),
    // site
    ("ʿōlām", [
        "ʿōlām",
        "ʿōlām",
        "ʿōlām",
        "ʿōlām",
        "ʿōlām（ʿオーラ゚ーㇺ）",
        "ʿōlām（俄¯拉¯姆）",
    ]),
    // app
    ("Ḥuqqot", [
        "Ḥuqqot",
        "Ḥuqqot",
        "Ḥuqqot",
        "חקות",
        "フッコート",
        "胡科特",
    ]),
    // site
    ("Ḥuqqot — ce qui est gravé et demeure", [
        "Ḥuqqot — what is engraved and remains",
        "Ḥuqqot — lo que está grabado y permanece",
        "Ḥuqqot — was eingraviert ist und bleibt",
        "חקות — מה שנחקק ונשאר",
        "フッコート——刻まれ、とどまるもの",
        "Ḥuqqot——刻下而长存的",
    ]),
    // site
    ("ḥātāʾ", [
        "ḥātāʾ",
        "ḥātāʾ",
        "ḥātāʾ",
        "ḥātāʾ",
        "ḥātāʾ（ʿハーターʾ）",
        "ḥātāʾ（海¯塔¯′）",
    ]),
];
