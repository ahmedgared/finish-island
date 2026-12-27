## 3.6.20 — نسخة مستقرة / stable

**البث مابيتقطعش لما المحطة تقفل.** البرنامج بيفتح المحطة بنفسه وبيسلّم الصوت للصفحة على 127.0.0.1، وكان لما المحطة تقفل الاتصال (وده بيحصل كل شوية في البث المباشر) الصوت بيتقطع والصفحة ترجع تقول «Reconnecting…». دلوقتي لما المحطة تقفل، البرنامج بيفتحها تاني ويكمّل يكتب في نفس الرد، فالرد مابيخلصش والصوت ما بيتقطعش.

**وبقى فيه سطرين في اللوج بيقولوا الحقيقة بالأرقام:** أول بايت وصل للصفحة بعد كام مللي ثانية، وكام بايت وصلوا، وكام مرة المحطة قفلت واتفتحت تاني.

---

## 3.6.20 — stable

**The stream no longer dies when the station closes.** The app fetches the station itself and hands the audio to the page over 127.0.0.1. When the station closed the connection — which a live stream does every so often — the answer ended short of its declared length, the page treated that as a network error and went back to "Reconnecting…". Now a closed station is opened again and its bytes keep going into the same answer, so the response never ends and the audio never stops.

**And two log lines now carry the numbers:** how long the first byte took to reach the page, how many bytes arrived, and how many times the station closed and was reopened.

---

## 3.6.19 — نسخة مستقرة / stable

**السبب الحقيقي أخيرًا: عطل في WebView2 نفسه.** إصدارات WebView2 Runtime من 159.0.4402.72 وطالع ما بتشغّلش بث MP3 مباشر مالوش طول معلن — المشغّل بيقف عند الصفر مهما وصلته بيانات، وده عطل موثّق عند مايكروسوفت، وإصدار جهاز صاحب البرنامج 159.0.4402.78 من المصابين. عشان كده السورة من ملف (له طول) اشتغلت والبث المباشر لأ. دلوقتي البرنامج بيقدّم الستريم للصفحة كأنه ملف طويل جدًا ما بيخلصش، فالمشغّل بيبدأ على طول.

---

## 3.6.19 — stable

**The real cause at last: a bug in WebView2 itself.** WebView2 Runtime 159.0.4402.72 and later never start a live MP3 stream that has no declared length — the player sits at zero however much data arrives. It is a documented Microsoft regression, and the owner's runtime, 159.0.4402.78, is one of the affected ones. That is why a surah file (which has a length) played and the live stream did not. The app now hands the stream to the page as a very long file that simply never finishes, so the player starts at once.

---

## 3.6.18 — نسخة مستقرة / stable

**إصلاح تسليم الستريم للصفحة.** في 3.6.17 البرنامج بقى يجيب صوت المحطة فعلًا — اللوج بيبين المحطات بترد 200 ومئات الكيلوبايت بتوصل، وسورة من ملف اشتغلت — بس البث المباشر ما بدأش: جسم بلا طول وبلا تقطيع (chunked) المشغّل بيضل يخزّنه بدل ما يشغّله. دلوقتي الستريم بيتبعت مقطّعًا بصيغة HTTP القياسية للبث.

---

## 3.6.18 — stable

**The stream handover to the page, fixed.** In 3.6.17 the app really fetched the stations' audio — the log shows stations answering 200 with hundreds of kilobytes arriving, and a surah file playing — but the live stream never started: a body with neither a length nor chunking is one the player keeps buffering instead of playing. The stream is now sent chunked, HTTP's standard framing for a live body.

---

## 3.6.17 — نسخة مستقرة / stable

**الراديو بقى يتشغّل من جوّه البرنامج نفسه.** القائمة الجديدة في 3.6.16 كانت صح والروابط شغالة، بس الصفحة اللي بتشغّل الصوت ما وصلّهاش أي صوت على جهاز صاحب البرنامج: نص المحطات اترفضت من سياسة أمان الصفحة (CSP) قبل ما تبدأ، والباقي وقف على «Reconnecting» من غير ما يوصل بايت واحد. دلوقتي البرنامج نفسه بيجيب الستريم من المحطة ويسلّمه للصفحة على عنوان محلي (127.0.0.1)، فلا سياسة الصفحة ولا شبكة المتصفح المدمج في الطريق. واتضافت مضيفات المحطات الجديدة لسياسة الصفحة كمان، واتنقل القراء من خادم qurango الاحتياطي للأساسي (ما عدا محطتين الأساسي بيرد عليهم بخطأ).

**عشان تتأكد بنفسك:** شغّل أي محطة؛ اللوج (`%APPDATA%\dynamic-nova\nova.log`) بيكتب `[radio] the station answered 200` وبعدها `[radio] playing` لما الصوت يبدأ فعلًا. ولو محطة فشلت، اللوج بيقول السبب برقمه.

---

## 3.6.17 — stable

