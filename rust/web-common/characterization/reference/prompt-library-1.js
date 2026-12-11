
(function () {
  // Filter chips
  var chips = document.querySelectorAll('.pl-chip');
  var cards = document.querySelectorAll('.pl-card');
  var countEl = document.getElementById('pl-visible-count');

  chips.forEach(function (chip) {
    chip.addEventListener('click', function () {
      chips.forEach(function (c) {
        c.classList.remove('active');
        c.setAttribute('aria-pressed', 'false');
      });
      chip.classList.add('active');
      chip.setAttribute('aria-pressed', 'true');
      var filter = chip.dataset.filter;
      var visible = 0;
      cards.forEach(function (card) {
        var show = filter === 'all' || card.dataset.category === filter;
        card.style.display = show ? '' : 'none';
        if (show) visible++;
      });
      if (countEl) countEl.textContent = String(visible);
    });
  });
})();
