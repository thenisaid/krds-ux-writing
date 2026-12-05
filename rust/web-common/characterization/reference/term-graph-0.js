
const AGENCY_INFO = {
  jeongbu24: {label:'정부24', color:'#3b82f6', max:294},
  hometax:   {label:'홈택스', color:'#f59e0b', max:267},
  efamily:   {label:'전가등록', color:'#10b981', max:259},
};
const CAT_BG = {
  '행정 관습어':'#1e3a5f','전문 용어':'#3b1f60','과도한 수식':'#451a03','이중 부정':'#450a0a','과도한 경어':'#022c22'
};

let network, allNodes, allEdges, rawNodes, rawEdges, metaData;
let activeView = 'all';
let showCrossOnly = false;

// 탭 전환
document.querySelectorAll('.vtab').forEach(t => t.addEventListener('click', () => {
  document.querySelectorAll('.vtab').forEach(x=>{ x.classList.remove('active'); x.setAttribute('aria-selected','false'); });
  t.classList.add('active');
  t.setAttribute('aria-selected','true');
  const tab = t.dataset.tab;
  document.getElementById('tab-node').style.display = tab==='node'?'flex':'none';
  document.getElementById('tab-agency').style.display = tab==='agency'?'flex':'none';
  document.getElementById('tab-behavior').style.display = tab==='behavior'?'flex':'none';
  if(tab==='node') { document.getElementById('tab-node').style.flexDirection='column'; document.getElementById('tab-node').style.gap='8px'; }
  if(tab==='behavior') { document.getElementById('tab-behavior').style.flexDirection='column'; }
}));

let radarChart = null;
function renderBehavior(behaviorData) {
  const AGENCY_KEYS = ['jeongbu24','hometax','efamily'];
  const COLORS = {'jeongbu24':'#3b82f6','hometax':'#f59e0b','efamily':'#10b981'};
  const LABELS = ['무번역\n위반','정보핵심화\n위반','심리적안전망\n위반','고심각도\n비율','전문용어\n밀도'];
  const AXES = ['무번역위반','정보핵심화위반','심리적안전망위반','고심각도비율','전문용어밀도'];

  const datasets = AGENCY_KEYS.map(key => {
    const b = behaviorData[key];
    const r = b.radar || {};
    return {
      label: b.label,
      data: AXES.map(a => r[a] || 0),
      borderColor: COLORS[key],
      backgroundColor: COLORS[key]+'25',
      borderWidth: 2,
      pointBackgroundColor: COLORS[key],
      pointRadius: 4,
    };
  });

  const ctx = document.getElementById('radarChart').getContext('2d');
  if(radarChart) radarChart.destroy();
  radarChart = new Chart(ctx, {
    type: 'radar',
    data: { labels: LABELS, datasets },
    options: {
      responsive: true,
      plugins: {
        legend: { labels: { color:'#8b949e', font:{size:11} } },
      },
      scales: {
        r: {
          min:0, max:10,
          ticks: { color:'#6e7681', backdropColor:'transparent', stepSize:2, font:{size:9} },
          pointLabels: { color:'#8b949e', font:{size:10} },
          grid: { color:'#21262d' },
          angleLines: { color:'#21262d' },
        }
      }
    }
  });

  // 언어 행태 카드
  const BEHAVIOR_DESC = {
    'jeongbu24': {
      title:'정부24 언어 행태',
      habits:['에러 메시지에 원인 없이 "다시 시도하세요" 반복','정보핵심화 위반 61%로 최다 (과도한 설명·수식)','접근성 문제 동반한 JS 의존 링크 다수'],
      signature:'"인증서 오류가 발생했습니다. 다시 시도해 주세요."',
      domain:'민원·복지·주민서비스',
    },
    'hometax': {
      title:'홈택스 언어 행태',
      habits:['세금 전문어 번역 없이 직수입 (가산세·원천징수 등)','영문 UI 요소 방치 ("COMING SOON", "Hidden")','정보핵심화 위반 69%로 가장 높음'],
      signature:'"종합소득세신고·지방소득세신고 부가가치세신고 원천세신고..."',
      domain:'세금·세무·신고납부',
    },
    'efamily': {
      title:'전자가족관계등록 언어 행태',
      habits:['무번역 위반 비율 가장 높음 (법원 내부 행정어)','같은 메뉴 표기 2~3종 혼재 (공백·구분자 불일치)','★★★ 최고심각도 87건으로 최다'],
      signature:'"국적취득자의 성본창설 신고" ≠ "국적취득자의 성·본창설 신고"',
      domain:'가족관계등록·법원서비스',
    },
  };

  const cardsEl = document.getElementById('behaviorCards');
  cardsEl.innerHTML = AGENCY_KEYS.map(key => {
    const desc = BEHAVIOR_DESC[key];
    const color = COLORS[key];
    const b = behaviorData[key];
    const p = b.principle || {};
    const total = Object.values(p).reduce((a,b)=>a+b,0) || 1;
    const pct = name => Math.round((p[name]||0)/total*100);

    return `<div style="background:#161b22;border:1px solid ${color}40;border-left:3px solid ${color};border-radius:6px;padding:10px 12px">
      <div style="font-size:12px;font-weight:700;color:${color};margin-bottom:6px">${desc.title}</div>
      <div style="font-size:10px;color:#6e7681;margin-bottom:4px">📍 ${desc.domain}</div>
      <div style="font-size:11px;color:#8b949e;margin-bottom:6px;line-height:1.6">${desc.habits.map(h=>`• ${h}`).join('<br>')}</div>
      <div style="background:#0d1117;border-radius:4px;padding:6px 8px;font-size:10px;color:${color}80;font-style:italic;margin-bottom:6px;line-height:1.4">"${desc.signature}"</div>
      <div style="display:flex;gap:4px;font-size:10px">
        <span style="background:#21262d;padding:2px 6px;border-radius:4px;color:#60a5fa">A:무번역 ${pct('A')}%</span>
        <span style="background:#21262d;padding:2px 6px;border-radius:4px;color:#a78bfa">B:정보핵심화 ${pct('B')}%</span>
        <span style="background:#21262d;padding:2px 6px;border-radius:4px;color:#34d399">C:심리적안전망 ${pct('C')}%</span>
      </div>
    </div>`;
  }).join('');
}

