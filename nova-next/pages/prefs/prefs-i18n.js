// The Settings window in Arabic (1.8): Settings › General › Language. The page stays as 1.7 wrote
// it, in English; this layer puts the Arabic text over it, right to left, and follows every text
// the page writes later (statuses, the stepper values, the plugin list). English comes back the
// same way, without reloading. Names stay as they are: Nova Island, Ko-fi, InstaPay, GitHub.
(() => {
  const AR = {
    // window and sidebar
    'Finish Island Settings': 'إعدادات Finish Island',
    // 3.3.21: the credits block and the shop/donations lines were the last English left
    'Original project': 'المشروع الأصلي',
    'The original author': 'المؤلف الأصلي',
    'Other apps by the original author': 'تطبيقات تانية للمؤلف الأصلي',
    'Support the original project': 'ادعم المشروع الأصلي',
    'These go to the author of Nova Island, not to this build.': 'دي بتروح لمؤلف Nova Island، مش للنسخة دي.',
    'Based on Nova Island': 'مبني على Nova Island',
    "Plugins, updates and news from the island's team. Nothing is sent from your PC.": 'إضافات وتحديثات وأخبار من فريق الجزيرة. مفيش حاجة بتتبعت من جهازك.',
    'Cards and PayPal': 'الكروت وباي بال',
    'IDM Nova downloads': 'تنزيلات مدير التنزيلات',
    'General': 'عام',
    'Standing': 'الوقوف',
    'Where the island stands': 'الجزيرة بتقف فين',
    'Drag it to a side edge and it stands upright there; drag it back into the screen to bring it down': 'اسحبها على حرف الشمال أو اليمين تقف واقفة هناك، واسحبها راجع لجوه الشاشة تنزل تاني',
    'Top': 'فوق',
    'Left': 'شمال',
    'Right': 'يمين',
    'Island': 'الجزيرة',
    // Widgets (1.8)
    'Widgets': 'الويدجات',
    'Desktop widgets': 'ويدجات سطح المكتب',
    'Show widgets on the desktop': 'إظهار الويدجات على سطح المكتب',
    'Layout': 'الترتيب',
    'Widgets in the layout': 'ويدجات الترتيب',
    'More widgets': 'ويدجات أخرى',
    'Put them back in place': 'إعادتها إلى مكانها',
    'The layout to the top-right corner of the screen': 'يعود الترتيب إلى أعلى يمين الشاشة',
    'Reset places': 'إعادة الأماكن',
    'Click a widget below to put it on your desktop. Drag it there to place it; right-click it for more': 'اضغط على أي ويدجت بالأسفل ليظهر على سطح المكتب، واسحبه هناك لتضعه حيث تريد، وانقر عليه بالزر الأيمن لخيارات أكثر',
    'On your desktop': 'على سطح المكتب',
    'Add': 'إضافة',
    'Update ready': 'التحديث جاهز',
    'A new version of Finish Island is ready to install': 'إصدار جديد من Finish Island جاهز للتثبيت',
    'Update downloaded - press Update now; the app closes and reopens on': 'التحديث اتنزل — اضغط «حدّث الآن»، والتطبيق هيقفل ويفتح على',
    'Update now': 'حدّث الآن',
    'Check for updates': 'البحث عن تحديثات',
    'Check now': 'ابحث الآن',
    'Checking…': 'جارٍ البحث…',
    'Version': 'الإصدار',
    'You have the latest version': 'لديك أحدث إصدار',
    'A new version is ready': 'إصدار جديد جاهز',
    "Couldn't check. Check your internet connection and try again": 'تعذّر البحث. تأكد من اتصالك بالإنترنت وحاول مرة أخرى',
    '3 downloads': '٣ تنزيلات',
    '2h 15m left': 'باقي ٢س ١٥د',
    "Couldn't reach the update server. Check your internet connection and try again": 'مش قادر أوصل لسيرفر التحديث. اتأكد من اتصالك بالإنترنت وحاول تاني',
    'The update server answered with an error': 'سيرفر التحديث رد بخطأ',
    'The download stopped before the whole file arrived, so nothing was installed': 'التنزيل وقف قبل ما الملف يكتمل، فمافيش حاجة اتثبتت',
    'The downloaded file did not match its checksum, so nothing was installed': 'الملف اللي اتنزّل مش مطابق للبصمة بتاعته، فمافيش حاجة اتثبتت',
    'The update file could not be saved on this PC': 'ملف التحديث مش قادر يتحفظ على الجهاز',
    "The update server's manifest could not be read": 'ملف بيانات التحديث على السيرفر مش مقروء',
    'Updating…': 'جارٍ التحديث…',
    'Coming soon': 'قريبًا',
    'Today': 'اليوم',
    'Add a widget': 'أضف ويدجت',
    'Add a ready group': 'أضف مجموعة جاهزة',
    'On desktop': 'على سطح المكتب',
    'Ungroup': 'فك المجموعة',
    'Group': 'مجموعة',
    'Nothing on your desktop yet. Add a widget below': 'لا شيء على سطح المكتب بعد. أضف ويدجت من الأسفل',
    'Every widget to the first clear place from the top-right corner of the screen': 'تعود كل الويدجات إلى أول مكان خالٍ من أعلى يمين الشاشة',
    'Work': 'العمل',
    'Dhikr': 'الذكر',
    'Full board': 'لوحة كاملة',
    'PC': 'الجهاز',
    'Choose a layout or widgets to see them here': 'اختر ترتيبًا أو ويدجات لتظهر هنا',
    'Preview': 'معاينة',
    'Wide': 'عريض',
    'Small': 'صغير',
    'Empty': 'فارغ',
    'No layout': 'بلا ترتيب',
    '1 wide, 2 small': 'عريض واثنان صغيران',
    '1 wide, 4 small': 'عريض وأربعة صغيرة',
    '2 wide, 2 small': 'عريضان واثنان صغيران',
    '2 wide, 4 small': 'عريضان وأربعة صغيرة',
    '4 small': 'أربعة صغيرة',
    '3 wide': 'ثلاثة عريضة',
    'Next prayer': 'الصلاة القادمة',
    'Five prayers': 'الصلوات الخمس',
    "Sun's path": 'مسار الشمس',
    'Day name': 'اسم اليوم',
    'Day and dates': 'اليوم والتاريخان',
    'Month': 'التقويم الشهري',
    "Today's tasks": 'مهام اليوم',
    'Tasbih': 'السبحة',
    'Moon': 'طور القمر',
    'Focus timer': 'مؤقت التركيز',
    'Water bottle': 'زجاجة الماء',
    'PC pulse': 'نبض الجهاز',
    'Themes': 'المظاهر',
    'Companion': 'الرفيق',
    'Prayer & Dhikr': 'الصلاة والذكر',
    'Alerts & Privacy': 'التنبيهات والخصوصية',
    'Connections': 'الاتصالات',
    'Plugins': 'الإضافات',
    'Support': 'الدعم',
    'Facebook': 'فيسبوك',
    'Telegram': 'تيليجرام',
    'opens the island': 'لفتح الجزيرة',
    'No matching settings': 'لا توجد إعدادات مطابقة',
    'Minimize': 'تصغير',
    'Close': 'إغلاق',
    'Pages': 'الصفحات',
    'Search': 'بحث',
    'Changes are saved as you make them': 'التغييرات بتتحفظ أول ما تعملها',
    'Saved': 'تم الحفظ',
    // General
    'Language': 'اللغة',
    'Show island': 'إظهار الجزيرة',
    'Start with Windows': 'التشغيل مع Windows',
    'Managed by Windows for the Store version': 'يتحكم فيه Windows في نسخة المتجر',
    'Open startup apps': 'فتح تطبيقات بدء التشغيل',
    'Orientation': 'الاتجاه',
    'Time format': 'تنسيق الوقت',
    '12-hour': '12 ساعة',
    '24-hour': '24 ساعة',
    'Horizontal': 'أفقي',
    'Vertical': 'رأسي',
    'In the browser': 'في المتصفح',
    'Address bar': 'شريط العنوان',
    'Stay in place': 'البقاء في مكانها',
    'Thin line': 'خط رفيع',
    'Show on the taskbar': 'العرض في شريط المهام',
    'A thin line over the tabs; point at it to open the island': 'خط رفيع فوق علامات التبويب؛ أشِر إليه لتُفتح الجزيرة',
    'Moves into the address bar, from its default place at the top': 'تنتقل إلى شريط العنوان من مكانها المعتاد في الأعلى',
    'Stays where it is; clicks go to the tabs below': 'تبقى في مكانها، وتصل النقرات إلى علامات التبويب أسفلها',
    'Hide in full screen': 'الإخفاء في وضع ملء الشاشة',
    'Show on the taskbar': 'إظهار في شريط المهام',
    'Taskbar strip': 'شريط المهام',
    'Beside the clock': 'جنب الساعة',
    'Beside Start': 'جنب ستارت',
    'Auto-update': 'التحديث التلقائي',
    'Position': 'الموضع',
    'Reset': 'إعادة الضبط',
    'Performance': 'الأداء',
    'Remove blur': 'إزالة التمويه',
    'A solid island; the screen is not captured': 'جزيرة بلون ثابت، ولا تُلتقط الشاشة',
    'Remove animations': 'إزالة الحركات',
    'Freeze glass while closed': 'تثبيت الزجاج أثناء الإغلاق',
    'The glass refreshes only while the island is open': 'لا يتجدد الزجاج إلا والجزيرة مفتوحة',
    'Battery saver': 'توفير البطارية',
    'Turns all three on when the battery runs low': 'يشغّل الخيارات الثلاثة عند انخفاض البطارية',
    'Below': 'أقل من',
    'No battery': 'لا توجد بطارية',
    'Location': 'الموقع',
    'City': 'المدينة',
    'Auto': 'تلقائي',
    'Use auto': 'استخدام التلقائي',
    'Search for a city': 'ابحث عن مدينة',
    'Searching…': 'جارٍ البحث…',
    'Search failed. Check your connection.': 'تعذّر البحث. تحقق من اتصالك.',
    'No results': 'لا توجد نتائج',
    // Island
    'Tabs': 'علامات التبويب',
    'Media': 'الوسائط',
    'Apps': 'التطبيقات',
    'Shelf': 'الرف',
    'Prayer': 'الصلاة',
    'Timer': 'المؤقت',
    'System': 'النظام',
    'Keep at least one tab': 'أبقِ علامة تبويب واحدة على الأقل',
    'Collapsed': 'وهي مغلقة',
    'Clock & weather': 'الساعة والطقس',
    'CPU & memory': 'المعالج والذاكرة',
    'Next prayer': 'الصلاة التالية',
    'Adhan sound': 'صوت الأذان',
    'Coming soon': 'قريبًا',
    'Plays with the prayer alert, which lasts as long as the adhan': 'يُرفع مع تنبيه الصلاة، ويبقى التنبيه حتى ينتهي الأذان',
    'Adhan': 'الأذان',
    'Fajr adhan': 'أذان الفجر',
    'Same as the adhan': 'مثل الأذان',
    'No file yet': 'لا يوجد ملف بعد',
    'Play': 'تشغيل',
    'Stop': 'إيقاف',
    'Choose file': 'اختيار ملف',
    'Default': 'الافتراضي',
    // (3.3.13) the muezzin list
    'Muezzin': 'المؤذن',
    "Finish Island's own": 'أذان Finish Island',
    'Your own file': 'ملفك الخاص',
    'No muezzin': 'بدون مؤذن',
    'Fetching…': 'جارٍ التنزيل…',
    "Couldn't fetch it. Check your internet connection and try again": 'تعذّر التنزيل. تأكد من اتصالك بالإنترنت وحاول مرة أخرى',
    "The download didn't match. Try again": 'الملف المنزّل غير مطابق للمصدر. حاول مرة أخرى',
    'Adhan recordings': 'تسجيلات الأذان',
    'Source': 'المصدر',
    'The adhan voices in Prayer & Dhikr are licensed recordings from Wikimedia Commons, each under the licence named beside it. They are not bundled: the one you pick is fetched once and kept on your device.': 'أصوات الأذان في الصلاة والأذكار تسجيلات مرخّصة من ويكيميديا كومنز، وكل واحد منها تحت الترخيص المكتوب بجانبه. مش مرفقة مع التطبيق: اللي تختاره بيتنزّل مرة واحدة ويفضل على جهازك.',
    'Internet speed': 'سرعة الإنترنت',
    'Slow internet': 'بطء الإنترنت',
    'When the ping stays over 200 ms for a minute': 'عندما يزيد زمن الاستجابة على 200 ملّي ثانية لمدة دقيقة',
    'Now playing': 'قيد التشغيل',
    'Show media': 'إظهار الوسائط',
    'Title': 'العنوان',
    'New track card': 'بطاقة المقطع الجديد',
    'Open on click only': 'الفتح بالضغط بس',
    'The island no longer opens when the mouse passes over it; a click still opens it': 'الجزيرة ما تتفتحش لما الماوس يعدي عليها، والضغط عليها بيفتحها زي ما هو',
    'Pro': 'برو',
    'Tools': 'أدوات',
    'Licence and source': 'الترخيص والمصدر',
    'Published and developed by Ahmed Rabie, built on Nova Island.': 'الناشر والمطوّر: أحمد رابي. مبني على Nova Island.',
    'The base is Nova Island, with its own copyright and licence. The additions and modifications are (c) 2026 Ahmed Rabie.': 'الأساس هو Nova Island، وحقوقه ورخصته بتاعته. الإضافات والتعديلات © 2026 أحمد رابي.',
    'Finish Island is built on Nova Island': 'Finish Island مبني على Nova Island',
    'GNU General Public License v3. The original copyright notices stay in the source.': 'رخصة GNU العامة الإصدار الثالث. حقوق النشر الأصلية محفوظة في الكود.',
    'Admin': 'إدارة',
    'Show the source name in the interface': 'إظهار اسم المصدر في الواجهة',
    'Off hides the source name and its link everywhere except this screen': 'لو قفلتها، اسم المصدر ولينكه بيختفوا من كل مكان إلا الشاشة دي',
    'Stay over fullscreen apps': 'يفضل فوق التطبيقات بملء الشاشة',
    'Games and videos: the island stays on top in its small form. Notifications still show; the panel does not open there': 'الألعاب والفيديوهات: الجزيرة تفضل فوق في شكلها الصغير. الإشعارات بتظهر، لكن البانل ما بيتفتحش وهي فوقهم',
    'Open apps first': 'التطبيقات المفتوحة أولًا',
    'Apps with a window open come first in the Apps tab': 'تظهر التطبيقات التي لها نافذة مفتوحة أولًا في تبويب التطبيقات',
    // Themes
    'Give the island a new look. Every theme is free, and none of them makes the island heavier; solid themes are even lighter.': 'امنح الجزيرة مظهرًا جديدًا. جميع المظاهر مجانية، ولا يزيد أيٌّ منها من استهلاك الجزيرة، والمظاهر ذات اللون الثابت أخف.',
    'Theme': 'المظهر',
    'Lighter': 'أخف',
    'Original': 'الأصلي',
    'Liquid glass': 'زجاج سائل',
    'Bakka': 'بكّة',
    'Deep green and gold': 'أخضر داكن وذهبي',
    'Outline': 'الإطار',
    'Glass with a clean line': 'زجاج بخط واضح',
    'Midnight': 'منتصف الليل',
    'Pure black': 'أسود خالص',
    'Forest': 'الغابة',
    'Pine green': 'أخضر الصنوبر',
    'Snow': 'الثلج',
    'Winter glass': 'زجاج شتوي',
    'Cat': 'القطة',
    'Little ears, paws for eyes': 'أذنان صغيرتان، وعينان كالمخالب',
    'Galaxy': 'المجرة',
    'Violet sky and stars': 'سماء بنفسجية ونجوم',
    'Aurora': 'الشفق القطبي',
    'Northern lights': 'أضواء الشمال',
    'Ocean': 'المحيط',
    'Deep blue waves': 'أمواج زرقاء عميقة',
    'Nody': 'نودي',
    'Sakura pink, flowers for eyes': 'وردي الساكورا، وعينان كالزهور',
    'Lava': 'الحمم',
    'Glowing embers': 'جمر متوهج',
    'Retro': 'كلاسيكي',
    'Pixel green': 'أخضر البكسل',
    'Madar': 'مدار',
    'Graphite': 'الجرافيت',
    'Light grey, iOS blue': 'رمادي فاتح وأزرق iOS',
    'Porcelain': 'البورسلين',
    'Warm paper, brass': 'ورق دافئ ونحاس',
    'Ink': 'الحبر',
    'Deep navy, square corners': 'كحلي داكن وزوايا قائمة',
    'Nile': 'نايل',
    'Deep teal and gold': 'تركوازي داكن وذهبي',
    'Papyrus': 'بردية',
    'Warm paper and sepia': 'ورق دافئ وبُنّي داكن',
    'Qamar': 'قمر',
    'Moonlit indigo glass': 'زجاج نيلي في ضوء القمر',
    'Turquoise': 'تركواز',
    'Dark teal and bright aqua': 'أزرق مخضر داكن وفيروزي ساطع',
    'Onyx': 'أونيكس',
    'Black and copper': 'أسود ونحاسي',
    'Ember': 'الجمر',
    'Warm dark, amber': 'داكن دافئ وكهرمان',
    'Mint': 'النعناع',
    'Deep teal, green': 'أزرق مخضر داكن وأخضر',
    'Liquid Glass': 'زجاج سائل',
    'Clear glass over your desktop': 'زجاج شفاف يُظهر سطح مكتبك',
    'Graphite and mint': 'رمادي فحمي ولمسة نعناعية',
    'Sand': 'رمال',
    'Desert dusk, terracotta': 'غروب صحراوي وطيني',
    'Hibiscus': 'كركديه',
    'Deep red, rose accent': 'أحمر غامق ولمسة وردية',
    'Royal': 'ملكي',
    'Purple and gold': 'بنفسجي وذهبي',
    'Matcha': 'ماتشا',
    'Pale sage, deep green': 'أخضر مريمي فاتح وأخضر غامق',
    'Neon': 'نيون',
    'Black and lime, sharp corners': 'أسود وليموني وزوايا حادة',
    'Steel': 'ستيل',
    'Blue grey, silver line': 'رمادي مزرق وخط فضي',
    'Liquid': 'زجاج الجزيرة',
    'The island glass itself': 'زجاج الجزيرة نفسه',
    'Electric': 'كهربائي',
    'Chrome': 'كروم',
    'Blackhole': 'الثقب الأسود',
    'Neon Flow': 'نيون متحرك',
    'Flares': 'توهجات',
    'Balls': 'كرات ضوئية',
    'Animated with the song': 'يتحرك مع الأغنية',
    'Madina': 'المدينة',
    'Fajr': 'الفجر',
    'Sahra': 'صحراء',
    'Zamrud': 'زمرد',
    'Qahwa': 'قهوة',
    'Layl': 'ليل',
    'Ward': 'ورد',
    // Companion
    'Eyes': 'العينان',
    'At the adhan': 'عند الأذان',
    'Focus sessions': 'جلسات التركيز',
    'Celebrations': 'الاحتفالات',
    'Moments': 'لحظات',
    'Morning brief': 'موجز الصباح',
    'Welcome back': 'الترحيب بالعودة',
    'Break reminders': 'تذكير بالاستراحة',
    'Network': 'الشبكة',
    'Smart clipboard': 'الحافظة الذكية',
    'Links, colors, math': 'الروابط والألوان والعمليات الحسابية',
    'Water': 'الماء',
    'Water reminder': 'تذكير بشرب الماء',
    'Every': 'كل',
    'Daily goal': 'الهدف اليومي',
    'Less': 'أقل',
    'More': 'أكثر',
    // Prayer & Dhikr
    'Prayer alerts': 'تنبيهات الصلاة',
    'Hanafi Asr': 'العصر على المذهب الحنفي',
    'Hijri date': 'التاريخ الهجري',
    'Match local moon sighting': 'وفق رؤية الهلال المحلية',
    'One day less': 'يوم أقل',
    'One day more': 'يوم أكثر',
    'None': 'بلا تعديل',
    "Dhikr, du'a & Qur'an": 'الذكر والدعاء والقرآن',
    'Show reminders': 'إظهار التذكيرات',
    'On screen for': 'مدة الظهور',
    "Qur'an verses": 'آيات من القرآن',
    'Dhikr': 'الذكر',
    "Du'a": 'الدعاء',
    'Quiet hours': 'ساعات الهدوء',
    'From': 'من',
    'To': 'إلى',
    'Earlier': 'أبكر',
    'Later': 'أبعد',
    'Show one now': 'اعرض واحدًا الآن',
    // Alerts & Privacy
    'Alerts': 'التنبيهات',
    'Volume': 'مستوى الصوت',
    'Brightness': 'السطوع',
    'Battery': 'البطارية',
    'Keyboard language': 'لغة لوحة المفاتيح',
    'Caps Lock': 'Caps Lock',
    'News': 'الأخبار',
    'Plugins, updates and news from the island\'s team. Nothing is sent from your PC.': 'إضافات وتحديثات وأخبار من فريق الجزيرة. لا يُرسل أي شيء من جهازك.',
    'App notifications on the island': 'إشعارات التطبيقات على الجزيرة',
    "WhatsApp, Telegram and other apps. Turn off Windows' own banners to see each one once": 'واتساب وتيليجرام وغيرهما. أوقف لافتات Windows لترى كل إشعار مرة واحدة',
    'Screenshots': 'لقطات الشاشة',
    'Save screenshots to Shelf': 'حفظ لقطات الشاشة على الرف',
    'The file stays where it was saved': 'يبقى الملف حيث حُفظ',
    'Keep on Shelf': 'البقاء على الرف',
    'Privacy': 'الخصوصية',
    'Mic & camera dots': 'نقاط الميكروفون والكاميرا',
    'Clipboard history': 'سجل الحافظة',
    'Kept in memory only': 'يُحفظ في الذاكرة فقط',
    'Kept in memory only; clips you pin are saved on this PC': 'يُحفظ في الذاكرة فقط، وما تثبّته يُحفظ على هذا الجهاز',
    // Connections
    'Calendar': 'التقويم',
    'Upcoming meetings': 'الاجتماعات القادمة',
    'Save': 'حفظ',
    'Status': 'الحالة',
    'Not linked': 'غير مرتبط',
    'Linked · nothing in the next 24 h': 'مرتبط · لا شيء خلال 24 ساعة القادمة',
    'Use an https:// or webcal:// link': 'استخدم رابطًا يبدأ بـ https:// أو webcal://',
    'Connecting…': 'جارٍ الاتصال…',
    'How to get the link': 'كيف تحصل على الرابط',
    'Google:': 'Google:',
    'Settings › your calendar › Secret address in iCal format': 'الإعدادات › تقويمك › العنوان السري بتنسيق iCal',
    'Outlook:': 'Outlook:',
    'Settings › Calendar › Shared calendars › Publish (ICS)': 'الإعدادات › التقويم › التقويمات المشتركة › النشر (ICS)',
    'iCal link (https://… .ics)': 'رابط iCal (https://… .ics)',
    'Downloads': 'التنزيلات',
    'Browser downloads': 'تنزيلات المتصفح',
    'Chrome, Edge, Firefox and others': 'Chrome وEdge وFirefox وغيرها',
    'Download alerts': 'تنبيهات التنزيل',
    'Download folders': 'مجلدات التنزيل',
    'Where your browser saves files': 'حيث يحفظ متصفحك الملفات',
    'Windows Downloads': 'مجلد التنزيلات في Windows',
    'Remove folder': 'إزالة المجلد',
    'Add folder': 'إضافة مجلد',
    'Troubleshooting': 'استكشاف الأخطاء',
    'System helper': 'مساعد النظام',
    'Running': 'يعمل',
    'Starting…': 'جارٍ التشغيل…',
    'Stopped': 'متوقف',
    'Allow Finish Island in your antivirus, then restart it': 'اسمح لـ Finish Island في برنامج الحماية، ثم أعد تشغيله',
    'Error log': 'سجل الأخطاء',
    'Open': 'فتح',
    'Copy report': 'نسخ التقرير',
    'Report copied': 'نُسخ التقرير',
    'All settings': 'جميع الإعدادات',
    'Reset to defaults': 'استعادة الإعدادات الافتراضية',
    'Done': 'تم',
    'Show': 'إظهار',
    // Plugins
    'Extra features you add only if you want them. Every plugin is checked before it installs.': 'ميزات إضافية تضيفها إن شئت. تُفحص كل إضافة قبل تثبيتها.',
    'All': 'الكل',
    'Installed': 'المثبتة',
    'Loading…': 'جارٍ التحميل…',
    'Install from a file…': 'التثبيت من ملف…',
    // (3.3.102) a plugin is one .nvp file; a zip package is not one this build can install
    'Install from a file… (.nvp)': 'التثبيت من ملف بلاجن (.nvp)…',
    'No plugins installed yet': 'لم تُثبَّت أي إضافة بعد',
    "Can't reach the plugin list. Check your connection.": 'تعذّر الوصول إلى قائمة الإضافات. تحقق من اتصالك.',
    'Installing…': 'جارٍ التثبيت…',
    'Install': 'تثبيت',
    'Remove': 'إزالة',
    'On': 'مفعّلة',
    'Install failed': 'تعذّر التثبيت',
    'Removed': 'أُزيلت',
    // the built-in Quran Radio plugin (its manifest is in English)
    'Quran Radio': 'إذاعة القرآن الكريم',
    "Live Qur'an radio on the island: Cairo, Saudi and 170+ reciters": 'إذاعة القرآن الكريم مباشرةً على الجزيرة: القاهرة والسعودية وأكثر من 170 قارئًا',
    "Qur'an radio: Cairo, Saudi and 140+ reciters, live or surah by surah": 'إذاعة القرآن الكريم: القاهرة والسعودية وأكثر من 140 قارئًا، بثًّا مباشرًا أو سورةً سورة',
    // the built-in Tasks plugin (1.8.3)
    'Tasks': 'المهام',
    'A to-do list on the island: due times, reminders and priority tags': 'قائمة مهام على الجزيرة: مواعيد وتذكيرات ووسوم للأولوية',
    'Station': 'المحطة',
    'Pause at prayer time': 'الإيقاف وقت الصلاة',
    'Stops the radio when the prayer comes in': 'تتوقف الإذاعة عند دخول وقت الصلاة',
    // Support
    'Finish Island is free, with no ads, and always will be. If it makes your day a little better:': 'Finish Island مجاني وبلا إعلانات، وسيبقى كذلك دائمًا. إن جعل يومك أجمل قليلًا:',
    'Buy us a coffee': 'اشترِ لنا قهوة',
    'Ko-fi · cards and PayPal': 'Ko-fi · البطاقات وPayPal',
    'From Egypt': 'من مصر',
    'Star on GitHub': 'نجمة على GitHub',
    '⭐ Star': '⭐ نجمة',
    'Beautiful QR codes, in seconds. Links, PDFs, Wi-Fi, contacts and more.': 'رموز QR جميلة في ثوانٍ: روابط وملفات PDF وشبكات Wi-Fi وجهات اتصال والمزيد.',
    'Free': 'مجاني',
    'Open source': 'مفتوح المصدر',
    'Download': 'تنزيل',
    'More apps are on the way.': 'المزيد من التطبيقات قادم.',
    // 3.3.4: the rest of the Settings pages in Arabic (Customise labels, Faith, Connections,
    // the support and credits pages, and the theme gallery's newer names)
    'The closed pill': 'القرص المغلق',
    'Colour': 'اللون',
    'Opacity': 'الشفافية',
    'Corner radius': 'استدارة الزوايا',
    'Height': 'الارتفاع',
    'The open card': 'البطاقة المفتوحة',
    'Thumb colour': 'لون المؤشر',
    'Text size': 'حجم النص',
    'Artwork': 'الغلاف',
    'Size': 'الحجم',
    'Progress bar': 'شريط التقدم',
    'Thickness': 'السماكة',
    'Text': 'النص',
    'Accent': 'لون التمييز',
    'Buttons': 'الأزرار',
    'Place on the screen': 'المكان على الشاشة',
    'Move sideways': 'تحريك أفقي',
    'Move down': 'تحريك لأسفل',
    "Back to the theme's own look": 'العودة إلى شكل المظهر الأصلي',
    // 3.3.5: the card's shape (Settings › Themes › Card shape, and the island's own picker)
    'Card shape': 'شكل البطاقة',
    'The open card, nine ways. Each one keeps Arabic, your theme, the glass and everything on the Island page; switching is instant and nothing else changes.':
      'البطاقة المفتوحة بتسعة أشكال. كل شكل يحتفظ بالعربية والمظهر والزجاج وكل ما في صفحة الجزيرة؛ والتبديل فوري ولا يتغير شيء آخر.',
    'Classic': 'الكلاسيكية',
    'The card as it has always been': 'البطاقة كما كانت دائمًا',
    'Side rail': 'الشريط الجانبي',
    'A vertical icon rail down the side instead of a tab row': 'شريط أيقونات رأسي على الجانب بدل صف التبويبات',
    'Artwork card': 'الغلاف هو البطاقة',
    'The artwork fills the card and the controls float on it': 'الغلاف يملأ البطاقة والتحكم يطفو فوقه',
    'Narrow panel': 'اللوحة الضيقة',
    'A portrait panel: artwork on top, controls under it': 'لوحة طولية: الغلاف أعلى والتحكم أسفله',
    'Capsule': 'جزيرة تتمدد',
    'One capsule: the pill and the open card are the same shape': 'كبسولة واحدة: القرص والبطاقة المفتوحة الشكل نفسه',
    'Split card': 'بطاقة مقسومة',
    'A hairline cuts the card in two: information, then controls': 'خط رفيع يقسم البطاقة: المعلومة ثم التحكم',
    'Bottom dock': 'دوك سفلي',
    "A dock of icons along the card's bottom edge, the way the Mac's dock sits": 'صف أيقونات في دوك على حرف البطاقة السفلي، زي دوك الماك',
    'Card stack': 'كومة بطاقات',
    'Two cards peek above the open one': 'بطاقتان تظهران خلف البطاقة المفتوحة',
    'Quiet readout': 'قراءة هادئة',
    'Text-only tabs, hairlines, nothing filled in': 'تبويبات نصية وخطوط رفيعة وبلا تعبئة',
    'Your companion': 'رفيقك',
    'Calculation method': 'طريقة الحساب',
    'Auto follows the country': 'تلقائي حسب البلد',
    'Egypt': 'مصر',
    'Umm al-Qura': 'أم القرى',
    'MWL': 'رابطة العالم الإسلامي',
    'Hijri calendar': 'التقويم الهجري',
    'Umm al-Qura, or the tabular reckoning': 'أم القرى أو الحساب الفلكي',
    'Tabular': 'فلكي',
    'Hadith of the day': 'حديث اليوم',
    'One short hadith on the island, once a day': 'حديث قصير على الجزيرة مرة كل يوم',
    "Qur'an reading (wird)": 'ورد القرآن',
    'Pages a day, with the week so far': 'صفحات في اليوم مع حصيلة الأسبوع',
    'Finish Island is free, with no ads, and always will be.': 'Finish Island مجاني، بلا إعلانات، وسيبقى كذلك.',
    'Star this build on GitHub': 'ضع نجمة لهذا الإصدار على GitHub',
    'Free, and it helps others find it': 'مجانًا، ويساعد غيرك على إيجاده',
    'Credits': 'الحقوق والمصادر',
    'Source of this build': 'شيفرة هذا الإصدار',
    // (3.3.15) Credits: one line about the original, the licences, and this build's own sources
    'Licences': 'التراخيص',
    'The copyright notices and licence texts ship in LICENSES': 'إشعارات حقوق النشر ونصوص التراخيص بتتبعت مع التطبيق في ملف LICENSES',
    'This build': 'هذا الإصدار',
    'This build is a modified version of Nova Island, used and redistributed under the GNU General Public License v3. The full copyright notices and licence texts are in LICENSES.': 'هذا الإصدار نسخة معدّلة من Nova Island، تُستخدم وتُعاد توزيعها بموجب رخصة GNU General Public License v3. إشعارات حقوق النشر ونصوص التراخيص كاملة في ملف LICENSES.',
    'Download manager': 'مدير التنزيلات',
  };
  // Arabic counts: one, two, 3 to 10, 11 and up
  const count = (n, [one, two, few, many]) => {
    n = Number(n);
    if (n === 1) return one;
    if (n === 2) return two;
    return `${n} ${n % 100 >= 3 && n % 100 <= 10 ? few : many}`;
  };
  // texts the page builds with numbers or names in them
  const PATTERNS = [
    [/^Place (\d+)$/, (m) => `المكان ${m[1]}`],
    [/^(\d+) glasses$/, (m) => count(m[1], ['كوب واحد', 'كوبان', 'أكواب', 'كوبًا'])],
    [/^(\d+) min$/, (m) => count(m[1], ['دقيقة واحدة', 'دقيقتان', 'دقائق', 'دقيقة'])],
    [/^(\d+) h$/, (m) => count(m[1], ['ساعة واحدة', 'ساعتان', 'ساعات', 'ساعة'])],
    [/^(\d+) s$/, (m) => count(m[1], ['ثانية واحدة', 'ثانيتان', 'ثوانٍ', 'ثانية'])],
    [/^⬇ ([\d,]+) installs · (.+)$/, (m) => `⬇ ${m[1]} تثبيت · ${m[2]}`],
    [/^([+−])(\d+) days?$/, (m) => `${m[1]}${m[2]} ${m[2] === '1' ? 'يوم' : 'أيام'}`],
    [/^Version (.+)$/, (m) => `الإصدار ${m[1]}`],
    [/^On now · battery (\d+)%$/, (m) => `مفعّل الآن · البطارية ${m[1]}%`],
    [/^Auto · (.+)$/, (m) => `تلقائي · ${m[1]}`],
    [/^Linked · next: (.+)$/, (m) => `مرتبط · التالي: ${m[1]}`],
    [/^Can't read it \((.+)\)$/, (m) => `تعذّرت قراءته (${m[1]})`],
    [/^(.+) theme$/, (m) => `مظهر ${AR[m[1]] || m[1]}`],
    [/^(.+) installed$/, (m) => `ثُبّتت ${m[1]}`],
    [/^⬇ ([\d,]+) installs$/, (m) => `⬇ ${m[1]} تثبيت`],
  ];
  const ATTRS = ['placeholder', 'title', 'aria-label'];
  const tidy = (t) => t.replace(/\s+/g, ' ').trim();
  const arabic = (en) => {
    const key = tidy(en);
    if (!key) return null;
    if (AR[key] != null) return AR[key];
    for (const [re, fn] of PATTERNS) {
      const m = key.match(re);
      if (m) return fn(m);
    }
    return null;
  };

  let lang = 'en';
  const done = new Set(); // Arabic we wrote ourselves, so the observer leaves it alone
  // a text node keeps its English, so English can come back
  function textNode(n) {
    const now = n.nodeValue;
    if (lang === 'ar') {
      if (done.has(now)) return;
      const ar = arabic(now);
      if (ar == null) return;
      n.__en = now;
      const lead = now.match(/^\s*/)[0];
      const trail = now.match(/\s*$/)[0];
      const value = lead + ar + trail;
      done.add(value);
      n.nodeValue = value;
    } else if (n.__en != null) {
      if (done.has(now)) n.nodeValue = n.__en;
      n.__en = null;
    }
  }
  function element(el) {
    for (const a of ATTRS) {
      const v = el.getAttribute(a);
      if (v == null) continue;
      const keep = `data-en-${a}`;
      if (lang === 'ar') {
        if (done.has(v)) continue;
        const ar = arabic(v);
        if (ar == null) continue;
        el.setAttribute(keep, v);
        done.add(ar);
        el.setAttribute(a, ar);
      } else if (el.hasAttribute(keep)) {
        el.setAttribute(a, el.getAttribute(keep));
        el.removeAttribute(keep);
      }
    }
  }
  function walk(root) {
    if (root.nodeType === Node.TEXT_NODE) return textNode(root);
    if (root.nodeType !== Node.ELEMENT_NODE) return;
    if (root.closest?.('[data-no-i18n], script, style')) return;
    element(root);
    const it = document.createTreeWalker(root, NodeFilter.SHOW_ELEMENT | NodeFilter.SHOW_TEXT, {
      acceptNode: (n) => (n.parentElement?.closest('[data-no-i18n], script, style') ? NodeFilter.FILTER_REJECT : NodeFilter.FILTER_ACCEPT),
    });
    for (let n = it.nextNode(); n; n = it.nextNode()) {
      if (n.nodeType === Node.TEXT_NODE) textNode(n);
      else element(n);
    }
  }

  function apply(next) {
    lang = next === 'ar' ? 'ar' : 'en';
    document.documentElement.lang = lang;
    document.documentElement.dir = lang === 'ar' ? 'rtl' : 'ltr';
    document.documentElement.classList.toggle('lang-ar', lang === 'ar');
    walk(document.body);
    const t = arabic(document.title.__en || document.title);
    if (lang === 'ar' && t) { document.title.__en = document.title; document.title = t; }
    for (const b of document.querySelectorAll('[data-lang]')) b.setAttribute('aria-checked', String(b.dataset.lang === lang));
    document.documentElement.classList.remove('i18n-wait'); // i18n-early.js kept it hidden till now
  }

  // what the page writes later
  new MutationObserver((list) => {
    if (lang !== 'ar') return;
    for (const m of list) {
      if (m.type === 'characterData') textNode(m.target);
      else if (m.type === 'attributes') element(m.target);
      else m.addedNodes.forEach(walk);
    }
  }).observe(document.body, { subtree: true, childList: true, characterData: true, attributes: true, attributeFilter: ATTRS });

  for (const b of document.querySelectorAll('[data-lang]')) {
    b.addEventListener('click', () => {
      apply(b.dataset.lang);
      window.prefs.setFeatures({ prefsLang: b.dataset.lang });
    });
  }
  window.prefs.onFeatures((f) => { if (f && f.prefsLang && f.prefsLang !== lang) apply(f.prefsLang); });
  // (1.8.4) the app puts the language in the address (?lang=ar): applied now, before the first
  // paint, so Arabic never shows English first; the saved setting still has the last word
  if (new URLSearchParams(location.search).get('lang') === 'ar') apply('ar');
  window.prefs.features().then((f) => { if ((f?.prefsLang || 'en') !== lang) apply(f?.prefsLang); });
})();
