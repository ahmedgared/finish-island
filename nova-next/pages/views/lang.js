// 3.2: the island itself in Arabic, not only the Settings window. Settings › General › Language
// switches prefsLang; this follows it: the page turns right-to-left, and every string of the island
// and the open card is translated, including the ones that arrive later (toasts, empty states).
(() => {
  const AR = {
    // the dock and the header
    'Media': 'الوسائط',
    'Radio': 'الإذاعة',
    'Apps': 'التطبيقات',
    'Shelf': 'الرف',
    'Downloads': 'التنزيلات',
    'Prayer': 'الصلاة',
    'Timer': 'المؤقت',
    'System': 'النظام',
    'Plugins': 'الإضافات',
    'Bluetooth': 'البلوتوث',
    'Idle': 'خامل',
    'Mute': 'كتم',
    'Focus': 'تركيز',
    'Settings': 'الإعدادات',
    'News': 'الأخبار',
    // the media view
    'Nothing playing': 'لا شيء يعمل الآن',
    'Play something in Spotify, YouTube or any player and it shows up here.':
      'شغّل شيئًا من سبوتيفاي أو يوتيوب أو أي مشغّل وسيظهر هنا.',
    'Now Playing': 'يُشغَّل الآن',
    // the apps and shelf views
    'Drop files here': 'أفلت الملفات هنا',
    'Click to open': 'اضغط للفتح',
    'Nothing here yet': 'لا شيء هنا بعد',
    'Open': 'فتح',
    'Remove': 'إزالة',
    'Add': 'إضافة',
    'Clear': 'مسح',
    'Done': 'تم',
    'Edit': 'تعديل',
    'Copy': 'نسخ',
    'Pinned': 'مثبَّت',
    'Show all': 'عرض الكل',
    // downloads
    'No active downloads': 'لا تنزيلات جارية',
    'Download manager is not running': 'مدير التنزيلات لا يعمل',
    'Open Download manager': 'فتح مدير التنزيلات',
    'Download manager needs an update': 'مدير التنزيلات يحتاج تحديثًا',
    'Start it and your downloads will show up here live.': 'شغّله وستظهر تنزيلاتك هنا مباشرة.',
    "This download manager build can't share live progress yet. Install the latest build.":
      'هذه النسخة من مدير التنزيلات لا تشارك التقدم بعد. ثبّت أحدث نسخة.',
    'Downloads from the download manager show up here live, with progress and speed.':
      'تنزيلات مدير التنزيلات تظهر هنا مباشرة، مع التقدم والسرعة.',
    // the timer
    'Pick a time': 'اختر وقتًا',
    'Start': 'ابدأ',
    'Break': 'راحة',
    'Work': 'عمل',
    'Focus time': 'وقت التركيز',
    'Well done!': 'أحسنت!',
    // the system view
    'CPU': 'المعالج',
    'RAM': 'الذاكرة',
    'Memory': 'الذاكرة',
    'Network': 'الشبكة',
    'Brightness': 'السطوع',
    'Clipboard': 'الحافظة',
    'In use': 'قيد الاستخدام',
    'Loading weather…': 'جارٍ تحميل الطقس…',
    // updates and the island's own notices
    'A new version is ready': 'توجد نسخة جديدة جاهزة',
    'You have the latest version': 'لديك أحدث نسخة',
    'Update now': 'حدّث الآن',
    'Restart': 'أعد التشغيل',
    'Quit': 'إغلاق',
    'Muted': 'مكتوم',
    'Water': 'الماء',
    'Dhikr': 'ذكر',
    "Du'a": 'دعاء',
    'Ayah': 'آية',
    'Stations': 'المحطات',
    'Search': 'بحث',
    // the media view's artwork placeholder, and the two lines the apps grid writes as it changes
    'Artwork': 'الغلاف',
    'No apps yet. Use Add to pin your favourites.': 'لا تطبيقات بعد. استخدم إضافة لتثبيت ما تحب.',
    'Drag files onto the island to keep them handy, then drag them out anywhere.':
      'اسحب الملفات إلى الجزيرة لتبقى في متناولك، ثم اسحبها خارجها إلى أي مكان.',
    'Copied text shows up here': 'النص المنسوخ يظهر هنا',
    'Offline': 'غير متصل',
    // the downloads view after Nova was removed, and the Tasks tab
    'Download manager needs an update': 'مدير التنزيلات يحتاج تحديثًا',
    "This build can't share live progress yet. Install the latest build.":
      'هذه النسخة لا تشارك التقدم المباشر بعد. ثبّت أحدث نسخة.',
    'Downloads show up here live, with progress and speed.': 'التنزيلات تظهر هنا مباشرة، مع التقدم والسرعة.',
    'Open download manager': 'افتح مدير التنزيلات',
    'Tasks': 'المهام',
    'All clear': 'كل شيء خلص',
    'Add tasks in the Tasks window': 'أضف مهامك من نافذة المهام',
    'Low': 'منخفضة',
    'Medium': 'متوسطة',
    'High': 'عالية',
    'Urgent': 'عاجلة',
    'Ethernet': 'إيثرنت',
    // 3.3.21: the labels screen readers and tooltips read, and the two plugin names
    'Pomodoro': 'بومودورو',
    'Widgets': 'ودجات',
    'Dynamic Island': 'الجزيرة الديناميكية',
    'Views': 'الأقسام',
    'Prayer times': 'مواقيت الصلاة',
    'Close': 'إغلاق',
    'Volume': 'الصوت',
    'Notifications': 'الإشعارات',
    'Pro': 'برو',
    'Mixer': 'الصوت',
    'Seek': 'تقديم وإرجاع',
    'Previous': 'السابق',
    'Next': 'التالي',
    'Presets': 'المحطات المحفوظة',
    'Quran Radio': 'إذاعة القرآن',
    'Radio volume': 'صوت الإذاعة',
    'Search stations': 'ابحث في المحطات',
    'Search apps': 'ابحث في التطبيقات',
    'Reset timer': 'إعادة ضبط المؤقت',
    'Play or pause': 'تشغيل أو إيقاف مؤقت',
    'Play or stop': 'تشغيل أو إيقاف',
    'Pin': 'تثبيت',
    'Click to copy': 'اضغط للنسخ',
    'Back to the list': 'رجوع للقائمة',
    'Clear clipboard history': 'مسح سجل الحافظة',
    'Drink a glass of water': 'اشرب كوب ماء',
    'Open mini player': 'افتح المشغّل المصغّر',
    'Pop out into a floating mini player': 'أخرجه كمشغّل مصغّر عائم',
    'Focus: work, then a break that starts by itself': 'تركيز: شغل، وبعده استراحة تبدأ لوحدها',
    'Leaves the Shelf on its own': 'يخرج من الرف لوحده',
  };
  // the clock line the app writes as an English date, and the speed units
  const DAYS = { Sun: 'الأحد', Mon: 'الاثنين', Tue: 'الثلاثاء', Wed: 'الأربعاء', Thu: 'الخميس', Fri: 'الجمعة', Sat: 'السبت' };
  const MONTHS = { Jan: 'يناير', Feb: 'فبراير', Mar: 'مارس', Apr: 'أبريل', May: 'مايو', Jun: 'يونيو', Jul: 'يوليو', Aug: 'أغسطس', Sep: 'سبتمبر', Oct: 'أكتوبر', Nov: 'نوفمبر', Dec: 'ديسمبر' };
  const DATE_FULL = /^(Sun|Mon|Tue|Wed|Thu|Fri|Sat)[a-z]*,?\s+([A-Z][a-z]{2})[a-z]*\s+(\d{1,2})$/;
  const DATE_DAY = /^(Sun|Mon|Tue|Wed|Thu|Fri|Sat)\s+(\d{1,2})$/;
  const DATE_DAY_REV = /^(\d{1,2})\s+(Sun|Mon|Tue|Wed|Thu|Fri|Sat)$/;
  const SPEED = /^(\d+(?:\.\d+)?)\s(KB|MB|GB)\/s$/;
  const UNIT = { KB: 'ك.ب', MB: 'م.ب', GB: 'ج.ب' };
  // lines the app writes with a count inside them: matched by pattern, in both directions
  const RULES = [
    [/^(\d+)\/(\d+) · Right-click for a new window$/, (_, a, b) => `${a}/${b} · انقر بالزر الأيمن لنافذة جديدة`],
    [/^Drag to reorder · × to remove$/, () => 'اسحب للترتيب · × للإزالة'],
    [DATE_FULL, (_, wd, mo, day) => `${DAYS[wd]} ${day} ${MONTHS[mo]}`],
    [DATE_DAY, (_, wd, day) => `${DAYS[wd]} ${day}`],
    [DATE_DAY_REV, (_, day, wd) => `${DAYS[wd]} ${day}`],
    [SPEED, (_, n, u) => `${n} ${UNIT[u]}/ث`],
  ];
  const RULES_EN = [
    [/^(\d+)\/(\d+) · انقر بالزر الأيمن لنافذة جديدة$/, (_, a, b) => `${a}/${b} · Right-click for a new window`],
    [/^اسحب للترتيب · × للإزالة$/, () => 'Drag to reorder · × to remove'],
  ];
  const EN = {};
  for (const [en, ar] of Object.entries(AR)) EN[ar] = en;

  let on = false;

  // A clock time inside an RTL line: the bidi algorithm puts a trailing "PM" on the wrong side
  // ("PM 3:42"). Arabic reads the clock on 24 hours, so convert the time in place and isolate it.
  const CLOCK = /(\d{1,2}):(\d{2})\s*(AM|PM)/gi;

  function walk(node, map, isolate) {
    const w = document.createTreeWalker(node, NodeFilter.SHOW_TEXT);
    const hits = [];
    while (w.nextNode()) {
      const t = w.currentNode.nodeValue;
      const key = t.trim();
      if (!key) continue;
      const rules = isolate ? RULES : RULES_EN;
      const hit = rules.find(([re]) => re.test(key));
      if (hit) w.currentNode.nodeValue = key.replace(hit[0], hit[1]);
      else if (map[key] && map[key] !== key) hits.push([w.currentNode, key, map[key]]);
      else if (isolate && CLOCK.test(key)) {
        CLOCK.lastIndex = 0;
        w.currentNode.nodeValue = key.replace(CLOCK, (_, h, mm, ap) => {
          let hh = Number(h) % 12;
          if (/pm/i.test(ap)) hh += 12;
          return `\u2066${String(hh).padStart(2, '0')}:${mm}\u2069`;
        });
      }
      CLOCK.lastIndex = 0;
    }
    for (const [n, from, to] of hits) n.nodeValue = n.nodeValue.replace(from, to);
    // the words that are attributes: labels, tooltips, placeholders
    for (const el of node.querySelectorAll ? node.querySelectorAll('[aria-label],[title],[placeholder],[alt]') : []) {
      for (const attr of ['aria-label', 'title', 'placeholder', 'alt']) {
        const v = el.getAttribute(attr);
        if (v && map[v.trim()]) el.setAttribute(attr, map[v.trim()]);
      }
    }
  }

  function apply() {
    const want = state.features.prefsLang === 'ar';
    if (want === on) return;
    on = want;
    document.documentElement.lang = want ? 'ar' : 'en';
    document.documentElement.dir = want ? 'rtl' : 'ltr';
    walk(document.body, want ? AR : EN, want);
  }

  // strings that arrive after the switch (a toast, an empty state, the downloads list)
  const obs = new MutationObserver(() => {
    if (!on) return;
    obs.disconnect();
    walk(document.body, AR, true);
    observe();
  });
  function observe() {
    obs.observe(document.body, { childList: true, subtree: true, characterData: true });
  }

  apply();
  observe();
  window.addEventListener('island:features', () => {
    apply();
    if (on) {
      obs.disconnect();
      walk(document.body, AR, true);
      observe();
    }
  });
})();