**The radio now plays through the app itself.** The 3.6.16 list was right and its addresses work, but the page that plays the sound received no audio at all on the owner's machine: half the stations were refused by the page's security policy (CSP) before they could start, and the rest sat on "Reconnecting" without a byte arriving. Now the app fetches the stream from the station itself and hands it to the page over a local address (127.0.0.1), so neither the page policy nor the embedded browser's network path is in the way. The new stations' hosts were also added to the page policy, and the reciters moved from qurango's backup host to its main one (except two the main host answers with an error).

**To check it yourself:** play any station; the log (`%APPDATA%\dynamic-nova\nova.log`) writes `[radio] the station answered 200` and then `[radio] playing` when the sound really starts. If a station fails, the log names the reason with its code.

---

## 3.6.16 — نسخة مستقرة / stable

**قائمة الراديو اتبنت من الأول: إسلامية بس، وكل محطة فيها متجرّبة.** اتحذفت كل المحطات والقراء والشيوخ اللي كانوا موجودين، واتحط مكانهم ٥٩ محطة اتطلبت واحدة واحدة من سيرفرها قبل ما تدخل: رد ٢٠٠، نوع صوت، والصوت وصل فعلًا، والرابط https من أول اتصال لآخره من غير أي تحويل لرابط غير آمن. مفيش أغاني خالص.

**متقسمين أقسام مخصصة ومرتبين:** إذاعات القرآن الكريم (أوّاب مكة والقاهرة والكويت والدوحة، الشارقة، الجزائر، الكويت، فلسطين، صنعاء، ترتيل، وأوّاب زمان)، القرّاء والشيوخ (٢٨ قارئًا بسورهم سورة سورة، وتلاوات متنوعة)، الأذكار والدعاء، الرقية الشرعية، السيرة والقصص، التفسير والحديث، ومحاضرات ودروس.

**ليه إذاعة القاهرة والسعودية ومكة الرسمية مش موجودة بالاسم:** روابطها على radiojar بترد بتحويل من https لرابط http، والصفحة اللي جوّه التطبيق ممنوعة تشغّل غير الآمن، فكانت موجودة في القائمة ومش بتشتغل. البدائل اللي فوق بتشتغل https على طول، ومنها أوّاب مكة والقاهرة.

**عشان تتأكد بنفسك:** شغّل أي محطة، وسطر `[radio] playing vol=… url=…` في `%APPDATA%\dynamic-nova\nova.log` بيقول إن الصوت بدأ فعلًا.

---

## 3.6.16 — stable

**The radio list was rebuilt from scratch: Islamic only, and every station in it was checked.** All the old stations, reciters and sheikhs are gone, replaced by 59 stations each requested from its own server before it went in: 200, an audio content type, audio that actually arrived, and https from the first connection to the last with no redirect off it. No songs at all.

**In dedicated, ordered sections:** Qur'an radio stations (Awwab Makkah, Cairo, Kuwait and Doha, Sharjah, Algeria, Kuwait, Palestine, Sanaa, Tartil, and Awwab Zaman), reciters and sheikhs (28 reciters with their surahs, surah by surah, plus varied recitations), athkar and dua, ruqyah, seera and stories, tafsir and hadith, and lectures.

**Why the official Cairo, Saudi and Makkah Qur'an radios are not here by name:** their radiojar addresses answer https with a redirect to plain http, which the app's page may not play, so they sat in the list and never played. The stations above stay on https the whole way, Awwab Makkah and Cairo among them.

**To check it yourself:** play any station; the `[radio] playing vol=… url=…` line in `%APPDATA%\dynamic-nova\nova.log` says the sound really started.

---

## 3.6.15 — نسخة مستقرة / stable

**الراديو بقى يتصل بالمحطة مرة واحدة بس.** قبل كده، قبل ما الصوت يبدأ، البرنامج كان بيفتح اتصالين زيادة على سيرفر المحطة عشان يتتبع التحويلات ويتأكد من العنوان. المحطات الحالية كلها https من غير تحويل، فالاتصالين دول ما كانوش بيضيفوا حاجة، وكانوا ممكن يخبطوا حد أقصى لعدد المستمعين من نفس العنوان عند السيرفر، فيترفض اتصال الصفحة نفسه اللي المفروض يطلّع الصوت. دلوقتي العنوان الـ https بيروح للتشغيل على طول من غير أي اتصال قبله، والعنوان الـ http بس هو اللي لسه بيتحوّل لنسخته الآمنة.

**عشان تتأكد بنفسك:** في `%APPDATA%\dynamic-nova\nova.log` هتلاقي سطر `[radio] resolve skipped, already https: …` وبعده سطر `[radio] playing vol=… url=…` لو الصوت اشتغل فعلاً.

---

## 3.6.15 — stable

