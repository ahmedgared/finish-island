## 3.6.2 — نسخة تجريبية / prerelease

**الشريط الأحمر في 3.6.1 كان بيتكلم عن عيب في الكود نفسه، واتصلح.** الرسالة `bridge: Maximum call stack size exceeded` كانت جاية من دالة `listen` جوه صفحة الرصيف: بدل ما تنادي جسر التطبيق، كانت بتنادي نفسها. كل نداء ليها كان بيرجع لنفسه لحد ما الستاك يخلص، فمافيش أي حدث من التطبيق كان بيوصل للشريط — وعشان كده الساعة والتاريخ كانوا بيظهروا (بيترسموا قبل الجسر) ومربعات التطبيقات ما كانتش بتظهر خالص.

دلوقتي `listen` بتنادي `window.dock.on` فعلاً، ولو الجسر مش موجود بتقول `no bridge` بوضوح بدل ما تلف على نفسها.

**النتيجة:** مربعات تطبيقاتك بترجع تظهر، والساعة والصلاة والطقس والتراي بيشتغلوا، والشريط الأحمر ما بقاش يظهر.

---

## 3.6.2 — prerelease

**The red strip in 3.6.1 was reporting a real bug in the code, and it is fixed.** The message `bridge: Maximum call stack size exceeded` came from the `listen` helper inside the dock's own page: instead of calling the app's bridge, it called itself. Every subscription recursed into itself until the stack ran out, so no event from the app ever reached the bar - which is why the clock and date appeared (they paint before the bridge) while the app tiles never appeared at all.

`listen` now calls `window.dock.on` for real, and when the bridge is absent it says `no bridge` plainly instead of looping.

**The result:** your app tiles are back, the clock, prayer, weather and tray all run, and the red strip no longer appears.

---

## 3.6.1 — نسخة تجريبية / prerelease

**إصلاح الرصيف الفاضي.** في 3.6.0 كان الشريط بيطلع بأيقونات التراي بس، من غير ساعة ولا صلاة ولا طقس ولا مربعات تطبيقات. السبب إن صفحة الرصيف كانت بتقف قبل ما ترسم أي حاجة: أول ما تلمس الجسر أو تستنى منه رد، أي فشل كان بيسكتها كلها.

دلوقتي: الساعة والتاريخ بيترسموا الأول (مش محتاجين التطبيق)، كل استدعاء للجسر محمي، كل سؤال ليه سقف ٤ ثواني، ولو حصل أي عطل بيظهر شريط أحمر جوه الرصيف نفسه بيقول السبب — وبيتكتب في اللوج بسطر `[dock]`.

---

## 3.6.1 — prerelease

**The empty bar, fixed.** In 3.6.0 the bar showed only the tray icons: no clock, no prayer, no weather, no app tiles. The dock's page stopped before it painted anything - the moment it touched the bridge or waited on an answer, any failure silenced the whole page.

Now: the clock and date paint first (they need nothing from the app), every bridge call is guarded, every question is bounded at 4 s, and anything that goes wrong shows as a red chip in the bar itself, saying why - and as a `[dock]` line in the log.

---

## 3.6.0 — نسخة تجريبية / prerelease

**الرصيف بقى شريط واحد.** بدل تلات بولات منفصلة، بقى شريط زجاجي واحد: من اليمين أوامر سريعة وترس الإعدادات، وبعده مربعات تطبيقاتك، وبعدهم الصلاة والطقس والساعة، وعلى الشمال التراي (الاتصال، الصوت، البطارية بالنسبة المئوية). النقطة الصغيرة تحت المربع معناها التطبيق شغال.

**معاينة نوافذ التطبيق.** تقف على مربع تطبيق نص ثانية، فتطلع كارتة فيها نوافذ التطبيق دي بصورة كل نافذة واسمها، وتحتها تثبيت / تصغير / فتح. الكليك على نافذة بيجيبها لقدام.

**خيارات الرصيف.** كليك يمين على الشريط يفتح لوحة فيها: إخفاء تلقائي، صف واحد أو صفّين، شفافية الزجاج، الحجم، وإضافة/إزالة ويدجتس الشريط.

**كارتتين جديدتين على سطح المكتب** (من Settings › Widgets): كارتة الطقس (الدرجات وحالة السما والمدينة) وكارتة الساعة والتاريخ.

نسخة تجريبية: مش بتنزل تلقائياً لحد، و`releases/latest` لسه على 3.4.1.

---

## 3.6.0 — prerelease

**The dock is one bar.** Instead of three floating pills, a single glass strip: quick actions and the Settings gear at the start, your app tiles next, then the next prayer, the weather and the clock, and the tray at the end (connection, speaker, battery with its percentage). The small dot under a tile means that app is running.

**Window previews.** Rest on an app tile for a moment and a card opens with that app's own windows, each with a picture of itself and its title, and pin / minimise / open under them. Clicking a window brings it forward.

**Dock options.** Right-click the bar: hide by itself, one row or two, how strong the glass is, the size, and which widgets the bar carries.

**Two new desktop cards** (Settings › Widgets): the weather card (degrees, the sky in a word, the place) and the clock and date card.

Prerelease: nothing auto-updates onto it, and `releases/latest` stays on 3.4.1.
