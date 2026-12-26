## 3.6.12 — نسخة مستقرة / stable

**الراديو بقى يشتغل من مصادر اتجرّبت واحدة واحدة.** المحطتين اللي كانوا بيردّوا بتحويل من https لـ http اتشالوا من القائمة خالص، لأن الصفحة اللي جوّه التطبيق مش مسموح لها تشغّل غير الآمن. وبقت القائمة تبدأ بخمس محطات بث مباشر متواصلة، كل واحدة منهم اتطلب من السيرفر بنفسه: رد ٢٠٠، والنوع صوت، والصوت فعلاً وصل، ومن غير أي تحويل.

**وبلجن الراديو بقى يتحمّل صح.** نسخته كانت بتتحفظ بصيغة مختلفة عن الأصل، فبصمة الملف ما كانتش بتطابق، فكان بيتشال ويتثبت من الأول كل مرة البرنامج يفتح. دلوقتي الملف بيتكتب زي ما هو بالظبط، والبصمة بتطابق. ولو أي بلجن فشل في الفحص، الجزيرة بتطلّع رسالة تقول كده بدل ما يختفي في صمت، والسطر بيتكتب في `nova.log`.

**لو محطة لسه مش بتشتغل:** السطور اللي بتبدأ بـ `[radio]` في `%APPDATA%\dynamic-nova\nova.log` بتقول السبب.

---

## 3.6.12 — stable

**The radio now plays from sources that were checked one by one.** The two stations that answered with an https-to-http redirect are gone from the list: the page inside the app may not play plain http at all. The list now opens with five continuous live stations, each one requested from its own server before it was added: 200, an audio content type, audio that actually arrived, and no redirect.

**And the radio plugin loads cleanly now.** Its saved copy used to be rewritten in a different form from the original, so the file's fingerprint no longer matched, and it was dropped and reinstalled on every launch. The file is written exactly as it ships now, so the fingerprint matches. If any plugin fails its check, the island says so instead of it disappearing quietly, and the line is in `nova.log`.

**If a station still will not play:** the lines starting with `[radio]` in `%APPDATA%\dynamic-nova\nova.log` say why.

---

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
