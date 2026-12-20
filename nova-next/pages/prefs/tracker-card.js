
// (3.3.91) Ronaldo 1000 Tracker: the built-in plugin's card. It only shows what the app's tracker
// service holds - the count, what is left, the last goal and the match - and takes the user's own
// API-Football key. The key is written by the app to secrets.json, never kept in a page.
(() => {
  const $ = (id) => document.getElementById(id);
  const PHOTO = 'data:image/webp;base64,UklGRnIRAABXRUJQVlA4WAoAAAAQAAAAPgAAbwAAQUxQSL8LAAABDAVt2zAJf9jtDoSImADWTk6urCdAaP4ZJtChbdvUJu29z7nfV7Zt27Zt23ZV5qq2bduOKmy7I6ed2faPd9739eg4IibA27Zty51m2z677ZARrC3uLe5Qb5G0SBWpUXd3d3fDKmgF5ywu7Yk7pIQGCwSHpAR3jSdjjGPft+XDOJI2UyNiAli+5hLLWWblJEpl9d+ocvtf7Hr/IZkkuv8RExCp2fbSKuL+JxzoufjZx3vdeFfNiF8Ghr4nVvVzRCq1vVTEXaWGGScHAhX6Lskr2je4PQArKbctc1rXLPT/jtCSJ5fVgkooYfq5hQua12423cRUreHbt18Z6sXkppIwdD8wriuIrSSqfeCS9vf8X0JVAob2xxsCzjpPncsPULJbn818sXDGF0/27m1QbkKD0+3qjHJSje9+5rfjcGoiQ8bHSHy7PpWT1PDcCIxqA5Ednxk8di+K1Uz9+Wi8kPMfd4Pl5Jh0oNinJkja9Il70ooIVWtYtuGyFyDmK9XcNWjiPhqJRlvnZe3LD1FQsvf89dccej6G1adX1hFJ1J1/bO62PcdQyvjHp8thuQj1jzWrBZL0rssu3bF31wFD6Va/XnyiHZVPiwPTG4qkekza8cLG9MNHj5rSTMniDXwrfnkYRs0b07UmSA1Yf/y2bZkZ2TsyY2HKrm3zO1zouOUz+gBY0QYuv/yecRm7jpzIyEXDcifKpdU8rzzIwgW1KqA44eztl/bPBpQynkxu1U7ELQ/H+u4QCR904vi51346fChGGZX4yDfuukTcHAz9p8NJWvctB54ja2baOzmBDVPOlAAjq3uKI9OmpAodFx86d3B3MQWUUUtSYiZ+9FFJORjGTIGT7DXvgimdBy8vZsevaaiGkD0B1eM9YXGUtjWDhPaLNu6rKNVa1ax0455YBoGqasC0D6NAJ1oObLnXJWs1deLQ/h9d36HXZmD6Kkod3r3fbwvHw+NoGLgN8j69auguEo3Vsx1+OJpz/OjpIsufvlQuglIYHeO2oKKar7PGWrBkXFutftXza17U4dKWFXpeTTFXx+hdbQFBVmNItNBcSu2eLGLOhk5bZzW0Yn8CDVF7pus9ntStKtK0sbiMF81IGtC+n3avGB7FJFj+Gn1CHjp3cOrXdcVzcgQAkZSA+vUvG/dHSqGGbNlP952w68/qjvvv+dJxy8xG4jmO47iuJ52GzMmOEmpVdxdY7dKxolOOvnsNZNV0Xcdx/CSvwUef/bYNGxJqmNxSKvie47muF/GzOSLTLaPFdzxHRG5IS01/exq2FMWS3a6KiHgSmsmk8zO9YybWyHVFkl/q21Wk7fIVKaAhYFl35OD3fRpJh8bV2r4yO5PLo+yYCi9J5OoU4ETa7Psr/7hpaj42TFlaDOT9tv+9QUAmOl6j4c+Ot6k9M+FEvgEmy2Vv7xlzCBOCmak2KMji3d0vzdZoJknzWxqOvAazNr7gs51qTZBXs2dUrswcuxMTkjvJWsvvx5aM0C9PaUC1RfLLtK2a16f71mVpccMAOfLiebPvSJ2wCZNwYi5BQNao/T9ak0MmetJ3yNo1JwO2fPP4sPWnNOrfnO8PXCyXrB+zClsUJ/PFTRDYL5YvIopmcxxvwqa1RVh+/nDsugIt+Wb9K5JZpfexF1aPns7WbMZ3vvDaFfDD4D+O7NJ/wZOmJ2u8YLQ4n7eOELp2WEqFM+zdwPixP66J991SOOG6n/n5uVdmpmGyuU6NoquTKdy5KW/dPhOYIBqHz2vGLVh2PfzRR51HxmD4lkmtmn48j3g2x5M7m8rorPH9t+ZMIXTfNrsKVcXC+lc73rXKGI79Io2uTCcIafOeU6ukY80iZhzY+MeIhx5cPGYZlkS1kHHXr1oSY4xTqVGxjQW4To2Rkjxb3idvyQOtpcp5IgPeXZiNgiqBOfzCY2D0Z0ceBQIcR6SqK16TxXl7dq2fFy3a8oB8+uSXMSVRyRmanD28hH7S4rTZ+FWE7/SYKxFPqk16r9bd3wK8U+/VWhkY8ktA7aK7f6g8nkVdvn+4BxEiE6klnityeVYwZqCNG654XL4iysqJGOXorLsv6q6TrtoOKAW4Uis3OrqFeEne+6cDli4hql/2rNpLY4y/AwMED11U41APQMZIX67mcPr2Cq7nNN6pcbYVov0u87tSoq91T4gzrLEzuykKjPXkKjJm0U0qyM1YFJNL36by7MbDXPE1ARid0877tDEU5EotM2uYeVqSpOpZY7Ec+eDSRvLC08WnLjmtCpYNl9S+tx4YVtf+cBO3uxFfRhJXLH1uj0QqPs3C/2EAtUGvVj1qh0XkFb5pl3qb+K5bdSYaYAc3cyKySHNQwNB/w5xbHzZGu95Gvu/xSsthkICtv/715V+jUEAjOGOtBatXtTmVMQEpyJfOSmrVVNx4O1yOlZc8/Uky8YLP+2UDNuBvkS5r/3YGR+RLTKzKDw/h3iVwFtDmzX4wSqo9/NbuzMMQxKY/0bUvY+AxvkylhIHy2SsXbGxFU+NlrSFSTtfv64nIg8ewsKC/XoMUNY3ABpd3fPvNncNqkgkwki79Jj758Rt3SZXpEKxO5z0xNiIjCaw51Bxo2EAkZKzony+tv9xM9l2Ru3aSl8c3zaGgMcQNjEUCWE0lPTB32sAvU+HQzDSA37rCQnyZhSG1A+pRqg4dafNp6mlLuPJj27DJGn1ZOq7+QCJOmV23UR3frd3t2+OBActHiQqJyCD6yiB49p9E5BnObV8wdVURQMA9SAz6eIHMJ24e/SeeX7+YMhrWxb1002zicV7+JyJ1StQYYxOUeBdYjOu+uYA4Af3KZkgeMgKlVMtWMVYSSSeAgNnil0VWOYUYpQf8ihSVdFAtWI5WEbcMlEQWY7QUwyNRdGUVBrD0dPwwE0nPqzIeTJhyJSwoIl8TKBjmSSmAkSIi9+RiEhRtE+bL1dYAWHpKxHEoDi4isUK3R3tXbLAGG2Jah7mSlE2egtUDtcRzaBj70gAU/gLO/Zw8X21CrFkOlQrS52LBsDziuqRhy69HMJaoheLpx1VRChuGedLli8tzrIIGTHY8ksK8P15M3q5WA7CAklMbCvKlV/dULIlx3hIn6/axlk/sXRRXUAtg2VeBcR1nooA9i7HZSZRqTLjwmgs3gwmU0IBvJTHYlTqnVDFMnERArCmMAPpsGZJWSOmql4tHOZ7MxaDB5RswSkcYaQREqt44+LAqoOTWEYX5MoPAsLydVQy3wkmyZt8rOnfv9dw6LGDZEykHV9JtELWvvkdAwPNIpFjrfcpqWCkewz1ZCdBlHZaA/hXomEfcmMCGBPwikbiIDEo5Pu62FnEUw+9wknR8R1wJD3iuPHx54fO278idGLBsFyvKZRTYMNWrxIvz5KYl0v/VTwlAKWoNI2UpSd4tQBMshyqJG+dK9Yx6q1MGJGCZDkflbp+1qkCgU8R3cvRl7rDCqT+GBHwmEd+v0uLeoWnHjp9RAMP9EikH16k/YDtjB4cYlop3db+/opRROV1d3HLwnL7tc5jcP0Q5V0NE3BrNrrrn26VZRwwEDJOIU45J8n1qlOWfhmDpI+d1fenrwf2f69rxkf/HVbWgieOVgysXfvOHkvUBJiFgiFS9b9ii7fmEB/wivvPvm3TdkXFVXIu/UhItuz1PRCTp8l/AgJLsJCgoJfW7oOciYFpuCJauIs8+UlNE+hxELQcriuv86wlXjP71uWs+2E/2aTRE97zZ8frsk6lPedIwX+M6UXzHcRyFeHJPBnB84iy1lrL+vRNyGtx79THif61GqhAakc/AGAMoZbSBBWu0+c1FWL5rBUUlyXUEBlCjqC0tMVCiVbsW2oDzMAZ70mS/tYRqLhhjSzkMgcYaNAk0YB9SkCedD2NJVD3c+Yo0wCQonZv+SZytF2Wi0U6wGNepdQpDuOqxTxo9Pu8QVsHqphsjI4gxMhVSYIz1pROW0pX4jPfr1ZpCqemVJmNOn1ZeRgrypH3cGhtugmhvv1NDkadPWWNtUML9lU9YxRY2h2UAAFZQOCCMBQAAEBsAnQEqPwBwAD5tLpJHJCIhoSb1XoiADYlpABPVv4XoQfJPsJnGPs9+Z4cdq3/G73eAD8Z/mn+38G39m9B/xP+8+iH+iecneYeSewB/IP6j/xfuZ+kf97/3v+V81P5h/cP+n7gX8k/oP+5/untM+wD9kvYm/Vj/ypc74F40k3zawliKhip12NwLYjD/7B116s3m02raCLOTS1rVpS9IFnD1IlVz/nzlkg2jQ5szP0lauAnv5q62uv8wn7R421vTG995SZ+8NzZgyDYWVoDHfTvzMBX87DLVaWEVxMIHikqYAP79Nnn28f2R0ZKEXvXf/mTcbcz8QbYqSJgV0mDtE3CoJZMW/rcYn2nN/74K5sMj5rKqX845kQK03Sij9isd/8inOc3xOxdHj09aXb1GHdydGlSC3JRf/jmxtr178QMX9kT9N/m83OBMb5nH/PH48BF8HbfBGTitbF6fYv6C12lSRsa19deaVj2LctPuwMKsRUzM1oNsS3mjf9I5aaUDL/7IDO+xBTe+pCaVCAZ2JETlnmnnFsjk6EdAXac8hkJt2YDUmbu9jo9d+/fAg6CLHkUBd2WHjINsja8SLeSb84YYZLQVIrK0Y5vXtV/skBCPx2Ylpt44H7Q+CpGNdoYuFnGkgz/Xv1jLdaGkKx9V7cg4SnUGJzB9PwWou/tweMhycR5ri8ZoIcKTbQ2VzHZQFD9MfDmU32yyYgr5lyQRkR9BTKnIpKqy/KfRF5StRIl7Nb02D4tHd1eO7H1X/H/2NcFsHs7WORbITj9bGgTrZD/jQ4HyL/KGrVH6vsW4Tgkdkh67+PDWbMJi9E+f9Kouj1VhAqyLLBiJMOpeewlLzhlZEN/C8qec078tLlByBkQsXeSP5+JSvXkNR5CXHiMBCa6b/4kpAdr0LSyh0AGNvzEwjTj8uxjf7xQo9v8wowFc6oeoto4k44HmpUfbpeHziv+njE+igzwo21ZJ2tsU+wUAfyR7L2fE5N95Qw3idggiBlF7uWHVxt2hrPvyYWY2J50bQNQptJLW/LxQew2GtqQ14q/9nY4b7Bi/0VYmxKqxke3SYlsORfySRBkkrM6tFaVFjbqQmSS+9Rpv8cvyqUVyHSLxJzwRN6hbA8lZk5ept+ZgzagsH441kjza7B8UqdM9bdww6TQUGm5ChwCL/c+lP5e4YyXY2Hu5Oi8zQQJeMfvdJbmk/S/2N/WPhj/dmMKScU45fys/5GWSrN4fUl7u0CCQUf+GPGazJ0P3G8/Bk3Mm8wkYlqSSEVjXmllK0FlVnWmX1sdM2fwJN/8E+xMhO/UiMDmRPGghq14jNU4/I/MghwAN6STXhiGQKcD9CVZqT2vrFcNzrDVpsJroMcWBUJ0+QZvQCEWMV10Tn0plMlytX+edUej/9KP86gFReIsm6XoVVMZf/P/xVpzsLoyZZU1yuJ/f83HcqUMxFA8fO/TU0rYVk0QhP88X8lYOkPsOVsf2VON4ZBqobSJYYnLufmQPY5KFdeA9xldtlwMyLYsbyI12iJIEl03+aSg+6UoK+8ReJ6j0oRPD/EuV0V+tiV639/3Ca2JqYM8wgh3cvXJDcewbFySeTyaNShP/EYEL6/cImk1pc10GHjvCIaNJNyGOj36Ea3znQCCCwhEX8SlWsSw71eexu5vb7+wz1aSIbMWOy95ax4Ry3hFWNSa73e6BHhZIqrz8t4FSEeF0u7qR3tigxNrUJOWlsTGbl5+KGBQfsRU02VYe46aeCoy55POekv/2mkiQLKmZk0zBEqtXXqikLF+zKRmNpqVke3UGROT4aB1tQqd4+Djk/Lo1An0xGjmw1Xq8bEKxaP+8ny8ZTOogkRIxC81hT825+jixIcWhuDOOx+o8F7Lec2PzYbdGuuB3jAAAAA==';
  const T = (ar, en) => (document.documentElement.lang === 'en' ? en : ar);
  const STATUS = {
    ok: ['متصل', 'live'],
    idle: ['جاهز', 'ready'],
    'no-key': ['محتاج مفتاح', 'key needed'],
    rate: ['الحد اليومي خلص', 'daily limit reached'],
    plan: ['مفتاحك مجاني: الموسم الحالي مش متاح', 'free key: the current season is not included'],
    error: ['مش قادر يوصل', 'cannot reach it'],
  };

  function paint(st) {
    if (!st) return;
    const total = Number(st.total || 0);
    const remaining = Number(st.remaining || 0);
    $('tr-photo').src = PHOTO;
    // (3.3.98) the numbers stay in their own order in Arabic: "992 / 1000", never "1000 / 992"
    $('tr-total').dir = 'ltr';
    $('tr-total').textContent = `${total} / ${st.target || 1000}`;
    $('tr-remaining').textContent = T(`فاضل ${remaining} هدف للـ${st.target || 1000}`, `${remaining} goals to ${st.target || 1000}`);
    const s = STATUS[st.status] || STATUS.idle;
    $('tr-status').textContent = T(s[0], s[1]);
    $('tr-status').className = 'val tr-' + (st.status || 'idle');
    $('tr-fill').style.width = `${Math.round((Number(st.progress) || 0) * 100)}%`;
    const last = st.last;
    $('tr-last').textContent = last
      ? T(`${last.minute}' ضد ${last.match || ''} · ${last.competition || ''}`, `${last.minute}' vs ${last.match || ''} · ${last.competition || ''}`)
      : T('لسه مفيش هدف اتسجل من ساعة التثبيت', 'no goal since it was installed');
    // (3.3.98) the baseline and its date, always on the card: 991 as of 2026-12-19 came from the
    // bundle he sent, and a number that is wrong is then visible here instead of silent
    $('tr-base-label').textContent = T('خط الأساس', 'Baseline');
    const base = Number(st.baseline) || 0;
    const at = st.baselineAt || '';
    $('tr-base').dir = 'ltr';
    $('tr-base').textContent = base ? `${base} · ${at}` : T('مش متسجل', 'not set');
    $('tr-base').title = st.baselineSrc || '';
    const m = st.match || st.next;
    $('tr-match').textContent = m
      ? `${m.home} - ${m.away}${m.minute ? ` · ${m.minute}'` : ''}${m.competition ? ` · ${m.competition}` : ''}`
      : T('مفيش مباراة قريبة', 'no match near');
    $('tr-key-hint').textContent = st.key
      ? T('محفوظ في جهازك', 'saved on this PC')
      : T('الصقه هنا مرة واحدة · مجاني 100 طلب في اليوم', 'paste it once · free plan is 100 requests a day');
    // (3.3.94) a free API-Football key cannot read the current season: the card says so in Arabic
    // and keeps showing the next match from TheSportsDB, which its free tier does cover
    const note = st.status === 'plan'
      ? T('مفتاحك مجاني: الموسم الحالي مش متاح — محتاج باقة مدفوعة (Pro 16 دولار في الشهر). المباراة الجاية جاية من TheSportsDB المجاني، والأهداف بتتعدّ وقت المباراة فقط.',
          'Your key is on the free plan: the current season is not included (Pro is $16 a month). The next match comes from TheSportsDB, which is free, and goals are counted during the match only.')
      : (st.detail || '');
    $('tr-note').hidden = !note;
    $('tr-note').textContent = note;
  }

  async function load() {
    try { paint(await window.prefs.trackerGet()); } catch (e) { /* the service is not up yet */ }
  }

  if (window.prefs && window.prefs.trackerGet) {
    load();
    window.prefs.onTracker?.((st) => paint(st));
    $('tr-save').onclick = async () => {
      const key = ($('tr-key').value || '').trim();
      const st = await window.prefs.trackerSetKey(key);
      $('tr-key').value = '';
      paint(st);
    };
    $('tr-refresh').onclick = async () => {
      $('tr-note').hidden = false;
      $('tr-note').textContent = T('بنجيب…', 'checking…');
      paint(await window.prefs.trackerRefresh());
    };
  }
})();
