## 3.6.67 — التحكم الكامل في الماتشات

أحمد شاف تبويب الماتشات وقال «محتاج أتحكم في المباريات دي». السبب: محرك الماتشات كان موجود من نقل Notchy (فريق ودوريات وجدول وتنبيه هدف)، بس صفحة التحكم في الإعدادات ما اتنقلتش، فمكنش فيه أي طريقة تغيّر الفريق أو الدوريات.

**في الإعدادات قسم جديد «الماتشات»:**
- تشغيل/إيقاف الماتشات خالص.
- فريقك بشعاره، وزر «غيّر الفريق» بيفتح بحث: اكتب اسم الفريق (عربي أو إنجليزي، الأهلي والزمالك وباقي أندية مصر موجودة) واختار من النتائج، والجزيرة بتتحدث على طول.
- الدوريات اللي تتابعها، اختار اللي يعجبك من 13: الدوري المصري، الإسباني، دوري أبطال أوروبا، الإنجليزي، الإيطالي، الألماني، الفرنسي، السعودي، دوري أبطال أفريقيا، الدوري الأوروبي، البرتغالي، كأس أمم أفريقيا، كأس العالم.
- تنبيه الأهداف (شريط الهدف) وتنبيه قبل المباراة (قبل ماتش فريقك بربع ساعة)، كل واحد لوحده.

**في تبويب الماتشات نفسه:** فلاتر فوق الماتش الكبير: **الكل** (ماتشات اليوم واللي جاي)، **فريقي** (ماتشاته الجاية وآخر نتائجه)، **مباشر** (اللي شغال دلوقتي في دورياتك)، **النتائج** (اللي خلص النهاردة وآخر نتائج فريقك)، وزر **الجدول** زي ما هو. اليوم والمواعيد بقوا بالعربي (اليوم/غداً/أمس) وبتوقيتك.

**بصراحة:** البيانات من ESPN والدوري المصري من 365Scores، مصادر مجانية مش مضمونة: ممكن تتأخر دقايق أو تقف فترة، وكأس أمم أفريقيا وكأس العالم مفيهمش ماتشات دلوقتي فهيبقوا فاضيين لحد بطولاتهم. التنبيهات بتشتغل والبرنامج مفتوح بس. محتاج تجربته على جهازك: غيّر الفريق من الإعدادات (جرّب الأهلي)، فعّل الدوري المصري، وجرّب الفلاتر الأربعة والجدول.

### English
3.6.67 gives full control over Matches. The engine came over in the Notchy port (team, leagues, standings, goal banner) but its Settings page was dropped, so there was no way to change the team or the leagues. Settings now has a Matches section: on/off, your team with its crest and a search box (Arabic or English; Egyptian clubs included) that updates the island live, 13 leagues to follow (Egyptian, La Liga, Champions League, Premier League, Serie A, Bundesliga, Ligue 1, Saudi, CAF Champions, Europa League, Primeira Liga, Africa Cup, World Cup), and separate goal-alert and kickoff-reminder toggles. The Matches tab gains filter chips — All, My team (coming matches and latest results), Live, Results — beside the standings button, with Arabic day labels (اليوم/غداً/أمس) in your time zone. Honestly: data comes from ESPN and, for Egypt, 365Scores — free feeds that can lag or stop; the Africa Cup and World Cup have no matches right now; alerts only work while the app is running. It needs your device test: change the team in Settings (try Al Ahly), enable the Egyptian league, and try the four filters and the standings.

---

## 3.6.66 — حذف تبويب «أدوات» وترتيب التبويبات حسب الأهمية

أحمد طلب حذف تبويب «أدوات» خالص، فاتشال بالكامل: التبويب ولوحاته واختصار Ctrl+Alt+T واختياره من الإعدادات. كتم المايك Ctrl+Alt+K لسه شغال زي ما هو في تبويب الصوت، وصوت كل برنامج وتبديل السماعة والمايك مكانهم، وإصلاح الكتابة في الخانات (بحث التطبيقات، إضافة محطة، الملاحظات) زي ما هو.

التبويبات الباقية اترتبت حسب الأهمية: الوسائط، راديو، الصلاة، التطبيقات، الصوت، برو، المؤقت، النظام، ملاحظات، الحافظة، الماتشات، التنبيهات. واختيارات إظهار التبويبات في الإعدادات اترتبت بنفس الترتيب.

**بصراحة:** محتاج تجربته على جهازك: افتح الجزيرة وشوف ترتيب التبويبات، واتأكد إن مفيش «أدوات»، وإن الصوت وبعده برو، وجرّب كتم المايك Ctrl+Alt+K والكتابة في بحث التطبيقات.

### English
3.6.66 removes the Tools tab entirely at Ahmed's request: the tab, its panels, the Ctrl+Alt+T hotkey and its Settings switch are gone. Mic mute (Ctrl+Alt+K), per-app sound and speaker/mic switching stay in the Sound tab, and the text-input keyboard fix stays for apps search, add-station and notes. Remaining tabs are ordered by importance: Media, Radio, Prayer, Apps, Sound, Pro, Timer, System, Notes, Clipboard, Matches, Alerts; Settings tab switches follow the same order.

---

## 3.6.65 — الكتابة في خانات الجزيرة اشتغلت

أحمد جرّب «تصحيح اللغة» وقال «مش راضي يكتب حاجة». السبب: الجزيرة نافذة مش بتتنشّط (NOACTIVATE)، وويندوز كان بيرفض يدّيها الكيبورد بالطريقة العادية، فكل حرف كان بيروح للبرنامج اللي وراها، والجزيرة كانت بتلغي وضع الكتابة بعد أجزاء من الثانية.

دلوقتي: دوس على أي خانة كتابة (تصحيح اللغة، النصوص الجاهزة، الزكاة، تنبيه السعر، الفواتير، العادات، رقم الشحنة، الآلة الحاسبة، بحث التطبيقات، إضافة محطة، الملاحظات) والكيبورد يبقى بتاع الجزيرة بجد: عربي وإنجليزي، مسح وحذف وأسهم وHome/End، ولصق Ctrl+V ونسخ وقص وتحديد الكل Ctrl+A/C/X. المؤشر باين وبيومض، والجزيرة ما تقفلش وانت بتكتب. Esc يطلع من الكتابة، وEnter يدوس الزرار المنوّر.

**بصراحة:** محتاج تجربته على جهازك: اكتب hgsghl في «تصحيح اللغة» ودوس «صحّح وانسخ» المفروض يطلع «السلام»، وجرّب عربي في النصوص الجاهزة ولصق Ctrl+V.

### English
3.6.65 fixes typing into every island text input. The island is a NOACTIVATE layered window and Windows refused it the keyboard, so keystrokes went to the app behind it and typing mode cancelled itself within a fraction of a second. Now pressing any input (layout fixer, snippets, zakat, price alert, bills, habits, shipment, calculator, apps search, add-station, notes) really takes the keyboard: Arabic and English, Backspace/Delete/arrows/Home/End, Ctrl+V paste, Ctrl+A/C/X, a blinking caret, and the island stays open while typing.

---

## 3.6.64 — كل المميزات مرة واحدة: تبويب «أدوات» جديد

تبويب جديد في الجزيرة اسمه **«أدوات»**، فيه خمسة أقسام، وكل حاجة شغالة فعلاً:

**ديني:** تنبيه سورة الكهف يوم الجمعة ٩ صباحاً (وزر يفتحها)؛ مسبحة بعدّاد وهدف وأذكار — وCtrl+Alt+T يعدّ من الكيبورد من أي مكان؛ إمساكية رمضان بعدّاد الإفطار والسحور من مواقيت الصلاة؛ تذكير بصيام الاثنين والخميس والأيام البيض الليلة اللي قبلها ٨ مساءً؛ حاسبة زكاة (فلوس/دهب/فضة، النصاب ٢٫٥٪)؛ اتجاه القبلة بالدرجات مع بوصلة من موقعك.

**صوت وشاشة:** صوت لكل برنامج وتبديل السماعة والمايك وكتم المايك (Ctrl+Alt+K) — دول كانوا موجودين في تبويب «الصوت» ودلوقتي ليهم أبواب من «أدوات» كمان؛ مؤقت نوم يوقف الراديو أو الأغنية؛ منع الجهاز من السكون لمدة تختارها؛ وضع العرض Presentation يخفي تنبيهات الجزيرة وانت بتشارك الشاشة.

