## 3.6.24 — نسخة مستقرة / stable

**إذاعات القرآن اللي بتبعت AAC — زي الشارقة والكويت — بقى ليها فاكّ ترميز.** البرنامج كان فيه فاكّ MP3 بس، والمحطتين دول مستحيل يشتغلوا بغيره، وكان هيظهر خطأ «مش قادر أفك ترميز الصوت». دلوقتي بيتفكوا ويتشغلوا.

**ولو محطة ما ردتش، الشاشة بتقول السبب بالعربي**، واللوج فيه سطر `[radio]` لكل خطوة.

---

## 3.6.24 — stable

**The stations that answer with AAC - Sharjah and Kuwait - have a decoder now.** The build carried an MP3 decoder only, and those two could never have played with it: the screen would have shown "cannot decode the audio". They decode and play now.

**If a station does not answer, the screen says why in Arabic**, and the log carries a `[radio]` line for each step.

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