**The radio now connects to a station once, not three times.** Before the sound started, the app used to open two extra connections on the station's server, walking redirects and confirming the address. Every station in the list is https with no redirect off it, so those connections added nothing, and on a server that caps listeners per address they could get the page's own connection - the one meant to make the sound - refused. An https address now goes straight to playback with no request before it; only a plain-http address still walks, to be upgraded to its https edge.

**To check it yourself:** `%APPDATA%\dynamic-nova\nova.log` shows `[radio] resolve skipped, already https: …`, followed by `[radio] playing vol=… url=…` when the sound really starts.

---

## 3.6.14 — نسخة مستقرة / stable

**قائمة المحطات بقت مصرية وعربية، وكل محطة فيها اتجرّبت بنفسها قبل ما تتحط.** المحطات القديمة اللي كانت بترد بتحويل لرابط غير آمن اتشالت، والباقي اتجرّب واحدة واحدة من السيرفر: رد ٢٠٠، النوع صوت، والصوت وصل فعلاً، ومن غير أي تحويل لرابط غير آمن.

**اللي في أول القائمة:** إذاعة القرآن الكريم من القاهرة، نجوم إف إم، راديو هيتس ٨٨.٢، عرب ميكس، راديو ٩٠٩٠، راديو صوتك، إذاعة أوّاب القاهرة، إذاعة مشاري العفاسي، راديو وياك، راديو جوّايا، ونجوم القاهرة. اللي فشل في الاختبار (زي نايل إف إم على سيرفرها الحالي) اتشال ومش موجود.

**والراديو بيفتح على أول محطة في القائمة الجديدة** — المحطة القديمة اللي كانت متسجلة عندك بتتغيّر مرة واحدة مع التحديث، وبعد كده اختيارك هو اللي بيفضل.

**ولو لسه مفيش صوت:** سطر `[radio] playing vol=… url=…` في `%APPDATA%\dynamic-nova\nova.log` بيقول إذا كان البرنامج شغّل فعلاً ولا لأ.

---

## 3.6.14 — stable

**The station list is Egyptian and Arabic now, and every station in it was requested from its own server before it went in.** The old stations that answered with an insecure redirect are gone; the rest were checked one by one: 200, an audio content type, audio that actually arrived, and no redirect that leaves https.

**At the top of the list:** the Quran Radio of Cairo, Nogoum FM, Radio Hits 88.2, Arab Mix, Radio 9090, Radio Sotak, Awwab Cairo, Mishary al-Afasy, Radiowayak, Gowaya and Nogoum Cairo. Whatever failed the check (Nile FM on its current server, for one) is not in the list.

**And the radio opens on the first station of the new list** — the old station saved on your PC is changed once by the update, and after that your own choice stays.

**If there is still no sound:** the `[radio] playing vol=… url=…` line in `%APPDATA%\dynamic-nova\nova.log` says whether the app actually played it.

---

## 3.6.13 — نسخة مستقرة / stable

**أول حاجة في الراديو بقت ملف، مش بث.** سورة الفاتحة بصوت إبراهيم الأخضر، ملف mp3 عادي من سيرفر mp3quran. الملف بيشتغل أو بيفشل في ثانيتين، فبقينا نعرف نفصل بين حاجتين: لو الملف شغال والبث لأ، المشكلة في البث أو الشبكة؛ ولو الملف نفسه مش شغال، المشكلة في صوت البرنامج أو الجهاز، ومهما غيّرنا المحطات مش هتشتغل.

**والبرنامج بقى يقول في اللوج إنه بيشتغل فعلاً.** أول ما الصوت يبدأ، بيتكتب سطر في `nova.log` فيه العنوان ومستوى الصوت: `[radio] playing vol=… url=…`. لو السطر ده موجود وانت مش سامع حاجة، يبقى البرنامج بيشغّل فعلاً والمشكلة في الصوت عندك (الجهاز أو مستوى صوت ويندوز أو خانة البرنامج في الـ volume mixer) — مش في المحطات. ولو السطر مش موجود، سطر الخطأ اللي جنبه بيقول السبب.

**الباقي زي 3.6.12:** المحطات اللي بترد بتحويل لـ http مش موجودة، والخمس محطات بث المباشر اللي اتجرّبت هي اللي بعد الملف.

---

## 3.6.13 — stable

**The first thing in the radio is now a file, not a stream.** Surat al-Fatiha, recited by Ibrahim al-Akhdar: an ordinary mp3 from mp3quran's own server. A file plays or fails in two seconds, which separates the two cases: file plays and streams do not means the streams or the network; the file itself does not play means the app's audio or the device, and no change of station will ever fix that.

**And the app now says in the log when it is really playing.** The moment audio starts, `nova.log` gets the address and the volume: `[radio] playing vol=… url=…`. If that line is there and you hear nothing, the app is playing and the problem is your sound (the device, the Windows level, or the app's slider in the volume mixer) — not the stations. If the line is missing, the error line beside it says why.

**Everything else is as in 3.6.12:** the stations that answer with an http redirect are gone, and the five checked live stations follow the file.

---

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
