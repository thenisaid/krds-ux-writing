
(function () {
  'use strict';

  /* ── 필수 DOM ── */
  var stage = document.querySelector('.slide-stage');
  var container   = document.getElementById('slide-container');
  var slides      = Array.from(document.querySelectorAll('.slide'));
  var helpOverlay = document.getElementById('help-overlay');
  var helpBox     = document.getElementById('help-box');
  if (!stage || !container || !helpOverlay || slides.length === 0) return;

  /* ── 스케일 ── */
  function scaleSlideStage() {
    var scale = Math.min(window.innerWidth / 1024, window.innerHeight / 576);
    stage.style.transform = 'scale(' + scale + ')';
  }
  window.addEventListener('resize', scaleSlideStage);
  scaleSlideStage();

  /* ── 상태 ── */
  var total       = slides.length;
  var current     = 0;
  var isAnimating = false;
  var lastHelpFocus = null;

  /* build-item 인덱스 수집 */
  function getBuildItems(slideIndex) {
    return Array.from(slides[slideIndex].querySelectorAll('.build-item'))
      .sort(function (a, b) {
        return (+a.dataset.build || 0) - (+b.dataset.build || 0);
      });
  }

  var buildState = slides.map(function () { return 0; });

  function waitForTransition(el, ms) {
    return new Promise(function (resolve) {
      var done = false;
      var tid = null;
      function finish() {
        if (done) return;
        done = true;
        if (tid !== null) clearTimeout(tid);
        el.removeEventListener('transitionend', h);
        resolve();
      }
      function h(e) {
        if (e.target !== el) return;
        finish();
      }
      el.addEventListener('transitionend', h);
      tid = setTimeout(finish, (ms || 600) + 80);
    });
  }

  function resetSlide(idx) {
    getBuildItems(idx).forEach(function (el) { el.classList.remove('shown'); });
    buildState[idx] = 0;
  }

  function showAllSlide(idx) {
    getBuildItems(idx).forEach(function (el) { el.classList.add('shown'); });
    buildState[idx] = getBuildItems(idx).length;
  }

  function goTo(index, showAll) {
    if (index < 0 || index >= total) return;
    if (index === current) {
      if (showAll) {
        showAllSlide(index);
        slides[index].focus({ preventScroll: true });
      }
      return;
    }
    if (isAnimating) return;
    isAnimating = true;

    resetSlide(current);
    current = index;

    requestAnimationFrame(function () {
      container.style.transform = 'translateX(-' + (index * 100) + '%)';
      history.replaceState(null, '', '#slide-' + (index + 1));

      waitForTransition(container, 550).then(function () {
        if (showAll) showAllSlide(index);
        slides[index].focus({ preventScroll: true });
        isAnimating = false;
      });
    });
  }

  function next() {
    var items = getBuildItems(current);
    var built = buildState[current];
    if (built < items.length) {
      items[built].classList.add('shown');
      buildState[current]++;
    } else {
      goTo(current + 1);
    }
  }

  function prev() {
    goTo(current - 1, true);
  }

  /* ── 키보드 ── */
  document.addEventListener('keydown', function (e) {
    var isHelpVisible = helpOverlay.classList.contains('visible');
    if (isHelpVisible) {
      switch (e.key) {
        case 'Tab':
          e.preventDefault();
          focusHelpBox();
          return;
        case '?':
          e.preventDefault();
          toggleHelp();
          return;
        case 'Escape':
          e.preventDefault();
          closeHelp();
          return;
        case 'ArrowRight': case 'ArrowDown': case ' ':
        case 'ArrowLeft': case 'ArrowUp':
        case 'Home': case 'End':
          e.preventDefault();
          return;
      }
    }
    switch (e.key) {
      case 'ArrowRight': case 'ArrowDown': case ' ':
        e.preventDefault(); next(); break;
      case 'ArrowLeft': case 'ArrowUp':
        e.preventDefault(); prev(); break;
      case 'Home': e.preventDefault(); goTo(0); break;
      case 'End':  e.preventDefault(); goTo(total - 1, true); break;
      case '?':    e.preventDefault(); toggleHelp(); break;
      case 'Escape': closeHelp(); break;
    }
  });

  /* ── 스와이프 ── */
  var startX = 0;
  container.addEventListener('pointerdown', function (e) { startX = e.clientX; });
  container.addEventListener('pointerup', function (e) {
    var dx = e.clientX - startX;
    if (Math.abs(dx) > 50) { dx < 0 ? next() : prev(); }
  });

  /* ── 해시 ── */
  window.addEventListener('hashchange', function () {
    var m = location.hash.match(/slide-(\d+)/);
    if (m) goTo(+m[1] - 1, true);
  });

  /* 초기 슬라이드 */
  (function () {
    var m = location.hash.match(/slide-(\d+)/);
    if (m) goTo(+m[1] - 1, true);
  })();

  /* ── 도움말 ── */
  function focusHelpBox() {
    if (helpBox && typeof helpBox.focus === 'function') helpBox.focus();
  }
  function openHelp() {
    if (helpOverlay.classList.contains('visible')) return;
    lastHelpFocus = document.activeElement;
    helpOverlay.classList.add('visible');
    focusHelpBox();
  }
  function closeHelp()  {
    if (!helpOverlay.classList.contains('visible')) return;
    helpOverlay.classList.remove('visible');
    var restoreTarget = lastHelpFocus && typeof lastHelpFocus.focus === 'function'
      ? lastHelpFocus
      : slides[current];
    if (restoreTarget && typeof restoreTarget.focus === 'function') {
      restoreTarget.focus({ preventScroll: true });
    }
    lastHelpFocus = null;
  }
  function toggleHelp() {
    if (helpOverlay.classList.contains('visible')) closeHelp();
    else openHelp();
  }
  helpOverlay.addEventListener('click', function (e) {
    if (e.target !== helpOverlay) return;
    closeHelp();
  });

})();
