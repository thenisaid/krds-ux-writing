const MAX_MARKS_PER_LINE=2;
  function escapeHtml(s) {
    return String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
  }

  function computeLineOffsets(lines) {
    var offsets = [];
    var acc = 0;
    for (var i = 0; i < lines.length; i++) {
      offsets.push(acc);
      acc += lines[i].length + 1; // +1 for '\n'
    }
    return offsets;
  }

    function render(text, issues) {
      var lines = text.split('\n');
      var offsets = computeLineOffsets(lines);
      var perLineCount = {};

      var candidates = issues
        .filter(function (i) { return i.severity === 'error' || i.severity === 'warning'; })
        .map(function (i) {
          var base = offsets[i.line - 1] || 0;
          var start = base + (i.col - 1);
          var end = start + (i.match ? i.match.length : 0);
          return { start: start, end: end, issue: i };
        })
        .filter(function (m) { return m.end > m.start; })
        .sort(function (a, b) { return a.start - b.start; });

      marks = [];
      candidates.forEach(function (m) {
        var lineIdx = m.issue.line - 1;
        var count = perLineCount[lineIdx] || 0;
        if (count >= MAX_MARKS_PER_LINE) return; // 밑줄 밀도 제한
        if (marks.length && m.start < marks[marks.length - 1].end) return; // 겹침 방지
        perLineCount[lineIdx] = count + 1;
        marks.push(m);
      });

      var html = '';
      var cursor = 0;
      marks.forEach(function (m, idx) {
        html += escapeHtml(text.slice(cursor, m.start));
        html +=
          '<mark class="krds-inline-lint-mark krds-sev-' + m.issue.severity + '" ' +
          'data-idx="' + idx + '" tabindex="0" role="button" ' +
          'aria-label="' + escapeHtml(m.issue.category || m.issue.type || 'KRDS 원칙 위반') + '">' +
          escapeHtml(text.slice(m.start, m.end)) +
          '</mark>';
        cursor = m.end;
      });
      html += escapeHtml(text.slice(cursor));
      // textarea는 항상 마지막에 빈 줄 하나를 더 표시하므로 오버레이도 맞춰준다
      highlightsLayer.innerHTML = html + '\n';
    }


let marks=[], highlightsLayer={innerHTML:''};
exports.characterize = function characterize(input) {const a=JSON.parse(input);marks=[];highlightsLayer.innerHTML=''; if(a.fn==='offsets')return JSON.stringify(computeLineOffsets(a.args[0]));render(...a.args);return JSON.stringify({marks,html:highlightsLayer.innerHTML});};