**أدوات سريعة:** آلة حاسبة ومحوّل وحدات (طول/وزن/حرارة/مساحة بالفدان… اكتب `5 km to mi`)؛ أسعار الدولار واليورو والريال وجرام الدهب ٢١ مع تنبيه لما الدولار يوصل سعر تختاره؛ مسطرة على الشاشة وقطّارة ألوان تنسخ كود اللون؛ لوحة إيموجي ورموز بالدوسة تتنسخ؛ تصحيح النص المكتوب باللغة الغلط (hgsghl ← السلام والعكس)؛ نصوص جاهزة تتلصق بدوسة؛ إنهاء برنامج معلّق من الجزيرة (بتأكيد).

**ملفات:** رف ملفات — اسحب ملفات على الجزيرة وهي على تبويب الأدوات أو اختارها، وبعدين ضغط ZIP وفك ضغط؛ تحويل وتصغير الصور (PNG/JPG)؛ دمج ملفات PDF من الرف؛ تنبيه لما الهارد يقرب يمتلئ وتنضيف الملفات المؤقتة بحجمها قبل التنضيف.

**حياة يومية:** تنبيه مواعيد الفواتير والأقساط كل شهر؛ عدّاد تنازلي للمناسبات والامتحانات (في تبويب المؤقت، وله باب من هنا)؛ متابعة العادات بسلسلة الأيام؛ تتبع شحنة برقمها (يفتح صفحة الشركة: DHL/Aramex/FedEx)؛ تنبيه مطر أو حر شديد من طقس مدينتك.

ملاحظات صريحة: أسعار العملات والدهب من مصادر مجانية على النت (open.er-api وgold-api) — لو المصدر وقع هتظهر رسالة بكده ومش هنخترع سعر. تتبع الشحنة بيفتح صفحة الشركة برقمك، مفيش حالة مباشرة جوه الجزيرة. المسطرة بالسنتيمتر تقريبية على حسب شاشتك.

### English
3.6.64 adds a native **Tools** tab with everything at once: Friday Al-Kahf reminder; tasbih counter (Ctrl+Alt+T from anywhere); Ramadan imsakiya with iftar/suhoor countdown; Mon/Thu + white-days fasting reminders; zakat calculator; qibla degrees with compass. Per-app sound, speaker/mic switching and mic-mute hotkey (already in the Sound tab, now also reachable from Tools); sleep timer that stops radio/media; keep-awake; presentation mode hiding island alerts. Calculator + unit converter; USD/EUR/SAR/gold prices with a price alert (free sources, failures reported honestly); screen ruler + colour picker copying hex; emoji panel; EN↔AR layout text fixer; snippets; end a hung app with confirm. File shelf (drag onto the Tools tab) with ZIP/unzip, image convert/resize, PDF merge, disk-space alert + temp cleanup. Bill/installment reminders, countdown events, habit streaks, shipment tracking (opens the carrier page), rain/heat alerts.

## 3.6.63 — نسخة مستقرة / stable

**تصليح سريع للثيمات الفاتحة.** صور 3.6.62 بيّنت إن الثيمات الفاتحة (ماتشا، جرافيت، نودي) لوحاتها طلعت غامقة والنص الغامق تاه فيها: لون خلفية الثيم الفاتح نفسه كان بيتلخبط مع لون النص الخافت وبيتقلب. دلوقتي ألوان الثيم ولوحاته بتترسم زي ما هي بالظبط، والثيمات الفاتحة فاتحة ومقروءة، ولاعب كريستيانو وميسي واقف فوق اللوحة باين مش مدفون تحتها. باقي تنسيق 3.6.62 زي ما هو: كل عنصر على لوحة بلون ثيمه، وثيمات البرو متحركة بحركة هادية.

**بصراحة:** محتاج تجربته على جهازك: ثيم فاتح (ماتشا) في الصلاة والراديو، وCR7 في الراديو، وكريستيانو وميسي واقفين باينين، وثيم «أحمد» فوق نافذة بيضا.

---

## 3.6.63 — stable

**A quick fix for the light themes.** The 3.6.62 pictures showed the light themes (matcha, graphite, nody) with dark panels and their dark words lost in them: a light theme's own background colour was being mistaken for dim text and flipped. Now the theme's colours and its panels draw exactly as they are, the light themes are light and readable, and the Cristiano/Messi player stands over the panel visible, not buried under it. The rest of 3.6.62 stands: every element on a panel in its theme's colours, and the PRO themes moving gently.

**Honestly:** it needs your device: a light theme (matcha) on Prayer and Radio, CR7 on Radio, Cristiano and Messi standing visible, and «أحمد» over a white window.

---

## 3.6.62 — نسخة مستقرة / stable

**ألوان كل ثيم بقت متناسقة، والعناصر باينة.** زي ما قلت: بعض الودجات والعناصر في الجزيرة وهي مفتوحة ما كانتش باينة بسبب الخلفية، خصوصاً فوق صورة CR7. السبب إن العناصر كانت مرسومة مباشرة فوق الخلفية بحشوات بيضا شفافة 10% ونصوص خافتة. دلوقتي كل ثيم له لوحة ألوان متناسقة مشتقة منه نفسه: المحتوى واقف على لوحات وبطاقات بلون الثيم (أحمر غامق لـ CR7، أخضر/أحمر/دهبي لكريستيانو، أزرق/عنابي/دهبي لميسي، فاتح للثيمات الفاتحة، زجاجي لثيم «أحمد»)، وشريط التبويبات له سطحه المقروء، والنصوص والأيقونات والأزرار والشرائط والمفضلة وصفوف الصلاة والتطبيقات وبرو ونافذة المحطات كلها بألوان مضمونة التباين فوق لوحتها — متأكد منها برقم تباين لكل ثيم. الصورة والزجاج لسه باينين حوالين اللوحات ومن خلال شفافيتها، بس مفيش عنصر تايه فوق الخلفية.

**ثيمات البرو بقت متحركة.** سألت ليه ثيمات البرو مش متحركة: لأن الحركة في الجزيرة كانت مربوطة بثيمات التأثيرات الجاهزة بس، وثيمات البرو جاية بملف ألوان وصورة من غير تأثير، وحركتها كانت في بطاقة المعاينة بس. دلوقتي كريستيانو وميسي (وCR7 وأي ثيم مستورده بصورة) عندهم حركة هادية بألوانهم: لمعة ضوئية بطيئة، وغبار دهبي بيطلع، واللاعب بيتنفس وبيتحرك سنة زي بطاقة المعاينة. الحركة شغالة والجزيرة مفتوحة بس وبتقف وهي مقفولة، وخفيفة على الجهاز. وكريستيانو وميسي اتنسقوا: اللاعب واقف جنب المحتوى من غير ما يزاحم صورة المحطة والتبويبات، واللوحات بألوان النادي، والمعاينة شبه الجزيرة.

**بصراحة:** محتاج تجربته على جهازك: افتح الراديو بثيم CR7 وشوف كل عنصر باين، جرّب ثيم فاتح، وثيم «أحمد» فوق نافذة بيضا، وكريستيانو وميسي في الراديو والوسائط والصلاة وشوف الحركة هادية ومتناسقة ولا مزعجة.

---

## 3.6.62 — stable

**Every theme's colours are coordinated now, and the elements show.** As you said, some widgets and elements in the open island were not visible because of the background, especially over the CR7 photo. The cause: elements were drawn straight over the background with 10%-white fills and faint words. Now every theme has a coordinated palette derived from itself: content stands on panels and chips in the theme's own colours (deep red for CR7, green/red/gold for Cristiano, blaugrana/gold for Messi, pale for the light themes, glassy for «أحمد»), the tab bar has its own readable surface, and words, icons, buttons, sliders, favourites, prayer rows, apps, Pro and the stations window all use colours with guaranteed contrast against their panel — checked by a contrast number for every theme. The photo and glass still show around the panels and through their translucency, but no element is lost over the background.

**The PRO themes move now.** You asked why they were not animated: motion in the island was tied to the built-in effect themes only, and the PRO themes arrive as a colour sheet plus a picture with no effect, their animation living only on the preview card. Now Cristiano and Messi (and CR7, and any imported theme with a picture) have gentle motion in their own colours: a slow light sweep, gold dust drifting up, and the player breathing and bobbing a little as on the preview card. It runs only while the island is open, stops when it closes, and is light on the machine. Cristiano and Messi are coordinated too: the player stands beside the content without fighting the artwork tile and tabs, the panels wear the club colours, and the preview matches the island.