fetch('./agency-graph-data.json').then(r=>r.json()).then(data => {
  rawNodes = data.nodes;
  rawEdges = data.edges;
  metaData = data.meta;

  if(metaData) {
    document.getElementById('sTerms').textContent = metaData.totalTerms || 283;
    document.getElementById('sIssues').textContent = metaData.totalIssues || 820;
    document.getElementById('sCross').textContent = metaData.crossTerms || 11;
  }

  allNodes = new vis.DataSet(rawNodes.map(n => buildVisNode(n)));
  allEdges = new vis.DataSet(rawEdges.map((e,i) => buildVisEdge(e, i)));

  const container = document.getElementById('graph');
  network = new vis.Network(container, {nodes:allNodes, edges:allEdges}, {
    physics:{
      enabled: true,
      forceAtlas2Based:{gravitationalConstant:-80, centralGravity:0.005, springLength:180, springConstant:0.06, damping:0.7, avoidOverlap:0.3},
      solver:'forceAtlas2Based',
      stabilization:{iterations:300, fit:true},
      maxVelocity:50,
    },
    interaction:{hover:true, tooltipDelay:50, keyboard:{enabled:true,bindToWindow:false}},
    layout:{improvedLayout:false},
  });

  // 이웃 노드 카드 클릭(이벤트 위임 — CSP script-src에 인라인 핸들러를 넣지 않기 위함)
  document.getElementById('dNeighbors').addEventListener('click', e => {
    const item = e.target.closest('[data-neighbor-id]');
    if (!item) return;
    const cid = item.dataset.neighborId;
    network.selectNodes([cid]);
    network.focus(cid, {scale:1.3, animation:true});
  });

  // 클릭 이벤트
  network.on('click', params => {
    if(!params.nodes.length) {
      document.getElementById('detail').style.display = 'none';
      document.querySelector('.empty-msg').style.display = '';
      return;
    }
    const nid = params.nodes[0];
    const node = rawNodes.find(n => n.id === nid);
    if(!node || node.type === 'category' || node.type === 'principle') return;

    if(node.type === 'agency') {
      document.querySelectorAll('.vtab')[1].click(); // 기관 탭으로
      return;
    }

    document.querySelector('.empty-msg').style.display = 'none';
    const det = document.getElementById('detail');
    det.style.display = 'flex';
    det.style.flexDirection = 'column';
    det.style.gap = '8px';

    document.getElementById('dCat').textContent = node.cat || '';
    document.getElementById('dCat').style.background = CAT_BG[node.cat] || '#21262d';
    document.getElementById('dBanned').textContent = node.banned || node.label;
    document.getElementById('dAlt').textContent = node.alt || '(대체어 없음)';

    // 기관별 사용 빈도
    const agencyHits = node.agencyHits || {};
    const maxHit = Math.max(...Object.values(agencyHits), 1);
    const barHtml = Object.entries(AGENCY_INFO).map(([key, info]) => {
      const cnt = agencyHits[key] || 0;
      if(!cnt) return `<div class="abar"><div class="abar-fill" style="background:#30363d;width:8px"></div><span style="color:#30363d">${info.label}: 0건</span></div>`;
      const w = Math.max(8, Math.round(cnt/maxHit*100));
      return `<div class="abar"><div class="abar-fill" style="background:${info.color};width:${w}px"></div><span style="color:${info.color}">${info.label}: ${cnt}건</span>${Object.keys(agencyHits).length>=2?'<span class="cross-badge">교차</span>':''}</div>`;
    }).join('');
    document.getElementById('dAgencyBar').innerHTML = barHtml || '<span style="color:#6e7681;font-size:11px">기관 이슈 없음</span>';

    // 이웃 노드
    const connected = network.getConnectedNodes(nid);
    document.getElementById('dNeighbors').innerHTML = connected.slice(0,6).map(cid => {
      const cn = rawNodes.find(n=>n.id===cid);
      if(!cn) return '';
      return `<div class="nb-item" data-neighbor-id="${cid}">${cn.label}</div>`;
    }).join('') || '<span class="empty-msg">연결 없음</span>';
  });

  // 더블클릭: 포커스 + 이웃만 강조
  network.on('doubleClick', params => {
    if(!params.nodes.length) return;
    network.focus(params.nodes[0], {scale:1.5, animation:{duration:400}});
  });

  // 안정화 완료
  network.on('stabilizationIterationsDone', () => network.setOptions({physics:{enabled:false}}));

  // 언어 행태 렌더링
  if(data.behavior) renderBehavior(data.behavior);

  // 검색
  document.getElementById('search').addEventListener('input', e => {
    const q = e.target.value.trim().toLowerCase();
    if(!q) { allNodes.update(rawNodes.map(n=>({id:n.id,hidden:false}))); return; }
    const matched = rawNodes.filter(n => (n.label+' '+(n.banned||'')).toLowerCase().includes(q));
    if(matched.length) {
      network.selectNodes(matched.map(n=>n.id));
      network.focus(matched[0].id, {scale:1.4, animation:true});
    }
  });

  // 뷰 필터 버튼
  document.querySelectorAll('[data-view]').forEach(btn => {
    btn.addEventListener('click', () => {
      document.querySelectorAll('[data-view]').forEach(b=>b.classList.remove('active'));
      btn.classList.add('active');
      activeView = btn.dataset.view;
      showCrossOnly = false;
      document.getElementById('btn-cross').classList.remove('active');
      applyFilter();
    });
  });

  // 교차 용어만
  document.getElementById('btn-cross').addEventListener('click', () => {
    showCrossOnly = !showCrossOnly;
    document.getElementById('btn-cross').classList.toggle('active', showCrossOnly);
    applyFilter();
  });

  // 초기화
  document.getElementById('btn-reset').addEventListener('click', () => {
    activeView = 'all';
    showCrossOnly = false;
    document.querySelectorAll('[data-view]').forEach(b=>b.classList.remove('active'));
    document.getElementById('btn-all').classList.add('active');
    document.getElementById('btn-cross').classList.remove('active');
    allNodes.update(rawNodes.map(n=>({id:n.id,hidden:false})));
    allEdges.update(rawEdges.map((e,i)=>({id:'e'+i,hidden:false})));
    network.fit();
  });

  function applyFilter() {
    rawNodes.forEach(n => {
      let hide = false;
      if(n.type === 'term') {
        const hits = n.agencyHits || {};
        if(activeView !== 'all' && !hits[activeView]) hide = true;
        if(showCrossOnly && Object.keys(hits).length < 2) hide = true;
      }
      allNodes.update([{id:n.id, hidden:hide}]);
    });

    rawEdges.forEach((e,i) => {
      let hide = false;
      const toNode = rawNodes.find(n=>n.id===e.to);
      if(toNode) {
        const toHidden = allNodes.get(e.to)?.hidden;
        if(toHidden) hide = true;
      }
      allEdges.update([{id:'e'+i, hidden:hide}]);
    });
  }

  window.network = network;
});

