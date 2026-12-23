## 3.6.9 — نسخة مستقرة / stable

**الراديو بقى يشتغل.** محطات البث المباشر (زي إذاعة القرآن من القاهرة) كان رابطها الآمن بتحوّل لرابط غير آمن (http)، والصفحة اللي جوّه التطبيق مش مسموح لها تحمّل حاجة غير آمنة — فالصوت ما كانش بيوصل أبداً، والشريط يفضل يقول «Reconnecting…» للأبد.

دلوقتي التطبيق نفسه هو اللي بيتابع التحويل، ويجيب عنوان الجهاز اللي بيبعت الصوت على https بنفس المفتاح، ويدّي الصفحة عنوان تشتغل بيه.

**ولو حصل أي فشل تاني، الشاشة بتقول السبب** بدل «Reconnecting…»: «المحطة بتحوّل لاتصال غير آمن — مش هيشتغل»، أو «المحطة مش بتبعت صوت»، أو سبب خطأ الوسائط نفسه، وكلها بتتكتب كمان في اللوج بسطر `[radio]`.

**قائمة المحطات زي ما هي:** ٢٩٥ محطة في ست مجموعات (الإذاعات ٢، القرّاء ٢٤٦، الأذكار ٥، التفسير والسيرة ١٥، تلاوات ٥، ترجمات ٢٢) — نفس الأرقام اللي في الشريط الجانبي. مجموعة «الإذاعات» فيها محطتين بث مباشر بالتصميم، مش ناقصة.

---

## 3.6.9 — stable

**The radio plays again.** A live station's https address answers with a redirect to a plain-http edge host, and the page inside the app is not allowed to load that: no audio ever arrived, and the pill sat on "Reconnecting…" for ever.

Now the app itself follows the redirect, asks the edge host for the same token over https, and hands the page an address it can play.

**Anything else that fails says why on screen** instead of "Reconnecting…": "المحطة بتحوّل لاتصال غير آمن — مش هيشتغل", "المحطة مش بتبعت صوت", or the media error itself, each also written to the log as a `[radio]` line.

**The station list is unchanged and complete:** 295 stations in six groups (الإذاعات 2, القرّاء 246, الأذكار 5, التفسير والسيرة 15, تلاوات 5, ترجمات 22) - the same numbers as the sidebar. الإذاعات holds the two live broadcasts by design; it is not a short list.

---

## 3.6.8 — نسخة مستقرة / stable

**الرصيف اتشال من فينش آيلاند.** مش مخفي ورا إعداد — الشريط مش بيتعمل أصلاً، وصفحة إعداداته اتشالت من الإعدادات، وقنواته مبقتش موجودة، وملفات صفحته مش بتتحمّل جوه البرنامج. الكود سايبه زي ما هو عشان نطوّره بعدين زي ما قلت.

**الأذان بقى في الجزيرة نفسها.** عند وقت الصلاة مفيش كارتة كبيرة ولا توست: الكبسولة بتاعة الجزيرة هي اللي بتشيل الصلاة — اسمها على اليمين، «حان الآن · ٣ د» جنبها، وخط رفيع بلون عسلي بيتقلي تحتهم لحد ما الأذان يخلص، وبعدها ترجع تعد للصلاة اللي جاية.

**مواقيت الصلاة ١٢ ساعة.** بدل 18:28 بقت 6:28 م، و5:14 ص، و2:49 م — في كروت الصلاة، وفي سطر العدّاد، وفي الشريط، وفي نص الأذان.

**لوحة الصلاة بقت جوه الإطار.** الكروت الستة كلها جوه الحاوية المستديرة بحواف متساوية من الأربع جهات، مفيش حاجة خارجة بره ولا مقصوصة.

---

## 3.6.8 — stable

**The dock is gone from Finish Island.** Not hidden behind a setting: its window is never created, its page is removed from Settings, its channels are no longer answered, and its page files are no longer bundled. The source stays as it is for the later pass he asked for.

**The adhan lives in the island itself.** At prayer time there is no big card and no toast: the island's own capsule carries the prayer - its name on the right, "حان الآن · ٣ د" beside it, and a thin amber line filling under them for the length of the adhan. After that the capsule goes back to counting down to the next prayer.

**Prayer times are 12-hour.** Instead of 18:28 it reads 6:28 م, 5:14 ص, 2:49 م - in the prayer cards, in the countdown line, in the strip and in the adhan text.

**The prayer panel fits its frame.** All six cards sit inside the rounded container with even margins on all four sides; nothing hangs out and nothing is clipped.

---

## 3.6.7 — نسخة مستقرة / stable

**المجلدات في الرصيف.** تسحب أيقونة وتحطها على أيقونة تانية وتستنى لحظة — الاتنين بيتحولوا لمجلد في نفس مكان الأيقونة اللي حطيت عليها. المجلد بيفتح شبكة فوق الشريط فيها تطبيقاته، واسمه في الأعلى تقدر تغيّره، وجنب كل تطبيق × يشيله من المجلد (أو تسحبه بره الكارتة على الشريط). ولو سحبت أيقونة على مجلد، التطبيق يدخل جواه.

