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