**Honestly:** it needs your device: open Radio in the CR7 theme and check every element shows, try a light theme, «أحمد» over a white window, and Cristiano/Messi on Radio, Media and Prayer, and say whether the motion is calm and coordinated or distracting.

---

## 3.6.61 — نسخة مستقرة / stable

**زجاج سائل شفاف بجد، وثيم جديد اسمه «أحمد».** التعديل اللي بعتّه اتركّب زي ما هو واتظبط على النسخة الحالية: التغبيش على اللي ورا الجزيرة نزل من 22 لـ 7 فاللي وراها بيبان أوضح بكتير، وانكسار الحواف (الخلفية بتتلوي عند الأطراف زي العدسة) بقى شغال في كل حالات الجزيرة مش الإشعارات بس، وصورة الخلفية بتتاخد بنص المقاس بدل التلت فأنضف. وطبقة اللون الخفيفة اللي بعتّها بقت ثيم جاهز في المعرض باسم **«أحمد»** زي ما طلبت — اختاره من الإعدادات › المظاهر وهيتطبق على طول، الكبسولة المقفولة والمفتوحة زجاج شفاف فوق اللي وراه.

**بصراحة:** التعديل بيأثر على كل الثيمات الزجاجية مش ثيم «أحمد» بس، فكلها بقت أوضح. والخلفية بتتحدّث كل 0.7 ثانية تقريباً، فالفيديو اللي ورا الجزيرة هيبان متأخر شوية — الزجاج اللحظي محتاج إعادة كتابة الرسم على كارت الشاشة ودي لسه جاية. وعلى خلفية بيضا الكلام ممكن يبقى أصعب، جرّب وقولي. محتاج تجربته على جهازك: اختار «أحمد» فوق نافذة بيضا وفوق فيديو أو خلفية ملونة، شوف القراءة وانكسار الحواف، وحسّ لو فيه بطء.

---

## 3.6.61 — stable

**Real clear liquid glass, and a new theme named «أحمد» (Ahmed).** The patch you sent is integrated as-is, adapted to the current version: the blur over what is behind the island drops from 22 to 7 so it shows through far clearer, the edge refraction (the backdrop bending at the rim like a lens) now works in every island state, not notifications only, and the backdrop picture is captured at half size instead of a third, so it is cleaner. The light tint sheet you sent is now a ready theme in the gallery named **«أحمد»**, as you asked — pick it in Settings › Appearances and it applies at once, closed capsule and open card as clear glass over whatever is behind.

**Honestly:** the change affects every glass theme, not only «أحمد», so they are all clearer now. The backdrop refreshes about every 0.7 seconds, so video behind the island will lag a little — truly live glass needs the drawing rewritten on the GPU, still to come. On a white backdrop the words may read harder; try it and tell me. It needs your device: pick «أحمد» over a white window and over video or a colourful wallpaper, check readability and the rim refraction, and feel for any lag.

---

## 3.6.60 — نسخة مستقرة / stable

**صور الثيمات اتظبطت على مقاس الجزيرة.** زي ما قلت: بعض الثيمات صورها ما كانتش بتظهر، واللي بتظهر ما كانتش مناسبة. السبب كان حاجتين: صورة كريستيانو كانت بتتقص من نصها وتتغطى بتدرج غامق تقيل، فالكبسولة المقفولة كانت شريحة غامقة مفيهاش حد، والمفتوحة باين منها التيشيرت بس. والثيمات المدفوعة اللي فيها صورة لاعب (كريستيانو وميسي) صورتها WebP، وويندوز ما بيفكش WebP إلا بحزمة اختيارية مش عند كل الناس، فالصورة ما كانتش بتظهر أصلاً. دلوقتي: الصورة الكاملة بتتظبط على وش صاحبها (الكبسولة المقفولة والمضغوطة والمفتوحة ومعاينة المعرض كلهم بيورّوك الشخص)، والتعتيم فوقها خف عشان الصورة تبان والنص يفضل مقروء، وصورة اللاعب الشفافة بتقف كاملة على جنب الجزيرة زي بطاقة المعاينة بالظبط، وفك WebP بقى جوه البرنامج نفسه مش محتاج حاجة من ويندوز. أي ثيم مستورده بصورة هيتظبط بنفس الطريقة.

**بصراحة:** الثيمات الجاهزة اللي فيها صورة هي CR7، والمدفوعة اللي فيها صورة لاعب هي كريستيانو وميسي؛ باقي الثيمات ألوان وتدرجات من غير صور، ودي زي ما هي كاملة. ومحتاج تجربته على جهازك: اختار CR7 وشوف الكبسولة المقفولة والمفتوحة، واختار كريستيانو وميسي من المدفوعة لو مفتوحين عندك، وقارنهم ببطاقة المعاينة في الإعدادات.

---

## 3.6.60 — stable

**Theme pictures are fitted to the island now.** As you said, some themes' images did not show and the ones that did were not suitable. Two causes: Cristiano's photo was centre-cropped and buried under a heavy dark gradient, so the closed capsule was a dark slice with nobody in it and the open card showed mostly shirt; and the paid player themes (Cristiano, Messi) carry WebP figures, which Windows only decodes with an optional codec pack, so the picture never appeared at all. Now a full photo is framed on its subject — closed capsule, compact, open card and the gallery preview all show the person — the veil over it is thinned so the picture shows while the words stay readable, a transparent player figure stands whole at the island's side exactly as its preview card places it, and WebP is decoded inside the app itself. An imported theme with a picture is fitted the same way.

**Honestly:** the built-in theme with a photo is CR7, and the paid ones with a player picture are Cristiano and Messi; the rest are colours and gradients with no picture, complete as they are. It needs your device: pick CR7 and look at the closed capsule and the open card, pick Cristiano and Messi from the paid set if they are unlocked for you, and compare with the preview cards in Settings.

---

## 3.6.58 — نسخة مستقرة / stable

**قائمة المحطات اللي كانت تحت المشغّل في تبويب الراديو اتشالت.** زي ما قلت: «ما أنا بدوس المحطات وبيجي كل حاجة» — نافذة «محطات راديو إسلامي» فيها كل المحطات بأقسامها، فتكرارها تحت المشغّل ملوش لازمة. مكانها دلوقتي **المفضلة**: محطاتك اللي علّمتها بالقلب بتظهر تحت المشغّل على طول، دوسة واحدة على أي واحدة تشغّلها وتحفظها، واللي شغالة باينة بموجة الصوت. لو مفضلتك أكتر من ست محطات، مرّر بالعجلة فوقها. ولو لسه معلّمتش أي محطة، المكان بيقولك تعمل إيه ودوسة عليه تفتح نافذة الإذاعات. بطاقة المشغّل زي ما هي: الصورة واسم المحطة والموجة وأزرار التشغيل والصوت و«مغلق» وزر «الإذاعات»، والألوان من الثيم فاتح أو غامق.

**السحب وشريط الصوت اتصلحوا.** دوس على الجزيرة من فوق خالص واسحب، هتتحرك معاك — وهي مفتوحة وهي مقفولة. وشريط صوت الراديو بقى مربوط بالكامل: دوس في أي حتة على الشريط يقفز لها، واسحب براحتك من أوله لآخره والصوت بيتبعك لحظة بلحظة والجزيرة ثابتة ما بتتحركش. سبب المشكلة إن حسابات الشريط كانت على مكان البطاقة الكلاسيكية وانت على شكل الشريط الجانبي، فالصوت كان بيقفز بين أماكن والضغطة بره الخط الرفيع كانت بتحرك الجزيرة. نفس الإصلاح اتعمل لشريط صوت النظام وصوت كل تطبيق والسطوع وشريط الأغنية.

**بصراحة لسه:** نوافذ الراديو والمهام المنفصلة بهويتها الغامقة، وتبويبات الرف والتنزيلات والبلوتوث والأخبار جاية. ومحتاج تجربته على جهازك: المفضلة تحت المشغّل ودوسة التشغيل، التمرير لو كتير، والمكان الفاضي لو مفيش مفضلة، والسحب من فوق خالص، وشريط الصوت من أوله لآخره على مهلك والجزيرة ثابتة.

---

## 3.6.58 — stable

