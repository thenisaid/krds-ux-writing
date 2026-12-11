
(function () {
  'use strict';

  /* ── FAQ Accordion ── */
  var faqItems = document.querySelectorAll('.faq-item');
  faqItems.forEach(function (item) {
    var btn = item.querySelector('.faq-question');
    var answer = item.querySelector('.faq-answer');
    if (btn && answer) {
      btn.addEventListener('click', function () {
        var isOpen = item.classList.toggle('open');
        btn.setAttribute('aria-expanded', isOpen ? 'true' : 'false');
        answer.setAttribute('aria-hidden', isOpen ? 'false' : 'true');
      });
    }
  });

  /* ── Active Nav Link ── */
  function normalizePathname(pathname) {
    var value = String(pathname || '/');
    if (!value) return '/';
    if (value.length > 1) {
      value = value.replace(/\/+$/, '') || '/';
    }
    value = value.replace(/\/index\.html$/i, '');
    return value || '/';
  }

  function splitPathAndSearch(pathname) {
    var value = String(pathname || '');
    var queryIndex = value.indexOf('?');
    if (queryIndex === -1) {
      return { path: value, search: '' };
    }
    return {
      path: value.slice(0, queryIndex),
      search: value.slice(queryIndex),
    };
  }

  function getCurrentLocationSearch() {
    return window.location && typeof window.location.search === 'string'
      ? window.location.search
      : '';
  }

  var currentPath = normalizePathname(window.location.pathname);
  var currentSearch = getCurrentLocationSearch();
  var currentHash = window.location.hash || '';
  var currentHref = currentPath + currentSearch + currentHash;
  var navLinks = document.querySelectorAll('.gnb-nav-link');
  navLinks.forEach(function (link) {
    var href = link.getAttribute('href') || '';
    var hashIndex = href.indexOf('#');
    var hrefLocation = splitPathAndSearch(hashIndex === -1 ? href : href.slice(0, hashIndex));
    var hrefPath = normalizePathname(hrefLocation.path || '/');
    var hrefSearch = hrefLocation.search;
    var hrefHash = hashIndex === -1 ? '' : href.slice(hashIndex);
    if ((hrefHash && hrefPath + hrefSearch + hrefHash === currentHref) ||
        (!hrefHash && (hrefPath === currentPath || (currentPath.startsWith(hrefPath) && hrefPath !== '/')))) {
      link.classList.add('active');
    }
  });

  /* ── Derived Guides Tabs ── */
  var dgTabList = document.querySelector('.dg-tabs');
  if (dgTabList) {
    var dgTabs = dgTabList.querySelectorAll('.dg-tab');
    dgTabs.forEach(function (tab) {
      tab.addEventListener('click', function () {
        var targetId = tab.getAttribute('aria-controls');
        // 모든 탭 비활성화
        dgTabs.forEach(function (t) {
          t.setAttribute('aria-selected', 'false');
        });
        // 모든 패널 숨기기
        document.querySelectorAll('.dg-panel').forEach(function (panel) {
          panel.hidden = true;
        });
        // 선택 탭 활성화
        tab.setAttribute('aria-selected', 'true');
        var target = document.getElementById(targetId);
        if (target) { target.hidden = false; }
      });
      // 키보드 탐색 (Arrow keys)
      tab.addEventListener('keydown', function (e) {
        var tabs = Array.from(dgTabs);
        var idx = tabs.indexOf(tab);
        if (e.key === 'ArrowRight') { e.preventDefault(); tabs[(idx + 1) % tabs.length].focus(); tabs[(idx + 1) % tabs.length].click(); }
        if (e.key === 'ArrowLeft') { e.preventDefault(); tabs[(idx - 1 + tabs.length) % tabs.length].focus(); tabs[(idx - 1 + tabs.length) % tabs.length].click(); }
      });
    });
  }

})();