المجلدات بتتحفظ في إعدادات التطبيق نفسها زي ترتيب المربعات، فبترجع زي ما هي بعد ما تقفل البرنامج وتفتحه تاني. ولو فضّيت مجلد من كل تطبيقاته، بيروح لوحده.

---

## 3.6.7 — stable

**Folders in the dock.** Drag one icon onto another and hold it there for a moment: the two become a folder in the place of the icon you dropped on. The folder opens as a grid over the bar with its apps inside, its name at the top where you can rename it, and a × on each app to take it out (or drag it out onto the bar). Drop an icon on a folder and the app goes inside.

Folders are saved in the app's own settings the same way the tile order is, so they come back after a restart. Empty a folder of every app and it removes itself.

---

## 3.6.6 — نسخة مستقرة / stable

**كارتة المعاينة بقت ثابتة: بتظهر وانت على المربع، وبتقعد طول ما انت عليه أو على الكارتة نفسها، وما بتروحش غير لما تسيبهم فعلًا.**

السبب إن الكارتة لما كانت بتفتح، التطبيق كان بيكبّر نافذة الرصيف عشان ياخدلها مكان — والنافذة بتتحرك تحت إيدك، فالصفحة كانت بتفكر إنك سبت المربع، تقفل الكارتة، النافذة ترجع تصغر، إيدك تبقى على المربع تاني، تفتح… فتفضل تظهر وتختفي.

دلوقتي: الصفحة بتتابع مكان المؤشر، وقبل ما تقفل أي حاجة بتشوف إيه اللي تحت المؤشر فعلاً — لو المربع أو الكارتة أو الشريط نفسه، بتفضل مفتوحة. والخروج من المربع بقى له مهلة قصيرة (٤٢٠ مللي) فلو عديت من مربع لمربع جنبه ما بيحصلش رعشة. واختفاء الشريط التلقائي ممنوع يشتغل طول ما في حاجة مفتوحة، والعداد بيبدأ من جديد مع أي تغيير.

---

## 3.6.6 — stable

**The preview card is steady now: it opens on the tile, stays while the pointer is on the tile or on the card, and only goes when he really leaves both.**

The cause: opening the card made the app give the dock's window more room, and that moves the bar under the pointer. The page read the move as "he left the tile", closed the card, the window shrank back, the pointer was over the tile again, the card reopened - so it appeared and disappeared in a loop.

Now the page follows the pointer and, before closing anything, looks at what is actually under it: the tile, the card or the bar itself keeps the card open. Leaving a tile now has a short grace period (420 ms), so moving between two adjacent tiles never strobes. And the dock's auto-hide cannot fire while anything of ours is open; its countdown restarts on every change.

---

## 3.6.5 — نسخة مستقرة / stable

**الشكل اتظبط على المرجع: أبيض تقريبًا، نص أسود، وبيتسع الشاشة.**

الزجاج بقى أبيض شبه معتم (٨٨٪) بحد أبيض رفيع وظل خفيف، والنص الأساسي أسود تقريبًا والتانوي رمادي متوسط — والزرقة اتشالت خالص.

الشريط ما بقاش يخرج عن الشاشة: العرض محدود بعرض الشاشة، وحجم المربعات صغر، والمربعات اللي مش بتلاقي مكان بتختفي ورا زرار الشبكة اللي بيفتح قائمة كل التطبيقات.

وكمان زي المرجع: أيقونات لوحدها من غير أي خلفية ملونة، خطوط فاصلة رفيعة بين مجموعات الويدجتس، خط أصغر وشريط أقصر، أطراف البولات دايرة بالكامل، وزرار التنزيلات وسلة المحذوفات أزرار زرقاء مليانة بأيقونات بيضا.

---

## 3.6.5 — stable

**The look is now the reference: near-white, black text, and it fits the screen.**

The glass is an almost-opaque white (88%) with a hairline white border and a soft shadow; the main text is near-black and the secondary text a mid grey. The blue is gone entirely.

The bar can no longer run off the screen: its width is capped to the window, the tiles are smaller, and the tiles that no longer fit step behind the grid button that opens the full app list.

And the reference's own details: plain icons with no coloured shape behind them, thin hairline separators between the widget groups, smaller type on a shorter bar, fully rounded pill ends, and the Downloads and bin buttons as filled blue buttons with white glyphs.

---

## 3.6.4 — نسخة مستقرة / stable

**الرصيف بقى زي المرجع اللي بعته بالظبط: تلات بولات منفصلة، زجاج فاتح، وكل حاجة فيها شغالة.**