**The station list under the player in the Radio tab is gone.** As you said, the «محطات راديو إسلامي» window already has every station in its sections, so repeating them under the player served nothing. In its place now stand **your favourites**: the stations you hearted, right under the player — one press plays and saves one, and the playing one shows its equalizer. With more than six favourites, scroll over the panel with the wheel. With none hearted yet, the panel says what to do and pressing it opens the stations window. The player card is unchanged: artwork, station name, waveform, transport, volume, «مغلق» and the «الإذاعات» tile, colours from your theme, light or dark.

**Dragging and the volume line are fixed.** Press the island at its very top and drag — it moves with you, open or closed. The radio volume line is fully bound now: press anywhere on it and it jumps there, drag freely end to end and the volume follows you moment by moment while the island stays put. The cause: the line's maths used the classic card's place while you were on the side-rail shape, so the value jumped between spots and a press off the thin track dragged the island. The same fix covers the system volume, per-app volume, brightness and the song bar.

**Honestly still:** the separate radio/tasks windows keep their dark identity, and the Shelf/Downloads/Bluetooth/News tabs are still to come. It needs your device: the favourites under the player and one-press play, scrolling when there are many, the empty panel when there are none, dragging from the very top, and the volume line slowly end to end with the island staying put.

---

## 3.6.57 — نسخة مستقرة / stable

**نافذة «محطات راديو إسلامي» بقت بالهيكل اللي بعتّه بالظبط.** دوس «الإذاعات» في تبويب الراديو تفتح النافذة جنب الكبسولة: فوق أيقونة الراديو والعنوان وزر المفضلة وزر إخفاء النافذة، وتحت تسعة أقسام بالترتيب: القرآن الكريم، أذكار الصباح والمساء، الأدعية والرقية الشرعية، الحديث النبوي، السيرة النبوية، قصص الأنبياء، الدروس والمواعظ، الخطب والمحاضرات، الفقه والفتاوى. الـ59 محطة كلهم اتوزعوا على الأقسام دي (إذاعات القرآن والقرّاء في القرآن الكريم، التفسير في الدروس والمواعظ)، وقسم «الخطب والمحاضرات» فاضي لسه لأنه مفيش محطة خطب جاهزة — بيظهر فاضي وتقدر تضيف فيه محطتك. دوس على قسم يفتح محطاته، وتقدر تفتح أكتر من قسم في نفس الوقت، وكل محطة صف: شعارها الدائري يمين، اسمها، «تعمل الآن» على اللي شغالة، وزر التشغيل شمال. دوسة على محطة تشغلها وتحفظها.

**المفضلة حقيقية.** القلب جنب كل محطة يعلّمها ويحفظها، وزر «المفضلة» فوق يعرض محطاتك المفضلة بس، وبتفضل بعد إعادة تشغيل البرنامج.

**«+ إضافة محطة» و«إدارة المحطات» شغالين بجد.** من تحت النافذة تقدر تضيف محطة جديدة: اسمها ورابط البث والقسم اللي تختاره (الرابط بيتلصق بـ Ctrl+V)، بتتفحص قبل الحفظ وبتظهر في قسمها وتشتغل وتتحفظ كمحطتك المختارة لو اخترتها. وفي «إدارة المحطات» محطاتك تتعدل وتتمسح، والمحطات الجاهزة تقدر تخفيها وترجع تظهرها. كل ده بيتحفظ ويفضل بعد إعادة التشغيل.

**بطاقة الراديو نفسها اتظبطت.** صورة مسجد بالليل مرسومة جوه البرنامج، اسم المحطة وقسمها وحالتها، موجة صوت بتتحرك وهي شغالة، أزرار المحطة اللي قبلها واللي بعدها جنب التشغيل، الصوت، وشريحة «مباشر» وهي شغالة. وزر «مغلق» بيخلي الكبسولة مفتوحة ما تقفلش لما تبعد الماوس — دوسه تاني يلغي. والألوان كلها من الثيم اللي مختاره، فاتح أو غامق.

**صور الثيمات بقت بتظهر.** ثيم CR7 صورته بقت بتترسم في الكبسولة وهي مقفولة وهي مفتوحة، تحت تدرّج الثيم نفسه عشان الكلام يفضل مقروء — وأي ثيم مستورد فيه صورة هيتعامل بنفس الطريقة.

**قسم «برو» جوه الكبسولة نفسها.** تبويب «برو» جديد جنب التطبيقات يعرض حالة حسابك الحقيقية: مسجل دخول بإيميلك ولا لأ، اشتراكك أو فترتك التجريبية شغالة ولا لأ، وميعاد انتهائها لو موجود — من نفس خدمة الحسابات اللي الإعدادات بتقرأ منها. ومنه تقدر تفتح قسم برو في الإعدادات على طول، أو موقع الحساب والاشتراك، أو تحدّث الحالة. وتقدر تخفي التبويب من الإعدادات › الجزيرة › التبويبات.

**بصراحة لسه:** نوافذ الراديو والمهام المنفصلة بهويتها الغامقة، وتبويبات الرف والتنزيلات والبلوتوث والأخبار جاية. والشكل الجديد محتاج تجربته على جهازك: النافذة جنب الكبسولة في الشكل اللي مختاره، فتح وقفل الأقسام، القلب والمفضلة، إضافة محطة وتشغيلها، إدارة المحطات، «مغلق»، صورة CR7، وتبويب برو بحسابك.

---

## 3.6.57 — stable

