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
    ("Ce que l'hébreu dit directement. Rien d'ajouté.", [
        "What the Hebrew says directly. Nothing added.",
        "Lo que el hebreo dice directamente. Nada añadido.",
        "Was das Hebräische unmittelbar sagt. Nichts hinzugefügt.",
        "מה שהעברית אומרת ישירות. דבר לא נוסף.",
        "ヘブライ語がそのまま語ること。何も足していません。",
        "希伯来文直接说出的。不添一字。",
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
        "Search for a word in ONT Bible — in the text, in the glosses, or in Hebrew. Results lead to the verse.",
        "Buscar una palabra en La Biblia ONT — en el texto, en las glosas o en hebreo. Los resultados llevan al versículo.",
        "Ein Wort in der ONT-Bibel suchen — im Text, in den Glossen oder auf Hebräisch. Die Treffer führen zum Vers.",
        "חיפוש מילה בהתנ״ך ONT — בטקסט, בביאורים או בעברית. התוצאות מובילות לפסוק.",
        "ONT聖書の中で語を検索 — 本文、注解、またはヘブライ語で。結果は該当の節へ導きます。",
        "在 ONT圣经 中查找词语——在正文、注解或希伯来文中。结果直达经节。",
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
    ("D'autres façons de se connecter arrivent.", [
        "Other ways to sign in are coming.",
        "Llegan otras formas de iniciar sesión.",
        "Weitere Anmeldewege kommen.",
        "דרכים נוספות להתחבר בדרך.",
        "他のサインイン方法も準備中です。",
        "更多登录方式即将推出。",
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
    // app
    ("Disposition", [
        "Layout",
        "Disposición",
        "Darstellung",
        "פריסה",
        "レイアウト",
        "排版",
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
    ("Elle ne touche que le texte, jamais la navigation ni ce panneau — une chrome qui grandit avec le corps mange la place où ce texte s'affiche. Le zoom du navigateur, lui, agrandit tout, et les deux se multiplient.", [
        "It touches only the text, never the navigation or this panel: chrome that grows with the body eats the room where the text is shown. The browser's zoom enlarges everything, and the two multiply.",
        "Solo toca el texto, nunca la navegación ni este panel: una interfaz que crece con el cuerpo se come el espacio donde se muestra el texto. El zoom del navegador, en cambio, lo agranda todo, y los dos se multiplican.",
        "Sie betrifft nur den Text, nie die Navigation oder dieses Feld: Eine Oberfläche, die mit dem Grundtext wächst, frisst den Platz, an dem der Text steht. Der Zoom des Browsers vergrößert alles, und beides multipliziert sich.",
        "הוא נוגע רק בטקסט, לעולם לא בניווט או בחלונית הזו: ממשק שגדל עם גוף הטקסט אוכל את המקום שבו הטקסט מוצג. הזום של הדפדפן מגדיל הכול, והשניים מוכפלים זה בזה.",
        "変わるのは本文だけで、ナビゲーションやこのパネルは変わりません。本文とともに大きくなる操作部は、本文を表示する場所を奪ってしまうからです。ブラウザのズームはすべてを拡大し、二つは掛け合わされます。",
        "它只改变正文，从不改变导航和这个面板：随正文一起变大的界面，会挤占正文显示的位置。浏览器的缩放则放大一切，两者相乘。",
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
    ("Fil d'Ariane", [
        "Breadcrumb",
        "Ruta de navegación",
        "Brotkrumen",
        "פירורי לחם",
        "パンくずリスト",
        "面包屑导航",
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
    ("Gloses", [
        "Glosses",
        "Glosas",
        "Glossen",
        "ביאורים",
        "注解",
        "注释",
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
    ("Intraduisibles et noms propres hébreux", [
        "Untranslatables and Hebrew proper names",
        "Intraducibles y nombres propios hebreos",
        "Unübersetzbares und hebräische Eigennamen",
        "בלתי־מתורגמים ושמות פרטיים עבריים",
        "翻訳不能語とヘブライ語の固有名詞",
        "不可译词与希伯来专有名词",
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
    ("L'accentuation", [
        "The emphasis",
        "El énfasis",
        "Die Hervorhebung",
        "ההדגשה",
        "強調",
        "强调",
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
    ("L'intraduisible", [
        "The untranslatable",
        "El intraducible",
        "Das Unübersetzbare",
        "הבלתי־מתורגם",
        "翻訳不能語",
        "不可译词",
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
        "ONT Bible is a restoration in progress. The corpus grows as the units are locked.",
        "La Biblia ONT es una restitución en curso. El corpus crece a medida que se cierran las unidades.",
        "Die ONT-Bibel ist eine Wiederherstellung im Werden. Das Korpus wächst, sobald die Einheiten abgeschlossen sind.",
        "התנ״ך ONT הוא שחזור בתהליך. הקורפוס מתרחב ככל שהיחידות ננעלות.",
        "ONT聖書は復元の途上にあります。単元が確定するにつれてコーパスは広がります。",
        "ONT圣经是一项正在进行的复原工作。随着各单元的锁定，语料不断扩展。",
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
    ("Le Corpus", [
        "The Corpus",
        "El corpus",
        "Das Korpus",
        "הקורפוס",
        "コーパス",
        "语料",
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
    // site
    ("Le mot à chercher", [
        "The word to search for",
        "La palabra que buscar",
        "Das gesuchte Wort",
        "המילה לחיפוש",
        "検索する語",
        "要查找的词",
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
    ("Le plan du corpus se remanie : une adresse d'hier peut nommer une partie qui a changé de nom. Le sommaire dit celles d'aujourd'hui.", [
        "The plan of the corpus is being reshaped: yesterday's address may name a part that has changed its name. The contents give today's.",
        "El plan del corpus se reorganiza: una dirección de ayer puede nombrar una parte que ha cambiado de nombre. El índice dice las de hoy.",
        "Der Aufbau des Korpus wird umgestaltet: Eine Adresse von gestern kann einen Teil nennen, der umbenannt wurde. Das Inhaltsverzeichnis nennt die heutigen.",
        "מבנה הקורפוס משתנה: כתובת מאתמול יכולה לציין חלק ששמו שונה. התוכן מראה את החלקים של היום.",
        "コーパスの構成は組み替えられています。以前のアドレスが、名前の変わった部分を指していることがあります。目次に現在の部分があります。",
        "语料的结构正在调整：旧的地址可能指向已更名的部分。目录列出了现在的各部分。",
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
    ("Le site", [
        "The site",
        "El sitio",
        "Die Website",
        "האתר",
        "サイト",
        "网站",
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
    ("Le verset du jour de La Bible ONT, et ce que l'assemblée des lecteurs portera.", [
        "ONT Bible's verse of the day, and what the assembly of readers will carry.",
        "El versículo del día de La Biblia ONT, y lo que llevará la asamblea de lectores.",
        "Der Vers des Tages der ONT-Bibel, und was die Versammlung der Lesenden tragen wird.",
        "פסוק היום של התנ״ך ONT, ומה שקהל הקוראים יישא.",
        "ONT聖書の今日の一節と、読者の集いがこれから担うもの。",
        "ONT圣经的每日经文，以及读者聚会将承载的内容。",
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
    // app
    ("Les cinq sons que le français n'a pas", [
        "The five sounds French doesn't have",
        "Los cinco sonidos que el francés no tiene",
        "Die fünf Laute, die das Französische nicht hat",
        "חמשת הצלילים שאין בצרפתית",
        "フランス語にない五つの音",
        "法语没有的五个音",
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
    ("Les intraduisibles", [
        "The untranslatables",
        "Los intraducibles",
        "Das Unübersetzbare",
        "הבלתי־מתורגמים",
        "翻訳不能語",
        "不可译词",
    ]),
    // site
    ("Les intraduisibles et les noms propres hébreux de La Bible ONT — les mots laissés debout, et pourquoi.", [
        "The untranslatables and Hebrew proper names of ONT Bible — the words left standing, and why.",
        "Los intraducibles y los nombres propios hebreos de La Biblia ONT — las palabras dejadas en pie, y por qué.",
        "Das Unübersetzbare und die hebräischen Eigennamen der ONT-Bibel — die stehen gelassenen Wörter, und warum.",
        "הבלתי־מתורגמים והשמות הפרטיים העבריים של התנ״ך ONT — המילים שהושארו עומדות, ולמה.",
        "ONT聖書の翻訳不能語とヘブライ語の固有名詞——訳さずに残した語と、その理由。",
        "ONT圣经中的不可译词与希伯来专有名词——原样保留的词语，以及缘由。",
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
    // site
    ("Les ḥuqqot de La Bible ONT — les régularités de l'ontologie hébraïque, énoncées comme des nécessités.", [
        "The ḥuqqot of ONT Bible — the regularities of Hebrew ontology, stated as necessities.",
        "Los ḥuqqot de La Biblia ONT — las regularidades de la ontología hebrea, enunciadas como necesidades.",
        "Die ḥuqqot der ONT-Bibel — die Gesetzmäßigkeiten der hebräischen Ontologie, als Notwendigkeiten ausgesprochen.",
        "החקות של התנ״ך ONT — הסדירויות של האונטולוגיה העברית, מנוסחות כהכרח.",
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
    ("Modifie votre profil", [
        "Edits your profile",
        "Edita su perfil",
        "Bearbeitet Ihr Profil",
        "עריכת הפרופיל",
        "プロフィールを編集します",
        "编辑您的个人资料",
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
    ("Noms complets", [
        "Full names",
        "Nombres completos",
        "Vollständige Namen",
        "שמות מלאים",
        "正式名",
        "完整名称",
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
    // site
    ("Pour ajouter une passkey, reconnectez-vous d'abord — la connexion doit dater de moins de dix minutes. Puis touchez « Ajouter » à nouveau.", [
        "To add a passkey, sign in again first — the sign-in must be less than ten minutes old. Then tap “Add” again.",
        "Para añadir una llave de acceso, vuelva a iniciar sesión primero — el inicio de sesión debe tener menos de diez minutos. Luego toque «Añadir» de nuevo.",
        "Um einen Passkey hinzuzufügen, melden Sie sich zuerst erneut an — die Anmeldung darf höchstens zehn Minuten alt sein. Tippen Sie dann erneut auf „Hinzufügen“.",
        "כדי להוסיף מפתח גישה, התחברו שוב קודם — ההתחברות צריכה להיות מלפני פחות מעשר דקות. אחר כך הקישו שוב על ״הוספה״.",
        "パスキーを追加するには、まずサインインし直してください——サインインから10分以内である必要があります。それから「追加」をもう一度タップしてください。",
        "要添加通行密钥，请先重新登录——登录须在十分钟以内。然后再次点按「添加」。",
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
    ("Prénom", [
        "First name",
        "Nombre",
        "Vorname",
        "שם פרטי",
        "名",
        "名",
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
    ("Quelque chose s'est mal passé de notre côté. Réessayez.", [
        "Something went wrong on our side. Try again.",
        "Algo salió mal de nuestro lado. Inténtelo de nuevo.",
        "Bei uns ist etwas schiefgelaufen. Versuchen Sie es erneut.",
        "משהו השתבש אצלנו. נסו שוב.",
        "こちら側で問題が発生しました。もう一度お試しください。",
        "我们这边出了点问题。请重试。",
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
    ("Tout", [
        "All",
        "Todo",
        "Alle",
        "הכול",
        "すべて",
        "全部",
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
    // app
    ("Un énoncé permanent ne se publie pas « en attente » : il se contredirait lui-même.", [
        "A permanent statement is not published as “pending”: it would contradict itself.",
        "Un enunciado permanente no se publica «pendiente»: se contradiría a sí mismo.",
        "Eine bleibende Aussage wird nicht „vorläufig“ veröffentlicht: Sie würde sich selbst widersprechen.",
        "קביעה קבועה אינה מתפרסמת ״בהמתנה״: היא הייתה סותרת את עצמה.",
        "恒久の言明を「保留中」のまま公開することはありません。それ自体と矛盾してしまうからです。",
        "永久的陈述不会以“待定”状态发布：那样会自相矛盾。",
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
    ("Une passkey vous connecte d'un regard ou d'un doigt — Face ID, Touch ID, ou le code de l'appareil —, sur ce site comme dans l'app. Elle s'ajoute au compte ouvert par Apple, Google ou GitHub, qui reste votre secours si vous la perdez.", [
        "A passkey signs you in with a glance or a finger — Face ID, Touch ID, or the device passcode — on this site as in the app. It adds to the account opened with Apple, Google or GitHub, which remains your fallback if you lose it.",
        "Una llave de acceso le conecta con una mirada o un dedo — Face ID, Touch ID o el código del dispositivo —, en este sitio como en la app. Se añade a la cuenta abierta con Apple, Google o GitHub, que sigue siendo su respaldo si la pierde.",
        "Ein Passkey meldet Sie mit einem Blick oder einem Finger an — Face ID, Touch ID oder der Gerätecode —, auf dieser Website wie in der App. Er kommt zum mit Apple, Google oder GitHub eröffneten Konto hinzu, das Ihr Ausweg bleibt, wenn Sie ihn verlieren.",
        "מפתח גישה מחבר אתכם במבט או במגע אצבע — Face ID, ‏Touch ID או קוד המכשיר — באתר הזה כמו באפליקציה. הוא מתווסף לחשבון שנפתח דרך Apple, ‏Google או GitHub, שנשאר הגיבוי שלכם אם תאבדו אותו.",
        "パスキーを使えば、視線ひとつ、指ひとつでサインインできます——Face ID、Touch ID、またはデバイスのパスコードで。このサイトでもアプリでも同じです。Apple、Google、GitHub で開いたアカウントに追加され、パスキーを失くしたときはそのアカウントが頼りになります。",
        "通行密钥让您一瞥或一触即可登录——Face ID、触控 ID 或设备密码——在本网站和应用中都一样。它附加在通过 Apple、Google 或 GitHub 开设的账户上，万一丢失，那个账户仍是您的后备。",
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
    ("Vous ne l’avez pas ? ", [
        "Don't have it? ",
        "¿No la tiene? ",
        "Sie haben sie nicht? ",
        "אין לך אותה? ",
        "お持ちでない場合は",
        "还没有安装？",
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
    ("brouillon", [
        "draft",
        "borrador",
        "Entwurf",
        "טיוטה",
        "草稿",
        "草稿",
    ]),
    // site
    ("dans une glose", [
        "in a gloss",
        "en una glosa",
        "in einer Glosse",
        "בביאור",
        "注解の中",
        "在注解中",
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
    ("la source", [
        "the source",
        "la fuente",
        "die Quelle",
        "המקור",
        "原語",
        "原文",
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
    ("nom propre hébreu", [
        "Hebrew proper name",
        "nombre propio hebreo",
        "hebräischer Eigenname",
        "שם פרטי עברי",
        "ヘブライ語の固有名詞",
        "希伯来专有名词",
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
    ("{0} des {1} livres attendent leur restitution. Le sommaire dit lesquels se lisent aujourd'hui.", [
        "{0} of the {1} books await their restoration. The contents say which can be read today.",
        "{0} de los {1} libros esperan su restitución. El índice dice cuáles se pueden leer hoy.",
        "{0} der {1} Bücher warten auf ihre Wiederherstellung. Das Inhaltsverzeichnis sagt, welche sich heute lesen lassen.",
        "{0} מתוך {1} הספרים ממתינים לשחזורם. התוכן מראה אילו אפשר לקרוא היום.",
        "{1}書のうち{0}書が復元を待っています。いま読める書は目次にあります。",
        "{1} 卷书中有 {0} 卷等待复原。目录列出了现在可读的书卷。",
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
    // site
    ("Écrire une note", [
        "Write a note",
        "Escribir una nota",
        "Eine Notiz schreiben",
        "כתיבת הערה",
        "メモを書く",
        "写笔记",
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
    ("à venir", [
        "coming soon",
        "próximamente",
        "demnächst",
        "בקרוב",
        "近日公開",
        "即将推出",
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
];
