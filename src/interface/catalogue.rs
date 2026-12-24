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
    ("Aucune couleur n'est écrite en blanc ou noir en dur, et rien dans la configuration ne force le thème clair : l'application suit le système. La liseuse propose en plus quatre peaux — parchemin, clair, sombre, mystique.", [
        "No color is hard-coded as white or black, and nothing in the configuration forces the light theme: the app follows the system. The reading view also offers four themes — Parchment, Light, Dark, Mystique.",
        "Ningún color está fijado en blanco o negro en el código, y nada en la configuración fuerza el tema claro: la aplicación sigue al sistema. La vista de lectura ofrece además cuatro temas — Pergamino, Claro, Oscuro, Mystique.",
        "Keine Farbe ist fest als Weiß oder Schwarz hinterlegt, und nichts in der Konfiguration erzwingt das helle Design: Die App folgt dem System. Die Leseansicht bietet zusätzlich vier Designs — Pergament, Hell, Dunkel, Mystique.",
        "אף צבע לא מוגדר בקוד כלבן או כשחור, ושום דבר בתצורה לא כופה את ערכת הנושא הבהירה: האפליקציה עוקבת אחרי המערכת. בנוסף, תצוגת הקריאה מציעה ארבע ערכות מראה — קלף, בהיר, כהה, Mystique.",
        "白や黒をハードコードした色はひとつもなく、設定で明るいテーマを強制する箇所もありません。アプリはシステムの設定に従います。さらにリーダーでは、羊皮紙、ライト、ダーク、Mystiqueの4つのスキンを選べます。",
        "没有任何颜色被硬编码为白色或黑色，配置中也没有任何地方强制使用浅色主题：应用跟随系统设置。阅读器另外提供四种外观——羊皮纸、浅色、深色、Mystique。",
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
    ("C'est pourquoi la fiche Mac porte **une case de moins** : le serveur d'Apple rend huit attributs pour le Mac et neuf pour l'iPhone et l'iPad. La case du texte agrandi n'y existe pas. **Ce n'est pas un manque de l'application**, et ce n'est pas nous qui le disons : c'est ce que répond son interface de publication.", [
        "That is why the Mac listing has **one box fewer**: Apple's server returns eight attributes for the Mac and nine for iPhone and iPad. The Larger Text box does not exist there. **This is not a shortcoming of the app**, and we are not the ones saying so: it is what its publishing interface returns.",
        "Por eso la ficha de Mac tiene **una casilla menos**: el servidor de Apple devuelve ocho atributos para Mac y nueve para iPhone y iPad. La casilla de Texto más grande no existe allí. **No es una carencia de la aplicación**, y no somos nosotros quienes lo decimos: es lo que responde su interfaz de publicación.",
        "Deshalb hat die Mac-Seite **ein Feld weniger**: Apples Server liefert acht Attribute für den Mac und neun für iPhone und iPad. Das Feld „Größerer Text“ gibt es dort nicht. **Das ist kein Mangel der App**, und nicht wir sagen das: Es ist die Antwort ihrer Veröffentlichungsschnittstelle.",
        "לכן בדף של Mac יש **תיבה אחת פחות**: השרת של Apple מחזיר שמונה מאפיינים ל־Mac ותשעה ל־iPhone ול־iPad. התיבה של טקסט גדול יותר לא קיימת שם. **זה לא חיסרון של האפליקציה**, ולא אנחנו אומרים את זה: זו התשובה של ממשק הפרסום עצמו.",
        "そのため、Mac版のページには**項目が1つ少なく**なっています。Appleのサーバーは、Mac向けに8つ、iPhoneとiPad向けに9つの属性を返します。Macには「さらに大きな文字」の項目がありません。**アプリに欠けているわけではありません**。そう言っているのは私たちではなく、公開用インターフェイスそのものの回答です。",
        "因此，Mac 版页面**少一项**：Apple 的服务器为 Mac 返回八个属性，为 iPhone 和 iPad 返回九个。那里根本没有“更大字体”这一项。**这不是应用的缺失**，也不是我们这么说：这是其发布接口给出的答复。",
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
    ("Ce n'est pas une imposition de théologie moderne sur le texte ancien.", [
        "It is not an imposition of modern theology on the ancient text.",
        "No es una imposición de teología moderna sobre el texto antiguo.",
        "Sie zwingt dem alten Text keine moderne Theologie auf.",
        "אין זו כפייה של תאולוגיה מודרנית על הטקסט העתיק.",
        "古代の本文に現代の神学を押しつけるものではない。",
        "它不是把现代神学强加于古代文本。",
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
    ("Ce que l'application et le site tiennent, ce qui est en cours, et les deux écarts mesurés — avec leurs chiffres.", [
        "What the app and the site deliver, what is in progress, and the two measured gaps — with their figures.",
        "Lo que la aplicación y el sitio cumplen, lo que está en curso y las dos carencias medidas — con sus cifras.",
        "Was App und Website einhalten, was in Arbeit ist, und die zwei gemessenen Lücken — mit ihren Zahlen.",
        "מה שהאפליקציה והאתר עומדים בו, מה שנמצא בעבודה, ושני הפערים שנמדדו — עם המספרים שלהם.",
        "アプリとサイトが満たしていること、対応中のこと、そして測定した2つの不足——その数値とともに。",
        "应用和网站已经做到的、正在进行的，以及测得的两处差距——附上数据。",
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
    ("Ce que le site et l'app collectent, et ce qu'ils ne collectent pas. Aucun traceur sur le site ; sur l'app, le strict nécessaire à la synchronisation.", [
        "What the site and the app collect, and what they do not. No trackers on the site; in the app, the bare minimum needed for sync.",
        "Lo que el sitio y la aplicación recopilan, y lo que no. Ningún rastreador en el sitio; en la aplicación, lo estrictamente necesario para la sincronización.",
        "Was Website und App erheben und was nicht. Keine Tracker auf der Website; in der App nur das für die Synchronisierung unbedingt Nötige.",
        "מה האתר והאפליקציה אוספים, ומה הם אינם אוספים. אין מעקב באתר; באפליקציה — רק ההכרחי לסנכרון.",
        "サイトとアプリが収集するもの、収集しないもの。サイトにトラッカーはなく、アプリでは同期に必要な最小限だけです。",
        "网站和应用收集什么，不收集什么。网站没有任何追踪器；应用只收集同步所必需的数据。",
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
    ("Ce qui est synchronisé", [
        "What is synced",
        "Lo que se sincroniza",
        "Was synchronisiert wird",
        "מה מסונכרן",
        "同期されるもの",
        "同步的内容",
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
    ("Cette traduction est donnée pour vous aider à lire. Seule la version française fait foi.", [
        "This translation is provided to help you read. Only the French version is legally binding.",
        "Esta traducción se ofrece para ayudarle a leer. Solo la versión francesa tiene validez jurídica.",
        "Diese Übersetzung soll Ihnen das Lesen erleichtern. Maßgeblich ist allein die französische Fassung.",
        "תרגום זה ניתן כדי לסייע בקריאה. רק הנוסח הצרפתי מחייב.",
        "この翻訳は読解の助けとして提供しています。正本はフランス語版のみです。",
        "本译文仅供阅读参考，一切以法文版本为准。",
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
    ("Dans le corpus", [
        "In the corpus",
        "En el corpus",
        "Im Korpus",
        "בקורפוס",
        "コーパスの中で",
        "在语料中",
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
    // app
    ("Entrées de lexique", [
        "Lexicon entries",
        "Entradas del léxico",
        "Lexikoneinträge",
        "ערכי מילון",
        "辞典の項目",
        "词典条目",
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
    // site
    ("Fournis tels quels", [
        "Provided as is",
        "Se ofrecen tal cual",
        "Bereitgestellt wie besehen",
        "מסופקים כמות שהם",
        "現状のまま提供",
        "按现状提供",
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
    ("L'ONT est une restitution de ce que le texte hébreu disait à ses lecteurs originaux — en rendant visible pour le lecteur français ce qui était invisible parce qu'implicite.", [
        "The ONT is a restoration of what the Hebrew text said to its original readers — making visible, for the reader of French, what was invisible because it was implicit.",
        "La ONT es una restitución de lo que el texto hebreo decía a sus lectores originales — haciendo visible, para el lector en francés, lo que era invisible por ser implícito.",
        "Die ONT ist eine Wiederherstellung dessen, was der hebräische Text seinen ursprünglichen Lesern sagte — sie macht für den, der auf Französisch liest, sichtbar, was unsichtbar war, weil es mitgemeint war.",
        "ONT הוא שחזור של מה שהטקסט העברי אמר לקוראיו הראשונים — והוא מגלה לקורא בצרפתית את מה שהיה סמוי משום שהיה משתמע.",
        "ONTは、ヘブライ語の本文が最初の読者に語っていたことの復元である。暗黙のうちにあったために見えなかったものを、フランス語の読者に見えるようにする。",
        "ONT是对希伯来文本向其最初读者所言之内容的复原——让隐含而不可见的，向法语读者显明。",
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
    ("L'intraduisible", [
        "The untranslatable",
        "El intraducible",
        "Das Unübersetzbare",
        "הבלתי־מתורגם",
        "翻訳不能語",
        "不可译词",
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
    // site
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
    // site
    ("Le mécanisme existe et il est **obligatoire** : une animation doit déclarer si elle s'efface quand le système demande moins de mouvement, sinon le code ne compile pas. Une règle qu'il faut se rappeler à chaque appel n'est pas une règle, c'est un pari répété.", [
        "The mechanism exists and it is **mandatory**: an animation must declare whether it turns off when the system asks for less motion, or the code does not compile. A rule you have to remember at every call is not a rule, it is a repeated bet.",
        "El mecanismo existe y es **obligatorio**: una animación debe declarar si se desactiva cuando el sistema pide menos movimiento; si no, el código no compila. Una regla que hay que recordar en cada llamada no es una regla, es una apuesta repetida.",
        "Der Mechanismus existiert und ist **verpflichtend**: Eine Animation muss angeben, ob sie ausgeblendet wird, wenn das System weniger Bewegung verlangt, sonst kompiliert der Code nicht. Eine Regel, an die man bei jedem Aufruf denken muss, ist keine Regel, sondern eine wiederholte Wette.",
        "המנגנון קיים והוא **חובה**: כל אנימציה חייבת להצהיר אם היא מתבטלת כשהמערכת מבקשת פחות תנועה, אחרת הקוד לא עובר הידור. כלל שצריך לזכור בכל קריאה אינו כלל, אלא הימור חוזר.",
        "仕組みはすでにあり、**必須**です。各アニメーションは、システムが動きを減らすよう求めたときに消えるかどうかを宣言しなければならず、宣言がなければコードはコンパイルされません。呼び出すたびに思い出す必要がある規則は、規則ではなく、繰り返される賭けです。",
        "这一机制已经存在，而且是**强制的**：每个动画都必须声明，当系统要求减少动态效果时它是否消失，否则代码无法编译。每次调用都得记着的规则不是规则，而是一次次重复的赌博。",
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
    ("Le propos, l'auteur, et ce que l'ONT n'est pas", [
        "The purpose, the author, and what the ONT is not",
        "El propósito, el autor, y lo que la ONT no es",
        "Das Anliegen, der Autor, und was die ONT nicht ist",
        "המטרה, המחבר, ומה ONT איננו",
        "趣旨、著者、そしてONTではないもの",
        "宗旨、作者，以及ONT不是什么",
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
    ("Les caractères employés — EB Garamond, Jost, Literata, Spectral, Source Serif, Newsreader, et pour l'hébreu Ezra SIL, Cardo, Frank Ruhl Libre, David Libre, Libertinus Serif, Bellefair, Noto Sans Hebrew, Arimo, Alef — sont diffusés sous [SIL Open Font License](https://openfontlicense.org). Leur texte de licence accompagne les fichiers, comme cette licence l'exige.", [
        "The typefaces used — EB Garamond, Jost, Literata, Spectral, Source Serif, Newsreader, and for Hebrew Ezra SIL, Cardo, Frank Ruhl Libre, David Libre, Libertinus Serif, Bellefair, Noto Sans Hebrew, Arimo, Alef — are distributed under the [SIL Open Font License](https://openfontlicense.org). Their license text accompanies the files, as that license requires.",
        "Los tipos de letra utilizados — EB Garamond, Jost, Literata, Spectral, Source Serif, Newsreader, y para el hebreo Ezra SIL, Cardo, Frank Ruhl Libre, David Libre, Libertinus Serif, Bellefair, Noto Sans Hebrew, Arimo, Alef — se distribuyen bajo la [SIL Open Font License](https://openfontlicense.org). El texto de su licencia acompaña a los archivos, como exige esa licencia.",
        "Die verwendeten Schriften — EB Garamond, Jost, Literata, Spectral, Source Serif, Newsreader und für das Hebräische Ezra SIL, Cardo, Frank Ruhl Libre, David Libre, Libertinus Serif, Bellefair, Noto Sans Hebrew, Arimo, Alef — stehen unter der [SIL Open Font License](https://openfontlicense.org). Ihr Lizenztext liegt den Dateien bei, wie es diese Lizenz verlangt.",
        "הגופנים שבשימוש — EB Garamond, Jost, Literata, Spectral, Source Serif, Newsreader, ולעברית Ezra SIL, Cardo, Frank Ruhl Libre, David Libre, Libertinus Serif, Bellefair, Noto Sans Hebrew, Arimo, Alef — מופצים תחת [SIL Open Font License](https://openfontlicense.org). נוסח הרישיון שלהם מצורף לקבצים, כפי שהרישיון דורש.",
        "使用している書体（EB Garamond、Jost、Literata、Spectral、Source Serif、Newsreader、ヘブライ語用のEzra SIL、Cardo、Frank Ruhl Libre、David Libre、Libertinus Serif、Bellefair、Noto Sans Hebrew、Arimo、Alef）は、[SIL Open Font License](https://openfontlicense.org)のもとで配布されています。このライセンスの定めに従い、ライセンス文をフォントファイルに添付しています。",
        "所用字体——EB Garamond、Jost、Literata、Spectral、Source Serif、Newsreader，以及希伯来文字体 Ezra SIL、Cardo、Frank Ruhl Libre、David Libre、Libertinus Serif、Bellefair、Noto Sans Hebrew、Arimo、Alef——均依 [SIL Open Font License](https://openfontlicense.org) 发布。按该许可证的要求，许可证文本随字体文件一同提供。",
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
    ("Les deux écarts du site, et leurs chiffres", [
        "The site's two gaps, and their figures",
        "Las dos carencias del sitio y sus cifras",
        "Die zwei Lücken der Website und ihre Zahlen",
        "שני הפערים של האתר, והמספרים שלהם",
        "サイトの2つの不足と、その数値",
        "本站的两处差距及其数据",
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
    ("Les intraduisibles et les noms propres hébreux de La Bible ONT — les mots laissés debout, et pourquoi.", [
        "The untranslatables and Hebrew proper names of ONT Bible — the words left standing, and why.",
        "Los intraducibles y los nombres propios hebreos de La Biblia ONT — las palabras dejadas en pie, y por qué.",
        "Das Unübersetzbare und die hebräischen Eigennamen der ONT-Bibel — die stehen gelassenen Wörter, und warum.",
        "הבלתי־מתורגמים והשמות הפרטיים העבריים של התנ״ך ONT — המילים שהושארו עומדות, ולמה.",
        "ONT聖書の翻訳不能語とヘブライ語の固有名詞——訳さずに残した語と、その理由。",
        "ONT圣经中的不可译词与希伯来专有名词——原样保留的词语，以及缘由。",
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
    ("Livres rédigés", [
        "Books written",
        "Libros redactados",
        "Verfasste Bücher",
        "ספרים שנכתבו",
        "書き上げた書",
        "已撰写的书卷",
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
    ("Mais le voile posé sur le verset lui-même reste une teinte seule : cinq surlignages dans un même chapitre ne se séparent pas encore à la lecture. La catégorie n'est donc pas déclarée.", [
        "But the tint laid over the verse itself is still color alone: five highlights in the same chapter cannot yet be told apart while reading. So the category is not declared.",
        "Pero el velo sobre el propio versículo sigue siendo solo un tono: cinco resaltados en un mismo capítulo todavía no se distinguen al leer. Por eso la categoría no está declarada.",
        "Doch der Schleier über dem Vers selbst bleibt reiner Farbton: Fünf Markierungen im selben Kapitel lassen sich beim Lesen noch nicht unterscheiden. Die Kategorie ist daher nicht deklariert.",
        "אבל הגוון שמונח על הפסוק עצמו הוא עדיין צבע בלבד: חמש הדגשות באותו פרק עוד לא נבדלות זו מזו בזמן הקריאה. לכן הקטגוריה לא מוצהרת.",
        "ただし、聖句そのものに重ねる色は、まだ色だけです。同じ章にある5つのハイライトは、読んでいるときにまだ見分けられません。そのため、このカテゴリは申告していません。",
        "但覆盖在语料本身上的底色仍然只有颜色：同一章里的五处高亮，阅读时还分辨不出来。因此该类别没有申报。",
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
    ("Personnes", [
        "People",
        "Personas",
        "Personen",
        "אנשים",
        "人物",
        "人物",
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
    ("Quand l'app rencontre une panne, elle envoie un rapport technique à Sentry, dont les serveurs sont en Allemagne. Ce rapport contient la pile d'appels, le modèle d'appareil et la version du système. Il ne contient ni le texte que vous lisiez, ni vos notes.", [
        "When the app hits a failure, it sends a technical report to Sentry, whose servers are in Germany. This report contains the call stack, the device model and the system version. It contains neither the text you were reading nor your notes.",
        "Cuando la aplicación sufre un fallo, envía un informe técnico a Sentry, cuyos servidores están en Alemania. Este informe contiene la pila de llamadas, el modelo de dispositivo y la versión del sistema. No contiene ni el texto que usted leía ni sus notas.",
        "Wenn die App auf einen Fehler stößt, sendet sie einen technischen Bericht an Sentry, dessen Server in Deutschland stehen. Dieser Bericht enthält den Aufrufstapel, das Gerätemodell und die Systemversion. Er enthält weder den Text, den Sie gerade lasen, noch Ihre Notizen.",
        "כשהאפליקציה נתקלת בתקלה, היא שולחת דוח טכני ל־Sentry, ששרתיה נמצאים בגרמניה. הדוח כולל את מחסנית הקריאות, דגם המכשיר וגרסת המערכת. הוא אינו כולל את הטקסט שקראתם, ולא את ההערות שלכם.",
        "アプリで不具合が起きると、技術的なレポートがSentryに送られます。Sentryのサーバーはドイツにあります。レポートに含まれるのは、コールスタック、端末のモデル、OSのバージョンです。読んでいた本文やメモは含まれません。",
        "应用出现故障时，会向 Sentry 发送一份技术报告，其服务器位于德国。报告包含调用栈、设备型号和系统版本，不包含您当时阅读的文本，也不包含您的笔记。",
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
    ("Sur parchemin, l'or des titres de section donne 3,12:1. C'est sous AA, et il porte du texte courant : ce n'est pas une dette d'ornement.", [
        "On parchment, the gold of the section titles gives 3.12:1. That is below AA, and it carries running text: this is not an ornamental debt.",
        "Sobre pergamino, el oro de los títulos de sección da 3,12:1. Está por debajo de AA, y lleva texto corriente: no es una deuda de ornamento.",
        "Auf Pergament ergibt das Gold der Abschnittstitel 3,12:1. Das liegt unter AA, und es trägt Fließtext: Das ist keine dekorative Schuld.",
        "על ערכת הקלף, הזהב של כותרות הסעיפים נותן 3.12:1. זה מתחת ל־AA, והוא נושא טקסט רגיל: זה לא חוב של קישוט.",
        "羊皮紙のスキンでは、セクション見出しの金色が3.12:1です。AAを下回り、しかも通常のテキストに使われています。装飾の負債ではありません。",
        "在羊皮纸外观上，章节标题的金色只有 3.12:1。这低于 AA，而且它承载的是正文文字：这不是装饰上的欠账。",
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
    ("Trois versions réelles ont été mises sous l'œil de l'auteur — 3,11, puis 4,50 qui passe AA, puis 6,40 qui tient le plancher, à teinte et saturation constantes. **Il a gardé la première**, en demandant qu'elle soit notée. C'est son œil qui tranche, puisque c'est lui qui lit.", [
        "Three real versions were put before the author's eyes — 3.11, then 4.50 which passes AA, then 6.40 which meets the floor, at constant hue and saturation. **He kept the first**, and asked that it be noted. His eye decides, since he is the one who reads.",
        "Se pusieron ante los ojos del autor tres versiones reales — 3,11, luego 4,50 que pasa AA, luego 6,40 que cumple el umbral, con tono y saturación constantes. **Se quedó con la primera**, y pidió que se dejara constancia. Es su ojo el que decide, puesto que es él quien lee.",
        "Drei echte Versionen wurden dem Autor vorgelegt — 3,11, dann 4,50, das AA besteht, dann 6,40, das die Untergrenze hält, bei gleichem Farbton und gleicher Sättigung. **Er hat die erste behalten** und darum gebeten, dass dies vermerkt wird. Sein Auge entscheidet, denn er ist es, der liest.",
        "שלוש גרסאות אמיתיות הוצגו לעיני המחבר — 3.11, אחר כך 4.50 שעוברת AA, ואחר כך 6.40 שעומדת ברף, בגוון וברוויה קבועים. **הוא בחר בראשונה**, וביקש שזה יירשם. העין שלו מכריעה, כי הוא זה שקורא.",
        "色相と彩度を変えずに作った実際の3つの版を、作者に見てもらいました。3.11、AAを満たす4.50、下限を満たす6.40です。**作者は最初の版を選び**、そのことを記録するよう求めました。読むのは作者なので、判断するのは作者の目です。",
        "我们把三个真实版本摆到作者眼前——3.11，然后是通过 AA 的 4.50，再是达到下限的 6.40，色相和饱和度保持不变。**他留下了第一个**，并要求把这一点记下来。由他的眼睛来定，因为读的人是他。",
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
    ("Un compte peut être fermé sans préavis en cas d'usage manifestement abusif — sollicitation automatisée du serveur, tentative d'atteinte au service.", [
        "An account can be closed without notice in case of manifestly abusive use — automated requests to the server, attempts to harm the service.",
        "Una cuenta puede cerrarse sin previo aviso en caso de uso manifiestamente abusivo — solicitudes automatizadas al servidor, intentos de atentar contra el servicio.",
        "Ein Konto kann ohne Vorankündigung geschlossen werden, wenn es offensichtlich missbräuchlich genutzt wird — automatisierte Anfragen an den Server, Versuche, den Dienst zu beeinträchtigen.",
        "חשבון עשוי להיסגר ללא הודעה מוקדמת במקרה של שימוש לרעה מובהק — פנייה אוטומטית לשרת, ניסיון לפגוע בשירות.",
        "明らかな不正利用（サーバーへの自動的なアクセス、サービスを妨害しようとする行為）があった場合、アカウントを予告なく閉鎖することがあります。",
        "如有明显滥用行为——自动化地频繁请求服务器、企图破坏服务——账户可能在不经通知的情况下被关闭。",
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
    ("Un énoncé permanent ne se publie pas « en attente » : il se contredirait lui-même.", [
        "A permanent statement is not published as “pending”: it would contradict itself.",
        "Un enunciado permanente no se publica «pendiente»: se contradiría a sí mismo.",
        "Eine bleibende Aussage wird nicht „vorläufig“ veröffentlicht: Sie würde sich selbst widersprechen.",
        "קביעה קבועה אינה מתפרסמת ״בהמתנה״: היא הייתה סותרת את עצמה.",
        "恒久の言明を「保留中」のまま公開することはありません。それ自体と矛盾してしまうからです。",
        "永久的陈述不会以“待定”状态发布：那样会自相矛盾。",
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
    ("Unités", [
        "Units",
        "Unidades",
        "Einheiten",
        "יחידות",
        "単位",
        "单元",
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
    ("VoiceOver", [
        "VoiceOver",
        "VoiceOver",
        "VoiceOver",
        "VoiceOver",
        "VoiceOver",
        "VoiceOver",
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
    ("aucun blanc pur : sur une dalle OLED, un texte blanc sur du noir déborde et les lettres se dédoublent", [
        "no pure white: on an OLED panel, white text on black bleeds and the letters double",
        "ningún blanco puro: en una pantalla OLED, un texto blanco sobre negro se desborda y las letras se desdoblan",
        "kein reines Weiß: Auf einem OLED-Display überstrahlt weißer Text auf Schwarz, und die Buchstaben verdoppeln sich",
        "אין לבן טהור: על מסך OLED, טקסט לבן על רקע שחור זולג והאותיות נראות כפולות",
        "純白は使いません：OLEDパネルでは、黒地の白い文字がにじみ、文字が二重に見えます",
        "不用纯白：在 OLED 屏幕上，黑底白字会溢出，字母会出现重影",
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
    ("le **corps à 21 px** et non 16, parce que la fonte a une chasse étroite et que du texte clair sur un fond sombre paraît plus petit qu'il ne l'est", [
        "**body text at 21 px** rather than 16, because the typeface is narrow and light text on a dark background looks smaller than it is",
        "el **cuerpo a 21 px** y no a 16, porque la tipografía es estrecha y un texto claro sobre fondo oscuro parece más pequeño de lo que es",
        "der **Fließtext in 21 px** statt 16, weil die Schrift schmal läuft und heller Text auf dunklem Grund kleiner wirkt, als er ist",
        "**גוף טקסט ב־21 px** ולא 16, כי לגופן יש רוחב צר, וטקסט בהיר על רקע כהה נראה קטן ממה שהוא באמת",
        "**本文は21 px**で、16ではありません。このフォントは字幅が狭く、暗い背景の明るい文字は実際より小さく見えるからです",
        "**正文 21 px**，而不是 16，因为这款字体字宽较窄，而深色背景上的浅色文字看起来比实际更小",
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
    ("or sombre sur le fond profond — **5,72:1**, niveau AA", [
        "dark gold on the deep background — **5.72:1**, level AA",
        "oro oscuro sobre el fondo profundo — **5,72:1**, nivel AA",
        "dunkles Gold auf dem tiefen Hintergrund — **5,72:1**, Stufe AA",
        "זהב כהה על הרקע העמוק — **5.72:1**, רמת AA",
        "濃い背景の上の暗い金色——**5.72:1**、AAレベル",
        "深色底上的暗金色——**5.72:1**，AA 级",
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