**The «محطات راديو إسلامي» window now has exactly the structure you sent.** Press «الإذاعات» in the Radio tab and the window opens beside the capsule: at the top the radio icon, the title, a favourites button and a hide-window button; below, nine sections in order — القرآن الكريم، أذكار الصباح والمساء، الأدعية والرقية الشرعية، الحديث النبوي، السيرة النبوية، قصص الأنبياء، الدروس والمواعظ، الخطب والمحاضرات، الفقه والفتاوى. All 59 stations are placed into them (the Qur'an radios and reciters under القرآن الكريم, tafsir under الدروس والمواعظ); «الخطب والمحاضرات» is still empty because no ready khutba station exists — it shows empty, ready for a station you add. Press a section to expand its stations; more than one can stand open; each station is a row with its round emblem at the right, its name, «تعمل الآن» on the playing one, and the play button at the left. Pressing a station plays and saves it.

**Favourites are real.** The heart beside each station marks and saves it; the «المفضلة» button at the top shows only your favourites; they survive a restart.

**«+ إضافة محطة» and «إدارة المحطات» really work.** From the window's footer you can add a station — its name, stream address and chosen section (paste the address with Ctrl+V); it is checked before saving, appears in its section, plays, and can be your saved station. In «إدارة المحطات» your own stations can be edited and removed, and built-in stations can be hidden and shown again. All of it is saved and survives a restart.

**The radio card itself is polished.** A mosque-at-night artwork tile drawn inside the app, the station's name with its section and state, a waveform that moves while it plays, previous/next station buttons beside play, the volume, and a «مباشر» (live) chip while it plays. The «مغلق» chip keeps the island open when the mouse moves away — press it again to release. Every colour comes from your chosen theme, light or dark.

**Theme photos show now.** The CR7 theme's picture is drawn in the capsule closed and open, under the theme's own gradient so the words stay readable — and any imported theme carrying a photo is treated the same way.

**A «برو» section inside the capsule itself.** A new Pro tab beside Apps shows your account's real state: signed in with your email or not, whether your plan or trial is live, and when it ends when it has an end — from the same accounts service Settings reads. From it you can open Settings' Pro section directly, the accounts and subscription site, or refresh the state. The tab can be hidden in Settings › Island › Tabs.

**Honestly still:** the separate radio/tasks windows keep their dark identity, and the Shelf/Downloads/Bluetooth/News tabs are still to come. The new shape needs your device: the window beside the capsule in your chosen shape, expanding and collapsing sections, hearts and favourites, adding a station and playing it, managing stations, «مغلق», the CR7 photo, and the Pro tab on your account.

---

## 3.6.56 — نسخة مستقرة / stable

**أسماء المحطات في لوحة «عرض الإذاعات» بقت كاملة.** في 3.6.55 الاسم كان بيترسم مقصوص من اليمين. اتصلح، وكل اللي في 3.6.55 زي ما هو: الثيمات كاملة والكبسولة بلون الثيم، قسم التطبيقات، وزر عرض الإذاعات.

---

## 3.6.56 — stable

**Station names in the «عرض الإذاعات» panel are whole now.** In 3.6.55 they were drawn clipped at the right edge. Fixed; everything else from 3.6.55 stands: complete themes with the capsule wearing the theme, the Apps section, and the show-stations button.

---

## 3.6.55 — نسخة مستقرة / stable

**الثيمات بقت بتتطبق كاملة، والكبسولة بلون الثيم.** قبل كده الكبسولة المقفولة كانت سودا دايماً مهما اخترت ثيم — كان فيه اختيار داخلي مخفي ومفيش له زرار في الإعدادات أصلاً. دلوقتي الكبسولة المقفولة والمضغوطة والتنبيهات بتلبس خلفية الثيم نفسه ونصه، والثيم بيطبق وانت واقف من غير إعادة تشغيل.

**الثيمات الفاتحة بقت مقروءة.** الجرافيت والبورسلين وبردية ورمال وماتشا مكانتش معروفة كثيمات فاتحة، فالنصوص الخفيفة والأزرار كانت بتختفي أبيض على أبيض. دلوقتي بتتعرف من لون نصها، وكل ثيم اتفحص: نصه بعيد عن خلفيته بفرق واضح. وكمان زوايا البطاقة بتاعة كل ثيم بقت بتتقرأ، وقائمة أجهزة الصوت بقت بلون الثيم، وكود QR بتاع الموبايل يفضل أبيض دايماً عشان الكاميرا تقراه.

**ثيمات كانت مستخبية أو واقعة.** مدار (الثيم الافتراضي) مكانش له تعريف تقراه الجزيرة فكان بيقع على زجاج Liquid؛ بقى له تعريف حقيقي. وزجاج الجزيرة نفسه والثيمات المتحركة الستة (كهربائي، كروم، الثقب الأسود، نيون متحرك، توهجات، كرات ضوئية) بقوا في معرض المظاهر. والثيم المستورد أو المدفوع بقى بيطبق على الجزيرة فعلاً بدل ما يقع على Liquid من غير ما يقول.

**قسم التطبيقات رجع في الكبسولة.** تبويب «التطبيقات» جنب الراديو: تطبيقاتك المثبتة بأيقوناتها (نفس اللي كانت في النسخة القديمة)، نقطة تحت اللي شغال، دوسة تفتحه أو تجيبه قدامك، ودوسة يمين تفتح نسخة جديدة. «إضافة تطبيق» بيفتح كل اللي متثبت عندك مع بحث، و«تعديل» يشيل من المثبتة. ومفتاح إظهاره في الإعدادات بقى شغال.

**زر «عرض الإذاعات» في الراديو.** دوس عليه يفتح لوحة صغيرة جنب الكبسولة على طول فيها الـ59 محطة بأقسامها، المحطة الحالية متعلمة، دوسة على أي محطة تشغلها وتحفظها وتقفل اللوحة. Esc أو دوسة بره تقفلها من غير ما تغير حاجة.

**بصراحة لسه:** صورة CR7 اللي جوه ثيمه مش بتترسم في الجزيرة (ألوانه بتتطبق)، ونوافذ الراديو والمهام المنفصلة لسه بهويتها الغامقة الثابتة، وتبويبات الرف والتنزيلات والبلوتوث والأخبار لسه جاية.

---

## 3.6.55 — stable

**Themes now apply completely, and the capsule wears the theme.** The closed capsule used to stay black whatever theme you picked — an internal switch with no control in Settings kept it black. Now the closed and compact capsule and toasts wear the theme's own background and text, live, no restart.

**Light themes are readable.** Graphite, Porcelain, Papyrus, Sand and Matcha were not known as light surfaces, so faint text and controls vanished white on white. They are recognised by their dark text now, and every theme is checked: its text stands well clear of its surface. Each theme's card corners are read too, the sound device menu wears the theme colour, and the phone QR code stays white so a camera can read it.

**Hidden or fallen-back themes fixed.** Madar (the default) had no definition the island could read and fell back to Liquid glass; it has a real one now. The island's own Liquid glass and the six animated themes (Electric, Chrome, Blackhole, Neon Flow, Flares, Balls) are in the Looks gallery. Imported and paid themes now actually apply to the island instead of silently falling back to Liquid.

**The Apps section is back in the capsule.** An «التطبيقات» tab beside Radio: your pinned apps with their icons (the same pins the old version had), a dot under the ones running, a press opens or brings forward, a right-press starts a fresh one. "Add app" lists everything installed with search; "Edit" unpins. Its Settings visibility switch works now.

**A «عرض الإذاعات» (show stations) button in Radio.** It opens a small panel right beside the capsule with all 59 stations in their sections, the current one marked; pressing a station plays it, saves it, and closes the panel. Esc or a press outside closes it unchanged.

**Still honestly:** the CR7 photo inside its theme is not drawn on the island (its colours apply), the separate Radio/Tasks windows keep their fixed dark identity, and Shelf/Downloads/Bluetooth/News tabs are still coming.

---

## 3.6.54 — نسخة مستقرة / stable

**تكملة ظبط الإعدادات.** عناصر الإعدادات اللي اتربطت في 3.6.53 (إظهار التبويبات، الساعة، إزالة البلور، الفتح بالنقر فقط، العيون) بقت باينة في صفحة الإعدادات نفسها — كانت مستخبية. وعناصر تانية لسه مش مبنية في الجزيرة الأصلية (مجلد الموسيقى، مرايا الإشعارات المكررة، مقابض تخصيص الشكل، مفاتيح صفحة الألعاب ما عدا إحصائيات المعالج) بقت مقفولة ومكتوب جنبها إنها قريباً، بدل ما تدوس وميحصلش حاجة.

---

## 3.6.54 — stable

**Settings finishing touches.** The controls wired in 3.6.53 (tab visibility, clock, Remove blur, open-on-click-only, eyes) now actually show in Settings — they were hidden. More not-yet-native controls (music folder, the duplicate notification-mirror row, look-customise knobs, Games switches except CPU/memory stats) are disabled and labelled as coming soon instead of silently doing nothing.

---

## 3.6.53 — نسخة مستقرة / stable

**أشكال البطاقة بقت بتتطبق على الجزيرة فعلاً.** في 3.6.52 اختيار الشكل من الإعدادات › المظاهر كان بيتحفظ بس الجزيرة الأصلية مكانتش بتقراه، فمكانش بيحصل حاجة. دلوقتي التسعة شغالين وبيتطبقوا وانت واقف من غير إعادة تشغيل: الكلاسيكية، الشريط الجانبي (أيقونات التبويبات على جنب)، الغلاف هو البطاقة (الصورة مالية الكارت والتحكم فوقها)، اللوحة الضيقة (بورتريه للمشغّل: الصورة فوق والتحكم تحتها، وباقي التبويبات بالعرض الكامل)، الكبسولة، البطاقة المقسومة بخط، كومة البطاقات، الهادئة (أسماء التبويبات بس من غير تعبئة)، والدوك السفلي (أيقونات التبويبات تحت). اختيارك بيتحفظ ويفضل بعد إعادة التشغيل، وقفل البرو زي ما هو.

**الجزيرة بتفتح لما تقف عليها بالماوس.** قلّلت وقت الانتظار وكبّرت منطقة الإحساس، وصلّحت حالة كانت بتعلّق بعد سحب الجزيرة فمتفتحش بالوقوف عليها. وخيار «الفتح بالنقر فقط» بقى بيتنفذ فعلاً لو فعّلته.

**الإعدادات بقت شبه الجزيرة وبتتنفذ عليها.** صفحة الإعدادات بقت بنفس هوية الجزيرة: أخضر غامق زجاجي ولمسة نعناعي، بدل الأبيض القديم. وربطت عناصر كانت بتتحفظ ومبتعملش حاجة: إظهار/إخفاء تبويبات الوسائط والصلاة والمؤقت والنظام، ساعة جنب التبويبات، إزالة البلور، عيون الجزيرة، واختيار جهة الجزيرة شمال/يمين بالظبط، وحالة الزجاج في حل المشاكل. والعناصر اللي لسه مش مبنية في الجزيرة الأصلية (تبويب التطبيقات والرف، تذكير المية والاستراحة والحديث والورد، طريقة حساب الصلاة والتقويم الهجري، وغيرها) بقت مقفولة ومكتوب جنبها «قريباً في الجزيرة — لسه مش شغال في النسخة دي» بدل ما تدوس عليها وميحصلش حاجة.

**لسه زي ما هو بصراحة:** تبويبات التطبيقات والرف والتنزيلات والبلوتوث والأخبار جوّه الجزيرة، ولوحات الذكر والورد والحديث — دي لسه جاية في نسخ بعدين.

---

## 3.6.53 — stable

**Card shapes now actually apply to the island.** In 3.6.52 choosing a shape in Settings › Looks saved the choice but the native island never read it, so nothing happened. All nine work now and apply live, no restart: Classic, Side rail (tab icons down the side), Artwork card (the cover fills the card, controls float on it), Narrow panel (a portrait player — artwork on top, controls under it; other tabs keep the full width), Capsule, Split card, Card stack, Quiet readout (tab names only, nothing filled in) and Bottom dock (tab icons along the bottom edge). Your choice is saved across restarts, and Pro gating is unchanged.

**Hovering the island opens it.** The wait is shorter, the hover area is bigger, and a stuck state after dragging the island (hover then did nothing) is fixed. "Open on click only" is also honoured now when you turn it on.

**Settings match the island and apply to it.** Settings now wear the island's identity — deep green glass with a mint accent instead of the old white page. Controls that saved but did nothing are wired: showing/hiding the Media, Prayer, Timer and System tabs, the clock beside the tabs, Remove blur, the island's eyes, choosing the island's exact left/right side, and the glass status in Troubleshooting. Controls whose native feature is not built yet (Apps/Shelf tabs, water/break/hadith/wird reminders, prayer calculation method and Hijri calendar, and a few more) are disabled and labelled "Coming to the island — not working in this version yet" instead of silently doing nothing.

**Still honestly not back:** Apps, Shelf, Downloads, Bluetooth and News tabs inside the island, and dhikr/wird/hadith panels — those come in later versions.

---

## 3.6.52 — نسخة مستقرة / stable

**الجزيرة بقت Native، مش صفحة ويب.** النوتش اللي فوق الشاشة بيترسم دلوقتي بالبرنامج نفسه (Direct2D)، من غير متصفح وراه، فهو أخف وأسرع. الشكل والمميزات منقولة من Notchy (مفتوح المصدر GPL) ومتظبطة على هوية Finish Island والعربي. الإعدادات والمشغّل المصغّر ونوافذ الراديو والمهام لسه نوافذ منفصلة زي ما هي، وإعداداتك وحسابك ومحطتك المحفوظة زي ما هي في نفس المكان.

**تبويبات جديدة:** الماتشات لايف وجدول الترتيب (والدوري المصري موجود)، ملاحظات سريعة، الحافظة مع إرسال واستقبال ملفات بين الموبايل والكمبيوتر بكود QR، التنبيهات على كارت زجاجي ونقطة للّي لسه مشفتهوش، تسجيل الشاشة، وأشكال للنوتش وهو مقفول وثيمات بتتحرك مع الصوت. وتبويب **راديو** جديد جوّه الجزيرة نفسها: الـ59 محطة الإسلامية بأقسامها، تشغيل وإيقاف وصوت، والمحطة المحفوظة بتفضل زي ما هي.

**بصراحة، اللي لسه مرجعش في النسخة دي:** تبويبات التطبيقات والرف والتنزيلات والبلوتوث والأخبار جوّه الجزيرة، وعدّاد الذكر والورد والحديث كلوحات، وأشكال البطاقة التسعة والدوك السفلي. الحسابات والاشتراكات والإضافات والمهام موجودة في الإعدادات ونوافذها زي ما هي. اللي ناقص هييجي في نسخ جاية، ومفيش زرار شكلي: اللي باين بيشتغل.

---

## 3.6.52 — stable

**The island is native now, not a web page.** The notch at the top of the screen is drawn by the app itself (Direct2D) with no browser behind it, so it is lighter and faster. The shape and features are ported from Notchy (open source, GPL) and adapted to Finish Island's identity and Arabic. Settings, the mini player and the radio/tasks windows remain separate windows, and your settings, account and saved station stay exactly where they were.

**New tabs:** live matches and standings (the Egyptian league included), quick notes, clipboard with phone↔PC file transfer by QR code, notifications on a glass card with an unseen dot, screen recording, closed-notch looks and themes that move with the sound. And a new **Radio** tab inside the island itself: the 59 Islamic stations in their sections, play/stop/volume, and your saved station is kept.

**Honestly, what is not back yet in this version:** Apps, Shelf, Downloads, Bluetooth and News tabs inside the island, dhikr/wird/hadith panels, and the nine card shapes and bottom dock. Accounts, subscriptions, plugins and tasks are in Settings and their windows as before. The rest comes in later versions, and there are no decorative buttons: what shows, works.

---

## 3.6.51 — نسخة مستقرة / stable

**أزرار التشغيل رجعت جوّه الكارت.** في الشكل القديم (276 ارتفاع) الكروم بتاع 3.6.47 كان بياكل مساحة المشغّل، فصف prev/play/next كان بيطلع بره حرف البطاقة السفلي — ده اللي شفته في الجهاز. قصّرت الكروم، والصورة بقت تاخد المساحة اللي فاضلة، فالعنوان وشريط التقدم وأزرار التشغيل كلهم جوّه الكارت، على 100% و125% و150% تكبير. ونفس الحاجة للدوك (m8) عشان ميحصلش تراكب مع الدوك.

**«التحديث مبدأش» مبقاش إنذار كاذب.** الرسالة دي كانت بتطلع لو الماركر بتاع محاولة قديمة لسه موجود بعد ما نصّبت نسخة أحدث بإيدك. دلوقتي مبتطلعش إلا لو النسخة اللي المحاولة كانت بتحاول تنزّبها لسه أحدث من اللي شغّالة. ولو حصل فشل حقيقي، الكارت بقى يقول السبب (آخر سطور update.log) ومسار اللوج يبان على التولتيب.

---

## 3.6.51 — stable

**The transport row is inside the card again.** In the classic shape (276 tall) the 3.6.47 chrome ate the player's room, so the prev/play/next row sat on the card's bottom edge and spilled past it — what you saw on your machine. The chrome is trimmed and the artwork takes whatever height is left, so the title, the seek bar and the transport all sit inside the card at 100%, 125% and 150% scaling. The dock shape (m8) gets the same treatment so it cannot overlap the dock.

**"Update didn't start" is no longer a false alarm.** That message came from a marker left by an older attempt when you had already installed a newer build by hand. It now only appears while the version that attempt wanted is still newer than the one running, and a real failure names its reason (the last lines of update.log) on the card, with the log's path on its tooltip.

---

## 3.6.50 — نسخة مستقرة / stable

**الكارت رجع لثيمك.** البطاقة بقت بتاخد لون الثيم اللي انت مختاره تاني — الافتراضي غامق زي الموك-أب — بدل الأبيض، والتاب المفتوح في الدوك بلون الأكسنت. وصلّحت الدوك كمان: مبقاش يغطي أزرار التشغيل، وشريط التقدم باين.

---

## 3.6.50 — stable

**The card follows your theme again.** The card takes the theme's own surface again — Original is the dark card of the mock-up — instead of the forced white, and the open dock tab carries the accent. The dock no longer covers the transport buttons and the seek bar is visible.

---

## 3.6.49 — نسخة مستقرة / stable

**دوك سفلي.** التبويبات سابت الهيدر وبقت صف أيقونات في دوك على حرف البطاقة السفلي زي دوك الماك، والتاب المفتوح في مربع أزرق. اختاره من الإعدادات › المظاهر › شكل البطاقة، أو من أيقونة البرنامج في شريط المهام.

---

## 3.6.49 — stable

**Bottom dock.** The tabs left the header and became a row of icons in a dock along the card's bottom edge, the way the Mac's dock sits, with the open tab in a blue tile. Pick it from Settings › Appearances › Card shape, or from the tray icon.

---

## 3.6.48 — نسخة مستقرة / stable

**إصلاح مواقيت الصلاة.** الصفوف كانت مضغوطة ومتداخلة؛ دلوقتي كل صلاة في سطر بارتفاع مريح والقائمة بتتمرر لوحدها.

---

## 3.6.48 — stable

**Prayer times fixed.** Rows were squeezed and overlapping; each prayer now sits on its own comfortable line and the list scrolls on its own.

---

## 3.6.47 — نسخة مستقرة / stable

**هوية جديدة نهائيًا.** أبيض نقي، خط عربي أسود عريض، أزرق كهربائي واحد. مفيش زجاج ولا كروت ولا تدرجات: مواقيت الصلاة قائمة سطر سطر، والإعدادات صفحة بيضا نضيفة.

---

## 3.6.47 — stable

**A completely new identity.** Pure white, bold black Arabic type, one electric blue. No glass, no cards, no gradients: prayer times as a clean list, settings as a clean white page.

---

## 3.6.46 — نسخة مستقرة / stable

**الواجهة اتقلبت 360 درجة.** هوية برقوقية غروب ومرجاني، شريط التنقل بقى دوك عائم تحت، أشكال كبيرة وناعمة، والتلات أشكال لسه موجودين بألوانهم الجديدة.

---

## 3.6.46 — stable

**The interface turned 360 degrees.** Sunset plum and coral identity, navigation as a floating dock at the bottom, big soft shapes, and the three shapes remain in their new colours.

---

## 3.6.45 — نسخة مستقرة / stable

**مواقيت الصلاة بقت واضحة.** كروت صلبة بلون الشكل المختار، نص مقروء، والصلاة الجاية مميزة، ومفيش حاجة مقصوصة.

---

## 3.6.45 — stable

**Prayer times readable.** Solid cards in the chosen shape's colours, clear text, next prayer highlighted, nothing cut off.

---

## 3.6.44 — نسخة مستقرة / stable

**التلات أشكال كلهم في البرنامج.** كحلي ليلي ودهبي، عاجي نهاري وأخضر حكيم، أسود فحمي وزمردي متوهج. اختار من الإعدادات › المظاهر وجرّب بنفسك، والشكل بيطبق على الجزيرة والإعدادات مع بعض.

---

## 3.6.44 — stable

**All three shapes in the app.** Midnight navy and amber, ivory daytime sage, charcoal emerald glow. Pick from Settings › Appearances and try them yourself; the shape applies to island and settings together.

---

## 3.6.43 — نسخة مستقرة / stable

**إصلاح شكل الإعدادات.** النسخة اللي فاتت خلطت الهوية الجديدة مع القديمة فالنص بقى مش مقروء. دلوقتي الإعدادات كلها كحلي ليلي ودهبي، والنص واضح في كل صفحة.

---

## 3.6.43 — stable

**Settings look fixed.** The last build mixed the new identity with the old one and text became unreadable. Settings are now fully midnight navy and amber, readable on every page.

---

## 3.6.42 — نسخة مستقرة / stable

**البرنامج من الصفر.** هوية واحدة جديدة: كحلي ليلي غامق ودهبي كهرماني وزجاج هادي، في الجزيرة والحبة الصغيرة والإعدادات والصلاة والراديو والأذكار. الثيمات اتشالت، البرنامج بقى بشكل واحد متناسق.

---

## 3.6.42 — stable

**The app from zero.** One new identity: deep midnight navy, warm amber gold, calm glass — island, compact pill, settings, prayer, radio and dhikr. Themes are gone; the app has one harmonious look.

---

## 3.6.41 — نسخة مستقرة / stable

**الثيم المختار بيظهر في كل حالات الجزيرة**، بما فيها الحبة الصغيرة اللي فيها سرعة النت. قبل كده لون التصميم كان بيغطي صورة الثيم هناك.

---

## 3.6.41 — stable

**The chosen theme shows in every island state**, including the small network-speed pill. The redesign colour used to cover the theme picture there.

---

## 3.6.40 — نسخة مستقرة / stable

**ثيم CR7 بقى بصورة كريستيانو نفسه** بقميص البرتغال رقم 7 في احتفاله الشهير، مع نبض الإضاءة المتحرك.

---

## 3.6.40 — stable

**The CR7 theme now carries Cristiano himself**, Portugal number 7 shirt in his famous celebration, with the moving light pulse.

---

## 3.6.38 — نسخة مستقرة / stable

**تغيير الصوت بقى بيغيّر الصوت بس.** اختيارك للمحطة كان بيتشال من غير ما حد ياخد باله لو كانت من الإذاعات الجديدة، فأول ما تحرّك الصوت البرنامج كان يرجع لأول محطة في القائمة.

**والمحطة اللي شغالة مش بتتغير لوحدها**، لا مع تحديث البرنامج ولا مع تغيير إعداد.

---

## 3.6.38 — stable

**Changing the volume changes the volume only.** A station picked from the new live list was never saved, so moving the volume slider put the radio back on the first station in the list.

**A playing station no longer moves by itself**, not on an update and not when a setting changes.

---

## 3.6.37 — نسخة مستقرة / stable

**إذاعات AAC رجعت تشتغل.** الشارقة والكويت بقت بتتفك وتشتغل، بعد ما فاكّ الـ AAC اتشال من النسخ اللي بعد 3.6.24 من غير ما حد ياخد باله.

**ولو البث وقف، المشغّل بيبني الفاكّ من جديد على نفس البث** بدل ما يفضل ساكت والواجهة تقول «شغال»، ولما المحطة تخلص بجد الشاشة بتقول السبب بالعربي.
## 3.6.39 — نسخة مستقرة / stable

**ثيم كريستيانو رونالدو CR7.** رقم 7 الدهبي وكشافات الملعب وموجات البرتغال، بنبض إضاءة متحرك، في معرض المظاهر.

---

## 3.6.37 — stable

**The AAC stations play again.** Sharjah and Kuwait decode and play: the AAC decoder had dropped out of the builds after 3.6.24 without anyone noticing.

**A stream that drops now heals itself.** The player builds its decoder again on the same bytes instead of going quiet while the page still says "playing", and when the station has really stopped the screen says why in Arabic.
**Cristiano Ronaldo CR7 theme.** The golden 7, stadium floodlights and Portugal waves, with a moving light pulse, in the themes gallery.

---

## 3.6.36 — نسخة مستقرة / stable

**عدّاد التثبيتات بقى بيعدّ من أول ما البرنامج يفتح**، باسم الجهاز والنسخة، عشان لوحة المالك تعرف مين ثبّت الأداة فعلًا.

---

## 3.6.36 — stable

**The install counter now counts from app startup**, with device name and version, so the owner panel knows who really installed the tool.

---

## 3.6.35 — نسخة مستقرة / stable

**فترة تجريبية مجانية من غير إيميل ولا كلمة سر.** من صفحة برو في الإعدادات، زرار واحد بيفتح برو 14 يوم على جهازك. والموقع بقى بيعدّ كام واحد ثبّت الأداة.

---

## 3.6.35 — stable

**Free trial with no email and no password.** One button on the Pro page opens Pro for 14 days on your device. The site now counts how many installed the tool.

---

## 3.6.34 — نسخة مستقرة / stable

**جزء التابات اتبنى من الأول.** التاب المختار بيكبر بنعومة ويظهر اسمه بحبر غامق على المريمية، والباقي أيقونات هادية بمقاس واحد، وكل التابات باينة.

---

## 3.6.34 — stable

**The tabs part rebuilt from zero.** The selected tab grows smoothly and shows its name in dark ink on sage; the rest are calm icons at one size, and every tab is visible.

---

## 3.6.33 — نسخة مستقرة / stable

**تابات متفاعلة.** كل التابات باينة، واللي تدوس عليه بيكبر ويظهر اسمه، والباقي بيصغر لأيقونته بس، بحركة ناعمة.

---

## 3.6.33 — stable

**Interactive tabs.** Every tab is visible; the one you press grows and shows its name while the rest shrink to their icons, with a smooth morph.

---

## 3.6.32 — نسخة مستقرة / stable

**الشريط اللي فوق بقى أصغر ومتناسق.** ارتفاع واحد، أيقونات بمقاس واحد 16، مسافات متساوية، والتبويب المختار بقى كبسولة هادية بدل دايرة كبيرة.

---

## 3.6.32 — stable

**The top bar is smaller and harmonious.** One height, one 16px icon size, even gaps, and the selected tab is a calm pill instead of a big circle.

---

## 3.6.31 — نسخة مستقرة / stable

**إصلاحات من صور صاحب البرنامج.** صفحة الذكر كانت مقصوصة بسبب ارتفاع الجزيرة الثابت، فبقت الصفحات بتتمرر جوه الجزيرة وعدّاد الذكر بقى على قد الارتفاع. وشريط الأيقونات اللي فوق بقى بيتنفس من غير زحمة، واسم التطبيق ما بقاش يتقص.

---

## 3.6.31 — stable

**Fixes from the owner's screenshots.** The dhikr page was cut off by the island's fixed height, so panels now scroll inside the island and the dhikr counter fits the height. The top icon bar breathes without crowding, and the app name no longer truncates.

---

## 3.6.30 — نسخة مستقرة / stable

**إعادة بناء المقاسات والمسافات من الصفر.** مقياس واحد للبرنامج كله، الجزيرة والإعدادات: مسافات 4/8/12/16/20/24/32، زوايا 12/16/20، خطوط 12 لحد 30، أيقونات 18، أزرار ومفاتيح بارتفاعات ثابتة، وكروت الصلاة بمقاس واحد ومحاذاة واحدة. كل تفصيلة صغيرة على نفس المقياس.

---

## 3.6.30 — stable

**Measurements and spacing rebuilt from zero.** One scale for the whole app, island and Settings alike: spacing 4/8/12/16/20/24/32, radii 12/16/20, type 12 to 30, 18px icons, fixed button and switch heights, and prayer cards all one size with one alignment. Every small detail on the same scale.

---

## 3.6.29 — نسخة مستقرة / stable

**إعادة تصميم التطبيق كامل بنظام واحد متناسق.** الجزيرة وكل صفحاتها بقت زجاج أخضر فحمي هادي ومريمية وعاجي، متناسقة مع تصميم الإعدادات، من غير أخضر صارخ ولا عناصر مختلفة الذوق. ومميزات جديدة: عدّاد ذكر بهدف يومي وحلقة تقدم، وعدّاد الصلاة الجاية أوضح وأكبر.

---

## 3.6.29 — stable

**The whole app redesigned as one harmonious system.** The island and all its pages now share deep charcoal-green glass, calm sage and warm ivory, matching the Settings design, with no harsh green and no mismatched elements. New: a dhikr counter with a daily goal and progress ring, and a clearer, larger next-prayer countdown.

---

## 3.6.28 — نسخة مستقرة / stable

**الإعدادات بقت زي تصميم كانفا بالظبط.** القائمة الجانبية على اليمين فعلًا (كانت بتظهر شمال)، وبطاقات علامات التبويب عاجية ومريمية بنص مقروء بدل الأزرق الباهت، وعلامة البرنامج رجعت لشكل الجزيرة بدل المربع الملون.

---

## 3.6.28 — stable

**Settings now matches the approved Canva design.** The sidebar is truly on the right (it was flipping to the left), the tab chips are ivory and sage with readable ink instead of pale blue, and the brand mark is the island pill again instead of a coloured block.

---

## 3.6.27 — نسخة مستقرة / stable

**تصميم الإعدادات المريح الأنيق.** عاجي دافي وأخضر مريمية هادي، مساحات واسعة وخط كبير مريح للعين، كروت ناعمة، والقائمة على اليمين. التصميم اتعمل على كانفا واختاره صاحب البرنامج قبل التنفيذ.

---

## 3.6.27 — stable

**The comfortable, elegant Settings design.** Warm ivory and calm sage, generous space, large readable type, soft cards, and the options sidebar on the right. Designed in Canva and chosen by the owner before it was built.

---

## 3.6.26 — نسخة مستقرة / stable

**شريط الخيارات بقى على اليمين، والتصميم اتغير خالص.** بدل الشريط اللي فوق، الخيارات بقت قائمة جانبية على اليمين بأسمائها كلها، والهوية بقت كحلي ليلي وبنفسجي وفضي بدل الزمردي والدهبي.

---

## 3.6.26 — stable

**The options moved to the right, and the design changed completely.** Instead of the strip on top, the options are now a sidebar on the right with every name visible, in a midnight indigo and violet identity with silver text instead of emerald and gold.

---

## 3.6.25 — نسخة مستقرة / stable

**إعادة تصميم الإعدادات كلها.** كل الصفحات بقت بهوية واحدة فخمة: أسود فحمي وزمردي ودهبي، كروت زجاجية بحدود دهبية رفيعة، مفاتيح زمردية، وأسماء الأقسام باينة كلها في شريط التنقل. التصميم اتعمل على كانفا الأول واتعرض قبل التنفيذ.

---

## 3.6.25 — stable

**Settings redesigned on every page.** One luxurious identity throughout - deep charcoal, emerald and warm gold, glassy cards with a thin gold edge, emerald switches, and every section name visible in the navigation strip. Designed in Canva first and reviewed before it was built.

---

## 3.6.23 — نسخة مستقرة / stable

**أوامر الراديو بقت توصل.** أوامر التشغيل الصوتي من البرنامج كانت مسجلة في جدول نافذة المحطات، وصفحة الجزيرة ما بتوصلوش، فالأمر كان بيختفي من غير ما يتكتب حاجة في اللوج والصفحة تفضل على «جارٍ الاتصال». دلوقتي الأوامر بتتجاوب من مكانها الصح.

---

## 3.6.23 — stable

**The radio commands now arrive.** The native player's commands were registered in the station window's channel table, which the island page never reaches, so a play command vanished unlogged and the page waited on "connecting" forever. They are answered where the island actually sends them.

---

## 3.6.22 — نسخة مستقرة / stable

**إصلاح تهنيجة الراديو.** في 3.6.21 الصوت بقى من البرنامج نفسه، بس فتح الصوت كان بيحصل في نفس مسار الواجهة، فالتطبيق كان بيهنج على «جارٍ الاتصال» ومبيكتبش حاجة في اللوج. دلوقتي الفتح والقراءة في الخلفية، والواجهة بترد فوراً وبتعرض الحالة: جارٍ الاتصال، شغال، أو سبب الخطأ بالعربي. ولو المحطة ما بعتتش صوت في ١٥ ثانية أو فك الترميز ما فتحش في ٢٠ ثانية، بيظهر خطأ واضح بدل التعليق. وكل خطوة بتتكتب في `nova.log` قبل ما تنفذ.

**٧ ثيمات جديدة:** Madina وFajr وSahra وZamrud وQahwa وLayl وWard، واستيراد الثيمات بقى يقبل صورة مضمّنة جوه ملف الثيم نفسه.

---

## 3.6.22 — stable

**The radio hang is fixed.** In 3.6.21 the sound moved into the app, but opening it blocked the page's own thread, so the app hung on "connecting" and logged nothing. Opening and reading now happen in the background, the page answers at once and shows the phase - connecting, playing, or the Arabic reason it failed. A station that sends nothing in 15 s, or a decoder that does not open in 20 s, becomes a visible error instead of a hang. Every step is logged before it runs.

**Seven new themes** - Madina, Fajr, Sahra, Zamrud, Qahwa, Layl, Ward - and theme import now accepts a picture embedded in the theme file itself.

---

## 3.6.21 — نسخة مستقرة / stable

**الصوت بقى من البرنامج نفسه، مش من صفحة الويب.** كل اللي جربناه قبل كده كان الصفحة هي اللي بتشغّل الصوت، والويندوز عندك ما شغّلش ولا محطة. دلوقتي البرنامج هو اللي بيجيب البث ويفك ترميزه ويشغّله على جهاز الصوت مباشرة، والصفحة بقت بس أزرار: تشغيل، إيقاف، مستوى الصوت، وبتقرا الحالة. يعني الصوت مابقاش معتمد على الصفحة ولا على الشبكة بتاعتها ولا على أي حاجة جوّه WebView2.

**ولو جهاز الصوت مش راضي يفتح، الشاشة بتقول السبب بالعربي** بدل ما تسكت: «مفيش جهاز صوت» أو «مش قادر أفك ترميز الصوت» أو «مش قادر أوصل للمحطة»، وكل خطوة بتتكتب في `nova.log` بسطر يبدأ بـ `[radio] native`.

**ومستوى الصوت اللي في الصفحة هو اللي بيحرّك الصوت** — نفس ٤٩٪ اللي عندك بيتطبق على التشغيل الجديد.

---

## 3.6.21 — stable

**The sound is the app's own now, not the web page's.** Everything we tried until now had the page playing the audio, and on your Windows it never started a single station. Now the app fetches the stream, decodes it and plays it on the sound device itself; the page is only buttons — play, stop, volume — and reads the state back. So playback no longer depends on the page, on its network, or on anything inside WebView2.

**And if the sound device will not open, the screen says why in Arabic** instead of staying silent: "no audio device", "cannot decode the audio", "cannot reach the station", and every step is written to `nova.log` on a line starting with `[radio] native`.

**The volume in the page drives the sound** — the 49% you have set applies to the new player.

---
