// Écrit par `scripts/porter-les-chaines.py` — ne pas modifier à la main.
//
// Une entrée par phrase française citée par `t("…")`, triée pour la
// recherche dichotomique. Ordre des colonnes : en, es, de, he, ja, zh-Hans.

pub(crate) static ENTRIES: &[(&str, [&str; 6])] = &[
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
    ("Accessibilité", [
        "Accessibility",
        "Accesibilidad",
        "Barrierefreiheit",
        "נגישות",
        "アクセシビリティ",
        "无障碍",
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
    // app
    ("Bible", [
        "Bible",
        "Biblia",
        "Bibel",
        "תנ״ך",
        "聖書",
        "圣经",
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
    ("Chercher", [
        "Search",
        "Buscar",
        "Suchen",
        "חיפוש",
        "検索",
        "搜索",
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
    ("Compte", [
        "Account",
        "Cuenta",
        "Konto",
        "חשבון",
        "アカウント",
        "账户",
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
    ("Continuer sur le site", [
        "Continue on the site",
        "Seguir en el sitio",
        "Auf der Website bleiben",
        "להמשיך באתר",
        "サイトで続ける",
        "继续浏览网站",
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
    ("Couper les mots resserre la justification et supprime les lézardes blanches d'une colonne étroite. Éteint par défaut : la césure hache les mots, et qui grossit le texte pour le voir se retrouve avec plus de coupures, pas moins.", [
        "Hyphenation tightens the justification and removes the white rivers of a narrow column. Off by default: it chops words, and whoever enlarges the text to see it ends up with more breaks, not fewer.",
        "Cortar las palabras ajusta la justificación y quita los ríos blancos de una columna estrecha. Apagado por defecto: el corte trocea las palabras, y quien agranda el texto para verlo acaba con más cortes, no con menos.",
        "Silbentrennung strafft den Blocksatz und tilgt die weißen Gassen einer schmalen Spalte. Standardmäßig aus: Sie zerhackt die Wörter, und wer den Text vergrößert, um ihn zu sehen, bekommt mehr Trennungen, nicht weniger.",
        "חיתוך מילים מהדק את היישור ומסלק את הנהרות הלבנים של טור צר. כבוי כברירת מחדל: החיתוך מקצץ את המילים, ומי שמגדיל את הטקסט כדי לראות אותו מקבל יותר חיתוכים, לא פחות.",
        "語の分割は両端揃えを引き締め、狭い段に生じる白い隙間を消します。初期設定ではオフです。分割は語を切り刻み、文字を大きくして読む人ほど、切れ目は減らずに増えるからです。",
        "断词能收紧两端对齐，消除窄栏里的白色缝隙。默认关闭：断词会把词切碎，而为了看清而放大文字的人，得到的断口只会更多，不会更少。",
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
    ("Elle ne touche que le texte, jamais la navigation ni ce panneau — une chrome qui grandit avec le corps mange la place où ce texte s'affiche. Le zoom du navigateur, lui, agrandit tout, et les deux se multiplient.", [
        "It touches only the text, never the navigation or this panel: chrome that grows with the body eats the room where the text is shown. The browser's zoom enlarges everything, and the two multiply.",
        "Solo toca el texto, nunca la navegación ni este panel: una interfaz que crece con el cuerpo se come el espacio donde se muestra el texto. El zoom del navegador, en cambio, lo agranda todo, y los dos se multiplican.",
        "Sie betrifft nur den Text, nie die Navigation oder dieses Feld: Eine Oberfläche, die mit dem Grundtext wächst, frisst den Platz, an dem der Text steht. Der Zoom des Browsers vergrößert alles, und beides multipliziert sich.",
        "הוא נוגע רק בטקסט, לעולם לא בניווט או בחלונית הזו: ממשק שגדל עם גוף הטקסט אוכל את המקום שבו הטקסט מוצג. הזום של הדפדפן מגדיל הכול, והשניים מוכפלים זה בזה.",
        "変わるのは本文だけで、ナビゲーションやこのパネルは変わりません。本文とともに大きくなる操作部は、本文を表示する場所を奪ってしまうからです。ブラウザのズームはすべてを拡大し、二つは掛け合わされます。",
        "它只改变正文，从不改变导航和这个面板：随正文一起变大的界面，会挤占正文显示的位置。浏览器的缩放则放大一切，两者相乘。",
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
    ("Géométrique — la fonte de l'édition imprimée", [
        "Geometric — the typeface of the printed edition",
        "Geométrica: la fuente de la edición impresa",
        "Geometrisch — die Schrift der gedruckten Ausgabe",
        "גאומטרית — הגופן של המהדורה המודפסת",
        "幾何学的 — 印刷版の書体",
        "几何体——印刷版所用字体",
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
    ("Introuvable", [
        "Not found",
        "No encontrada",
        "Nicht gefunden",
        "לא נמצא",
        "見つかりません",
        "未找到",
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
    ("La Bible ONT — accueil", [
        "ONT Bible — home",
        "La Biblia ONT — inicio",
        "ONT-Bibel — Startseite",
        "התנ״ך ONT — דף הבית",
        "ONT聖書 — ホーム",
        "ONT圣经 — 首页",
    ]),
    // site
    ("La Bible ONT — l'accueil", [
        "ONT Bible — home",
        "La Biblia ONT — inicio",
        "ONT-Bibel — Startseite",
        "התנ״ך ONT — דף הבית",
        "ONT聖書 — ホーム",
        "ONT圣经 — 首页",
    ]),
    // site
    ("La Bible ONT — מקרא הקדם", [
        "ONT Bible — מקרא הקדם",
        "La Biblia ONT — מקרא הקדם",
        "ONT-Bibel — מקרא הקדם",
        "התנ״ך ONT — מקרא הקדם",
        "ONT聖書 — מקרא הקדם",
        "ONT圣经 — מקרא הקדם",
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
    ("Largeur de la barre latérale", [
        "Sidebar width",
        "Anchura de la barra lateral",
        "Breite der Seitenleiste",
        "רוחב הסרגל הצדדי",
        "サイドバーの幅",
        "侧边栏宽度",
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
    ("Le corpus et l'application", [
        "The corpus and the app",
        "El corpus y la aplicación",
        "Der Korpus und die App",
        "הקורפוס והאפליקציה",
        "コーパスとアプリ",
        "文本与应用",
    ]),
    // site
    ("Le corpus et le code sont ", [
        "The corpus and the code are ",
        "El corpus y el código son ",
        "Korpus und Code sind ",
        "הקורפוס והקוד ",
        "コーパスとコードは",
        "文本与代码均已",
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
    ("Le lien est peut-être ancien, ou le passage n'a pas encore été traduit.", [
        "The link may be old, or the passage has not been translated yet.",
        "Puede que el enlace sea antiguo, o que el pasaje aún no esté traducido.",
        "Der Link ist vielleicht alt, oder die Stelle ist noch nicht übersetzt.",
        "ייתכן שהקישור ישן, או שהקטע עוד לא תורגם.",
        "リンクが古いか、その箇所がまだ翻訳されていないのかもしれません。",
        "链接也许已经过时，或者这段经文尚未译出。",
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
    ("Les quatre peaux de l'application, à l'identique. Mystique est née ici — c'est la nuit d'aubergine du site — et elle a été portée sur le téléphone ; les trois autres font le chemin inverse.", [
        "The app's four skins, identical. Mystique was born here, the site's aubergine night, and was carried over to the phone; the other three make the opposite journey.",
        "Los cuatro aspectos de la aplicación, idénticos. Mystique nació aquí, la noche de berenjena del sitio, y se llevó al teléfono; los otros tres hacen el camino inverso.",
        "Die vier Oberflächen der App, unverändert. Mystique ist hier entstanden, die auberginefarbene Nacht der Website, und wurde aufs Telefon übertragen; die drei anderen gehen den umgekehrten Weg.",
        "ארבעת המראות של האפליקציה, זהים. מיסטיק נולדה כאן, ליל החציל של האתר, והועברה לטלפון; שלושת האחרים עושים את הדרך ההפוכה.",
        "アプリの四つの外観を、そのままに。ミスティークはここで生まれたサイトの茄子色の夜で、のちに電話へ移されました。他の三つは逆の道をたどっています。",
        "应用的四种外观，原样呈现。Mystique 诞生于此，是网站的茄紫之夜，后来被搬到手机上；其余三种则走了相反的路。",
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
    ("Lexique", [
        "Lexicon",
        "Léxico",
        "Lexikon",
        "מילון",
        "辞典",
        "词典",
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
    ("L’installer", [
        "Install it",
        "Instálela",
        "Installieren",
        "להתקין",
        "インストール",
        "去安装",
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
    ("Navigation principale", [
        "Main navigation",
        "Navegación principal",
        "Hauptnavigation",
        "ניווט ראשי",
        "メインナビゲーション",
        "主导航",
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
    ("OK", [
        "OK",
        "OK",
        "OK",
        "אישור",
        "OK",
        "好",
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
    ("Ouvrir dans l’application La Bible ONT ?", [
        "Open in the ONT Bible app?",
        "¿Abrir en la aplicación La Biblia ONT?",
        "In der App ONT-Bibel öffnen?",
        "לפתוח באפליקציה התנ״ך ONT?",
        "ONT聖書アプリで開きますか？",
        "在 ONT圣经 应用中打开？",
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
    ("Qahal", [
        "Qahal",
        "Qahal",
        "Qahal",
        "קהל",
        "カハル",
        "卡哈尔",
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
        "在文本中搜索",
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
    // app
    ("Réglages de lecture", [
        "Reading settings",
        "Ajustes de lectura",
        "Leseeinstellungen",
        "הגדרות קריאה",
        "読書設定",
        "阅读设置",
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
    ("Sombre", [
        "Dark",
        "Oscuro",
        "Dunkel",
        "כהה",
        "ダーク",
        "深色",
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
    ("Toujours ouvrir dans l’app", [
        "Always open in the app",
        "Abrir siempre en la app",
        "Immer in der App öffnen",
        "לפתוח תמיד באפליקציה",
        "常にアプリで開く",
        "始终在应用中打开",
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
    ("Votre compte", [
        "Your account",
        "Su cuenta",
        "Ihr Konto",
        "החשבון שלך",
        "アカウント",
        "您的账户",
    ]),
    // site
    ("Vous ne l’avez pas ? ", [
        "Don't have it? ",
        "¿No la tiene? ",
        "Sie haben sie nicht? ",
        "אין לך אותה? ",
        "お持ちでない場合は",
        "还没有安装？",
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
    ("À la suite, les versets coulent en prose et leurs numéros passent en exposant — c'est la lecture suivie. En blocs, chaque verset se tient seul : c'est le mode d'étude.", [
        "Continuous, the verses flow as prose and their numbers move to superscript: this is continuous reading. In blocks, each verse stands alone: this is study mode.",
        "Seguidos, los versículos fluyen como prosa y sus números pasan a superíndice: es la lectura continua. En bloques, cada versículo está solo: es el modo de estudio.",
        "Fortlaufend fließen die Verse als Prosa, und ihre Nummern rücken hoch: Das ist die fortlaufende Lektüre. In Blöcken steht jeder Vers für sich: Das ist der Studienmodus.",
        "ברצף, הפסוקים זורמים כפרוזה ומספריהם עולים לכתב עילי: זו הקריאה הרציפה. בגושים, כל פסוק עומד לבדו: זה מצב הלימוד.",
        "続けて表示すると、節は散文のように流れ、節番号は上付きになります。これが通読です。ブロック表示では、一節ずつが独立します。これが学習モードです。",
        "连续排列时，经节如散文般流动，节号变为上标：这是通读。分块排列时，每节独立成段：这是研读模式。",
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
    ("Ḥuqqot", [
        "Ḥuqqot",
        "Ḥuqqot",
        "Ḥuqqot",
        "חקות",
        "フッコート",
        "胡科特",
    ]),
];