function buildVisNode(n) {
  const shapes = {category:'diamond', agency:'square', principle:'hexagon', term:'dot', alt:'star'};
  const borders = {category:2.5, agency:3, principle:2, term:1.2, alt:1.5};
  return {
    id: n.id,
    label: n.label,
    color: {
      background: n.type==='agency' ? n.color+'25' : n.color+(n.type==='category'?'25':'60'),
      border: n.color,
      highlight:{background:n.color+'50', border:n.color},
      hover:{background:n.color+'40', border:n.color},
    },
    size: n.size,
    font: {color:'#c9d1d9', size: n.type==='agency'?14:n.type==='category'?12:10, strokeWidth:2, strokeColor:'#0d1117'},
    borderWidth: borders[n.type] || 1.2,
    shape: shapes[n.type] || 'dot',
    _data: n,
  };
}

function buildVisEdge(e, i) {
  return {
    id:'e'+i, from:e.from, to:e.to,
    color:{color:e.color||'#30363d60', opacity:0.6},
    width: e.width || 1,
    dashes: e.type==='principle_dist',
    smooth:{type:e.type==='agency_uses'?'curvedCW':'continuous', roundness:0.2},
    arrows: e.type==='agency_uses' ? {to:{enabled:true,scaleFactor:0.5}} : undefined,
  };
}