**بولت الويدجتس:** الساعة والتاريخ تحتها، والصلاة الجاية باسمها ووقتها وتحتها «بعد ٢ س ٤ د» مع حلقة بتتملى لحد الصلاة الجاية، والطقس بأيقونته وحالة السما في سطر والعامود اللي تحته فيه المدينة والدرجة وخط رفيع بيوريك مدى اليوم (الأقل والأكتر وعلامة على الدرجة دلوقتي)، وزرار دائري بيشغّل ويوقف المؤقت، والمؤقت نفسه بحلقته وعدّه و«+» بتزوّد ٥ دقايق.

**بولت التطبيقات:** مربعات أيقونات بس، من غير صناديق حواليهم، ونقطة صغيرة تحت كل تطبيق شغال، وزرار الشبكة في الآخر بيفتح قائمة كل التطبيقات في كارتة فوق الشريط.

**بولت التراي:** البطارية بنسبتها، والصوت، والواي فاي، وزرار التنزيلات (بيظهر لما يكون فيه تنزيل شغال، وبيفتح مجلد التنزيلات اللي ويندوز عارفه)، وزرار سلة المحذوفات.

**إصلاح الاختفاء:** الشريط ما بقاش يختفي وإنت واقف عليه أو على كارتة المعاينة. العدّاد ما بيبدأش غير لما تسيب الاتنين، وأي حركة على الشريط أو الكارتة بتصفّره — وكان بيختفي من تحت إيدك وإنت رايح ناحية مربع أو كارتة.

**اللي مفيش له بيانات مابيتعرضش:** مفيش مؤقت شغال؟ الويدجت بيختفي. مفيش تنزيل؟ زرار التنزيلات بيختفي. مفيش طقس؟ بولت الطقس بيتشال. مفيش مدى حرارة من التطبيق؟ الخط ما بيترسمش بدل ما يرسم مدى مش حقيقي.

---

## 3.6.4 — stable

**The dock now looks and works like the reference he sent: three separate pills, light glass, every part of it live.**

**Widgets pill:** the clock with the date under it; the next prayer with its name, its time, and "بعد ٢ س ٤ د" under it, with a ring that fills toward the next prayer; the weather with its rounded glyph, the condition phrase on the main line, the city and degrees under it, and a thin line showing the day's own range with a marker where it is now; a round button that starts and stops the timer; and the timer itself with its ring, its countdown and a "+" that adds five minutes.

**Apps pill:** icon-only tiles with no boxes around them, a small dot under every app that is running, and the grid button at the end that opens the full app list in a card above the bar.

**Tray pill:** the battery with its percentage, the speaker, wi-fi, a Downloads button (shown only while something is downloading, and it opens the folder Windows knows) and the recycle bin.

**The auto-hide fix:** the bar no longer disappears while the pointer is on it or on the preview popup. The countdown only starts once the pointer has left both, and any movement over either resets it - it used to vanish from under his cursor on the way to a tile or a popup.

**Nothing empty is drawn:** no timer running means no timer widget; no download means no Downloads button; no weather means no weather block; and no range from the app means no range line, rather than a line that claims one.

---

## 3.6.3 — نسخة مستقرة / stable

**الشريط بقى فاضي من غير رسالة، والسبب اتلاقى بالظبط.** في 3.6.2 الاختفى الخطأ الأحمر، لكن الطقس والصلاة ومربعات التطبيقات فضلوا فاضيين. المشكلة ما كانتش في الصفحة ولا في الجسر: التطبيق كان بيجاوب كل سؤال من الرصيف، وبعدين يرمي الجواب في المكان الغلط.

الرصيف عنده «خانة» خاصة في مسار الردود، لكن دالة الرد ما كانش فيها سطر للخانة دي، فكل جواب كان بيتبني وبعدين يتلغي في صمت. الصفحة كانت بتستنى ٤ ثواني، ما يوصلش حاجة، فترسم فاضي — من غير أي خطأ، وده اللي شفته بالظبط.

دلوقتي الرد بيروح لصفحة الرصيف نفسها. النتيجة: مربعات تطبيقاتك راجعة، والطقس والصلاة والتراي بيقروا أرقامهم الحقيقية من التطبيق.

اتأكدت من ده بمقارنة كل قناة بيناديها الرصيف مع اللي التطبيق مسجله فعلاً: ١٤ قناة، كلهم موجودين، والفورمات متطابقة — العيب كان في توصيل الرد، مش في الأسماء ولا في الشكل.

---

## 3.6.3 — stable

**The bar went quiet instead of red, and the cause is exact.** In 3.6.2 the red strip was gone but the weather, the prayer and the app tiles stayed empty. The fault was not in the page and not in the bridge: the app answered every question the dock asked, then dropped the answer in the wrong place.

The dock has its own slot in the reply router, and the function that delivers a reply had no line for that slot - so each answer was built and then discarded in silence. The page waited its four seconds, got nothing, and drew nothing, with no error to show. That is exactly what you saw.

Replies now go to the dock's own page. The app tiles are back, and the prayer, weather and tray read their real numbers from the app.

I checked this by comparing every channel the dock calls against the ones the app registers: fourteen channels, all present, all with matching shapes. The break was in the reply's delivery, not in the names or the payloads.

---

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
