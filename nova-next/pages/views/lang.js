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
    'IDM Nova is not running': 'مدير التنزيلات لا يعمل',
    'Open IDM Nova': 'فتح مدير التنزيلات',
    'IDM Nova needs an update': 'مدير التنزيلات يحتاج تحديثًا',
    'Start it and your downloads will show up here live.': 'شغّله وستظهر تنزيلاتك هنا مباشرة.',
    "This IDM Nova build can't share live progress yet. Install the latest build.":
      'هذه النسخة من مدير التنزيلات لا تشارك التقدم بعد. ثبّت أحدث نسخة.',
    'Downloads from IDM Nova show up here live, with progress and speed.':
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
  };
  const EN = {};
  for (const [en, ar] of Object.entries(AR)) EN[ar] = en;

  let on = false;

  function walk(node, map) {
    const w = document.createTreeWalker(node, NodeFilter.SHOW_TEXT);
    const hits = [];
    while (w.nextNode()) {
      const t = w.currentNode.nodeValue;
      const key = t.trim();
      if (key && map[key] && map[key] !== key) hits.push([w.currentNode, key, map[key]]);
    }
    for (const [n, from, to] of hits) n.nodeValue = n.nodeValue.replace(from, to);
    // the words that are attributes: labels, tooltips, placeholders
    for (const el of node.querySelectorAll ? node.querySelectorAll('[aria-label],[title],[placeholder]') : []) {
      for (const attr of ['aria-label', 'title', 'placeholder']) {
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
    walk(document.body, want ? AR : EN);
  }

  // strings that arrive after the switch (a toast, an empty state, the downloads list)
  const obs = new MutationObserver(() => {
    if (!on) return;
    obs.disconnect();
    walk(document.body, AR);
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
      walk(document.body, AR);
      observe();
    }
  });
})();
