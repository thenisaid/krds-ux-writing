
(function () {
  'use strict';

  /* ── Theme Toggle ── */
  var themeToggle = document.getElementById('themeToggle');
  var themeIcon = document.getElementById('themeIcon');
  var SUN = 'M8 1v2M8 13v2M1 8h2M13 8h2M3.22 3.22l1.42 1.42M11.36 11.36l1.42 1.42M3.22 12.78l1.42-1.42M11.36 4.64l1.42-1.42M8 5.5a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5z';
  var MOON = 'M8 2a6 6 0 1 0 0 12A6 6 0 0 0 8 2zm0 1.5a4.5 4.5 0 1 1 0 9 4.5 4.5 0 0 1 0-9z';
  function updateThemeIcon(theme) {
    if (themeIcon) themeIcon.setAttribute('d', theme === 'dark' ? SUN : MOON);
    if (themeToggle) {
      themeToggle.setAttribute('aria-label', theme === 'dark' ? '라이트모드 전환' : '다크모드 전환');
    }
  }
  var currentTheme = document.documentElement.getAttribute('data-theme') || 'light';
  updateThemeIcon(currentTheme);
  if (themeToggle) {
    themeToggle.addEventListener('click', function () {
      currentTheme = currentTheme === 'dark' ? 'light' : 'dark';
      document.documentElement.setAttribute('data-theme', currentTheme);
      try { localStorage.setItem('krds-theme', currentTheme); } catch (e) {}
      updateThemeIcon(currentTheme);
    });
  }

  /* ── Tabs (with mark animation trigger) ── */
  var tabBtns = document.querySelectorAll('.tab-btn');
  var tabPanels = document.querySelectorAll('.tab-panel');

  function activateTab(btn) {
    tabBtns.forEach(function (b) {
      b.classList.remove('active');
      b.setAttribute('aria-selected', 'false');
    });
    tabPanels.forEach(function (p) { p.classList.remove('active'); });

    btn.classList.add('active');
    btn.setAttribute('aria-selected', 'true');
    var panel = document.getElementById(btn.getAttribute('aria-controls'));
    if (panel) {
      panel.classList.add('active');
      triggerMarkAnimation(panel);
    }
  }

  tabBtns.forEach(function (btn) {
    btn.addEventListener('click', function () { activateTab(btn); });
    btn.addEventListener('keydown', function (e) {
      var idx = Array.from(tabBtns).indexOf(btn);
      if (e.key === 'ArrowRight') { e.preventDefault(); tabBtns[(idx + 1) % tabBtns.length].focus(); tabBtns[(idx + 1) % tabBtns.length].click(); }
      if (e.key === 'ArrowLeft')  { e.preventDefault(); tabBtns[(idx - 1 + tabBtns.length) % tabBtns.length].focus(); tabBtns[(idx - 1 + tabBtns.length) % tabBtns.length].click(); }
    });
  });

  /* ── Risk 2: Mark highlight animation ── */
  function triggerMarkAnimation(panel) {
    var marks = panel.querySelectorAll('mark.diff');
    marks.forEach(function (m) {
      m.classList.remove('animate');
      void m.offsetWidth; /* reflow */
      m.classList.add('animate');
    });
  }
  /* trigger on initial load for first panel */
  var firstPanel = document.getElementById('panel-a');
  if (firstPanel) {
    setTimeout(function () { triggerMarkAnimation(firstPanel); }, 200);
  }

  /* ── Risk 1: Seminar Mode ── */
  var seminarOverlay = document.getElementById('seminarOverlay');
  var seminarSlide   = document.getElementById('seminarSlide');
  var seminarPrinciple = document.getElementById('seminarPrinciple');
  var seminarCounter = document.getElementById('seminarCounter');
  var seminarPrev    = document.getElementById('seminarPrev');
  var seminarNext    = document.getElementById('seminarNext');
  var seminarBtn     = document.getElementById('seminarBtn');
  var seminarClose   = document.getElementById('seminarClose');

  var PRINCIPLE_NAMES = { A: '무번역', B: '정보핵심화', C: '심리적안전망' };

  /* collect all pairs from all panels */
  function collectSlides() {
    var slides = [];
    document.querySelectorAll('.pair').forEach(function (pair) {
      var ctx = pair.getAttribute('data-context') || '';
      var principle = pair.getAttribute('data-principle') || '';
      var before = pair.querySelector('.ba-card.before .ba-text');
      var after  = pair.querySelector('.ba-card.after .ba-text');
      if (before && after) {
        slides.push({
          context: ctx,
          principle: principle,
          beforeHtml: before.innerHTML,
          afterHtml: after.innerHTML,
        });
      }
    });
    return slides;
  }

  var slides = [];
  var slideIdx = 0;

  function getSeminarFocusable() {
    if (!seminarOverlay || typeof seminarOverlay.querySelectorAll !== 'function') return [];
    return Array.from(seminarOverlay.querySelectorAll(
      'button:not([disabled]), [href], input, select, textarea, [tabindex]:not([tabindex="-1"])'
    ));
  }

  function renderSeminarSlide() {
    var s = slides[slideIdx];
    if (!s) return;
    var pName = PRINCIPLE_NAMES[s.principle] || s.principle;
    if (seminarPrinciple) seminarPrinciple.textContent = '원칙 ' + s.principle + ' — ' + pName;
    if (seminarCounter)   seminarCounter.textContent   = (slideIdx + 1) + ' / ' + slides.length;
    if (seminarPrev)      seminarPrev.disabled = slideIdx === 0;
    if (seminarNext)      seminarNext.disabled = slideIdx === slides.length - 1;
    if (seminarSlide) {
      seminarSlide.innerHTML =
        '<div class="seminar-context-label">' + escHtml(s.context) + '</div>' +
        '<div class="seminar-pair">' +
          '<div class="seminar-card before">' +
            '<span class="seminar-card-label">✗ Before</span>' +
            '<p class="seminar-card-text">' + s.beforeHtml + '</p>' +
          '</div>' +
          '<div class="seminar-card after">' +
            '<span class="seminar-card-label">✓ After</span>' +
            '<p class="seminar-card-text">' + s.afterHtml + '</p>' +
          '</div>' +
        '</div>';
      /* trigger mark anim in seminar */
      var marks = seminarSlide.querySelectorAll('mark.diff');
      marks.forEach(function (m) {
        void m.offsetWidth;
        m.classList.add('animate');
      });
    }
  }

  function openSeminar() {
    if (!seminarOverlay || !seminarSlide) return;
    slides = collectSlides();
    if (!slides.length) return;
    slideIdx = 0;
    renderSeminarSlide();
    seminarOverlay.classList.add('active');
    if (document.body && document.body.style) document.body.style.overflow = 'hidden';
    if (seminarClose) seminarClose.focus();
  }

  function closeSeminar() {
    if (!seminarOverlay) return;
    seminarOverlay.classList.remove('active');
    if (document.body && document.body.style) document.body.style.overflow = '';
    if (seminarBtn) seminarBtn.focus();
  }

  if (seminarBtn)   seminarBtn.addEventListener('click', openSeminar);
  if (seminarClose) seminarClose.addEventListener('click', closeSeminar);
  if (seminarPrev)  seminarPrev.addEventListener('click', function () { if (slideIdx > 0) { slideIdx--; renderSeminarSlide(); } });
  if (seminarNext)  seminarNext.addEventListener('click', function () { if (slideIdx < slides.length - 1) { slideIdx++; renderSeminarSlide(); } });

  document.addEventListener('keydown', function (e) {
    if (!seminarOverlay || !seminarOverlay.classList || !seminarOverlay.classList.contains('active')) return;
    if (e.key === 'Tab') {
      var focusable = getSeminarFocusable();
      if (!focusable.length) {
        e.preventDefault();
        return;
      }
      var first = focusable[0];
      var last = focusable[focusable.length - 1];
      var active = document.activeElement;
      if (e.shiftKey) {
        if (active === first || focusable.indexOf(active) === -1) {
          e.preventDefault();
          last.focus();
        }
      } else if (active === last || focusable.indexOf(active) === -1) {
        e.preventDefault();
        first.focus();
      }
      return;
    }
    if (e.key === 'Escape') { closeSeminar(); return; }
    if (e.key === 'ArrowRight' || e.key === 'ArrowDown') { e.preventDefault(); if (slideIdx < slides.length - 1) { slideIdx++; renderSeminarSlide(); } }
    if (e.key === 'ArrowLeft'  || e.key === 'ArrowUp')   { e.preventDefault(); if (slideIdx > 0) { slideIdx--; renderSeminarSlide(); } }
  });

  /* ── Risk 3: Lint Integration ── */
  var lintInput   = document.getElementById('lintInput');
  var lintRunBtn  = document.getElementById('lintRunBtn');
  var lintClearBtn = document.getElementById('lintClearBtn');
  var lintResults = document.getElementById('lintResults');

  function resetLintResults() {
    if (!lintResults) return;
    lintResults.classList.remove('visible');
    lintResults.innerHTML = '';
  }

  function runLint() {
    if (!lintInput || !lintResults) return;
    var text = lintInput.value.trim();
    if (!text) { renderLintEmpty('텍스트를 입력해 주세요.'); return; }
    if (typeof KRDSLint === 'undefined' || !KRDSLint || typeof KRDSLint.lint !== 'function') {
      renderLintEmpty('린팅 엔진을 불러오는 중입니다.');
      return;
    }
    var result;
    try {
      result = KRDSLint.lint(text);
    } catch (e) {
      renderLintEmpty('린팅 엔진 오류가 발생했습니다. 다시 시도해 주세요.');
      return;
    }
    if (!isValidLintResult(result)) {
      renderLintEmpty('린팅 엔진 오류가 발생했습니다. 다시 시도해 주세요.');
      return;
    }
    renderLintResult(result);
  }

  function isValidLintResult(result) {
    if (!result || typeof result !== 'object') return false;
    if (!Array.isArray(result.issues)) return false;
    if (!result.summary || typeof result.summary !== 'object') return false;
    return typeof result.summary.errors === 'number' &&
      typeof result.summary.warnings === 'number' &&
      typeof result.summary.infos === 'number';
  }

  function renderLintResult(result) {
    if (!lintResults) return;
    var score = result.score;
    var scoreClass = score >= 80 ? 'good' : score >= 50 ? 'ok' : 'bad';
    var issueHtml = '';
    if (result.issues.length === 0) {
      issueHtml = '<div class="lint-empty">원칙 위반이 없습니다. 잘 작성된 텍스트입니다!</div>';
    } else {
      issueHtml = '<div class="lint-issue-list">';
      result.issues.forEach(function (issue) {
        issueHtml +=
          '<div class="lint-issue ' + escHtml(issue.severity) + '">' +
            '<div class="lint-issue-top">' +
              '<span class="lint-issue-cat">' + escHtml(issue.category) + '</span>' +
              '<span class="lint-issue-match">' + escHtml(issue.match) + '</span>' +
            '</div>' +
            '<div class="lint-issue-msg">' + escHtml(issue.message) + '</div>' +
            '<div class="lint-issue-suggestion">' + escHtml(issue.suggestion) + '</div>' +
          '</div>';
      });
      issueHtml += '</div>';
    }
    lintResults.innerHTML =
      '<div class="lint-score-bar">' +
        '<div>' +
          '<div class="lint-score-num ' + scoreClass + '">' + score + '</div>' +
          '<div class="lint-score-label">/ 100 점</div>' +
        '</div>' +
        '<div class="lint-summary">' +
          '<span class="lint-summary-item error">✗ 오류 ' + result.summary.errors + '</span>' +
          '<span class="lint-summary-item warn">⚠ 경고 ' + result.summary.warnings + '</span>' +
          '<span class="lint-summary-item ok">ℹ 안내 ' + result.summary.infos + '</span>' +
        '</div>' +
      '</div>' +
      issueHtml;
    lintResults.classList.add('visible');
  }

  function renderLintEmpty(msg) {
    if (!lintResults) return;
    lintResults.innerHTML = '<div class="lint-empty">' + escHtml(msg) + '</div>';
    lintResults.classList.add('visible');
  }

  if (lintRunBtn)   lintRunBtn.addEventListener('click', runLint);
  if (lintClearBtn) lintClearBtn.addEventListener('click', function () {
    if (lintInput) lintInput.value = '';
    resetLintResults();
    if (lintInput) lintInput.focus();
  });
  if (lintInput) {
    lintInput.addEventListener('input', resetLintResults);
    lintInput.addEventListener('keydown', function (e) {
      if (e.key === 'Enter' && (e.ctrlKey || e.metaKey)) {
        e.preventDefault();
        runLint();
      }
    });
  }

  /* ── Utility ── */
  function escHtml(str) {
    return String(str)
      .replace(/&/g,'&amp;').replace(/</g,'&lt;')
      .replace(/>/g,'&gt;').replace(/"/g,'&quot;');
  }

  /* ── Hash routing ── */
  function activatePairByHash(hash) {
    if (!hash || hash.length < 2) return;
    var id = hash.slice(1);
    var pair = document.getElementById(id);
    if (!pair) return;
    var principle = pair.getAttribute('data-principle');
    if (principle) {
      var tabBtn = document.querySelector('.tab-btn[aria-controls="panel-' + principle.toLowerCase() + '"]');
      if (tabBtn) activateTab(tabBtn);
    }
    setTimeout(function () {
      pair.scrollIntoView({ behavior: 'smooth', block: 'center' });
      pair.classList.remove('pair--highlighted');
      void pair.offsetWidth;
      pair.classList.add('pair--highlighted');
      setTimeout(function () { pair.classList.remove('pair--highlighted'); }, 2000);
    }, 150);
  }

  if (typeof location !== 'undefined' && location.hash) activatePairByHash(location.hash);
  if (typeof window !== 'undefined' && typeof window.addEventListener === 'function') {
    window.addEventListener('hashchange', function () {
      if (typeof location !== 'undefined') activatePairByHash(location.hash);
    });
  }

  /* ── Copy link buttons ── */
  var LINK_ICON = '<svg width="14" height="14" viewBox="0 0 16 16" fill="none" aria-hidden="true"><path d="M6.5 9.5a3 3 0 0 0 4.243 0l2-2a3 3 0 0 0-4.243-4.243L7.25 4.5" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/><path d="M9.5 6.5a3 3 0 0 0-4.243 0l-2 2a3 3 0 0 0 4.243 4.243L8.75 11.5" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/></svg>';
  document.querySelectorAll('.pair-link-btn').forEach(function (btn) {
    btn.addEventListener('click', function () {
      var id = btn.getAttribute('data-pair');
      var loc = (typeof location !== 'undefined') ? location : { origin: '', pathname: '' };
      var url = loc.origin + loc.pathname + '#' + id;
      function showCheck() {
        btn.textContent = '✓';
        setTimeout(function () { btn.innerHTML = LINK_ICON; }, 2000);
      }
      if (navigator.clipboard && navigator.clipboard.writeText) {
        navigator.clipboard.writeText(url).then(showCheck, function () {
          fallbackCopy(url, showCheck);
        });
      } else {
        fallbackCopy(url, showCheck);
      }
    });
  });

  function fallbackCopy(text, cb) {
    var ta = document.createElement('textarea');
    ta.value = text;
    ta.style.cssText = 'position:fixed;opacity:0;top:0;left:0';
    document.body.appendChild(ta);
    ta.select();
    try { document.execCommand('copy'); cb(); } catch (e) {}
    document.body.removeChild(ta);
  }

})();
