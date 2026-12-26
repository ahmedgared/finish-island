## 3.6.11 — نسخة مستقرة / stable

**الراديو بيتصل فعلاً المرة دي.** محطة البث المباشر بتبدأ من عنوان آمن وبترد بتحويل لعنوان غير آمن، والصفحة اللي جوّه التطبيق مش مسموح لها تحمّل غير الآمن، فالصوت ما كانش بيوصل خالص. من 3.6.9 البرنامج بقى يحاول يحل التحويل، بس بطريقة بتعتمد على إن ويندوز يقول له آخر عنوان، وما كانش فيه سطر واحد في اللوج يورينا وصل لفين.

دلوقتي البرنامج بيمشي ورا التحويل خطوة بخطوة من هيدر `Location` نفسه، بيحوّل العنوان لـ https، وبيكتب في `nova.log` سطر `[radio] resolve … -> …` بالعنوان اللي وصله. ولو البرنامج اتأخر في الرد، الشريط مابيفضلش على «جارٍ الاتصال…» للأبد: الانتظار بقى محدود، والصفحة بتقول السبب.

**لو المحطة لسه مش شغالة بعد التحديث:** افتح `%APPDATA%\dynamic-nova\nova.log` وابعت السطور اللي بتبدأ بـ `[radio]` — السطر ده بيقول بالظبط البرنامج وصّل فين.

---

## 3.6.11 — stable

**The radio actually connects this time.** A live station's https address answers with a redirect to a plain-http edge host, and the page inside the app is not allowed to load that, so no audio ever arrived. 3.6.9 tried to resolve the redirect, but through the request handle's own idea of where it ended up, and with nothing in the log to show where that was.

The app now walks the redirect hop by hop, reading each answer's own `Location` header, forces the address to https, and writes `[radio] resolve … -> …` to `nova.log` with the address it ended at. And a slow answer no longer leaves the pill on "Connecting..." for ever: the wait is bounded and the page names the reason.

**If a station still will not play after updating:** open `%APPDATA%\dynamic-nova\nova.log` and send the lines that start with `[radio]` — that line says exactly where the app got to.

---

## 3.6.10 — نسخة مستقرة / stable

**التطبيق ما بقاش يقع وهو بيفتح.** عيب واحد كان بيمنع 3.6.9 إنه يفتح خالص: البرنامج بيقرا ملاحظات الإصدار الجديد عشان يعرضها، وملاحظات 3.6.9 كانت ٢١٩٣١ بايت، والبرنامج كان بيقصّها عند ٢٠٠٠٠ بايت — والقص عند بايت في نص حرف عربي بيرمي البرنامج. عشان كده كانت الرسالة بتقول «couldn't start» وملف nova.log فيه سطر updater.rs.

دلوقتي القص بيتحسب بالحروف مش بالبايتات، فمهما طالت الملاحظات مش هتتكسر حرف.

**ومفيش تحديث يقدر يقفل البرنامج تاني.** فحص التحديث بقى في مسار آمن: أي خطأ جواه بيتكتب في nova.log وبس، والبرنامج يفضل شغال ويعيد المحاولة بعد كده. وأي خطأ في أي خيط خلفي بعد ما الجزيرة تفتح بيتكتب في اللوج ومش بيقفل البرنامج؛ اللي بيقفل البرنامج بقى هو خطأ في الخيط الرئيسي أو خطأ قبل الفتح، ولسه بيظهر على الشاشة.

**لو البرنامج عندك واقف على 3.6.8:** نزّل ملف التثبيت ده وشغّله بنفسك. البرنامج القديم مش هيعرف يحدّث نفسه لأنه مش بيفتح من الأصل. مش محتاج تمسح أي حاجة ولا تحذف أي ملف — مفيش بيانات اتلخبطت.

**الراديو زي 3.6.9:** تحويل المحطة لاتصال آمن قبل التشغيل، ولو فشلت بتقول السبب بدل «Reconnecting…».

---

## 3.6.10 — stable

**The app no longer dies on the way in.** One bug kept 3.6.9 from opening at all: the app reads the new release's notes to show them, 3.6.9's notes are 21,931 bytes of Arabic and English, the app cut them at 20,000 bytes, and a byte cut landing in the middle of an Arabic letter panics Rust. That is the "couldn't start" message with updater.rs in nova.log.

The cut is counted in characters now, so the notes can be as long as they like and no letter gets split.

**And no update check can close the app again.** The check runs in a guarded path: anything that goes wrong inside it is written to nova.log, the check counts as failed, and the app keeps running and tries again later. Any failure on a background thread after the island is up is logged and that thread ends instead of taking the app with it; only a failure on the main thread, or before the island opens, still shows on screen.

**If your app is stuck on 3.6.8:** run this installer yourself. The old build cannot update itself because it never gets far enough to open. Nothing needs clearing and nothing on disk was damaged.

**The radio is as in 3.6.9:** the station's redirect is resolved to a secure address before it plays, and a failure names its reason instead of "Reconnecting…".

---

---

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

---

## 3.6.7 — نسخة مستقرة / stable

**المجلدات في الرصيف.** تسحب أيقونة وتحطها على أيقونة تانية وتستنى لحظة — الاتنين بيتحولوا لمجلد في نفس مكان الأيقونة اللي حطيت عليها. المجلد بيفتح شبكة فوق الشريط فيها تطبيقاته، واسمه في الأعلى تقدر تغيّره، وجنب كل تطبيق × يشيله من المجلد (أو تسحبه بره الكارتة على الشريط). ولو سحبت أيقونة على مجلد، التطبيق يدخل جواه.

المجلدات بتتحفظ في إعدادات التطبيق نفسها زي ترتيب المربعات، فبترجع زي ما هي بعد ما تقفل البرنامج وتفتحه تاني. ولو فضّيت مجلد من كل تطبيقاته، بيروح لوحده.

---

## 3.6.7 — stable

**Folders in the dock.** Drag one icon onto another and hold it there for a moment: the two become a folder in the place of the icon you dropped on. The folder opens as a grid over the bar with its apps inside, its name at the top where you can rename it, and a × on each app to take it out (or drag it out onto the bar). Drop an icon on a folder and the app goes inside.

Folders are saved in the app's own settings the same way the tile order is, so they come back after a restart. Empty a folder of every app and it removes itself.

---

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

---

أقدم الإصدارات موجودة على صفحة الإصدارات على GitHub.

---

Older releases are on the GitHub releases page.
