
// 온톨로지 컨텍스트 (OWL 파일 핵심 요약 — API 토큰 절약)
const ONTOLOGY_CONTEXT = `KRDS 행정어 온톨로지 요약 (IRI: http://krds.go.kr/ontology/uxwriting#)

[클래스]
- AdministrativeJargon: 행정어 283개 (금지 표현)
- Replacement: 권장 대체어
- Principle: 무번역·정보핵심화·심리적안전망
- Agency: 정부24·홈택스·전자가족관계등록시스템
- JargonCategory: 행정관습어(153)·전문용어(77)·과도한수식(20)·이중부정(18)·과도한경어(15)

[카테고리-원칙 매핑]
- 행정관습어, 전문용어 → 무번역 원칙 위반
- 과도한수식, 이중부정, 과도한경어 → 정보핵심화 원칙 위반

[기관별 주요 용어]
- 홈택스: 가산세(24건), 납세(16건), 부가가치세(12건), 종합소득세(10건), 원천징수(9건)
- 전가등록: 가족관계증명서(6건), 가족관계등록예규(3건), 선례(3건)
- 정부24: 급여(10건), 이의신청(4건), 상세증명서(1건)

[교차 기관 공통 용어]
- 이의신청: 정부24(4)+홈택스(1)+전가등록(5)=10건
- 분납: 정부24+홈택스+전가등록
- 귀하: 정부24+홈택스

[severity 분포]
- error: 행정관습어(153)+전문용어(68)+이중부정(18) = 239개
- warning: 과도한수식(20)+과도한경어(15) = 35개`;

const BASE_URL = (() => {
  try { return window.KRDSBasePath ? window.KRDSBasePath.siteRootPath : ''; }
  catch(e) { return ''; }
})();

let currentMode = 'ontology-query';
let abortCtrl = null;

// 모드 칩 선택
document.querySelectorAll('.chip[data-mode]').forEach(chip => {
  chip.addEventListener('click', () => {
    document.querySelectorAll('.chip[data-mode]').forEach(c => c.classList.remove('active'));
    chip.classList.add('active');
    currentMode = chip.dataset.mode;
  });
});

// 예시 질문 클릭
document.querySelectorAll('.example').forEach(ex => {
  ex.addEventListener('click', () => {
    document.getElementById('question').value = ex.textContent.trim();
    updateCharCount();
  });
});

// 글자 수
const qEl = document.getElementById('question');
qEl.addEventListener('input', updateCharCount);
function updateCharCount() {
  document.getElementById('charCount').textContent = qEl.value.length + '자';
}

// 초기화
document.getElementById('clearBtn').addEventListener('click', () => {
  qEl.value = '';
  updateCharCount();
  document.getElementById('resultCard').classList.remove('visible');
  if (abortCtrl) abortCtrl.abort();
});

// 질문 제출
document.getElementById('askBtn').addEventListener('click', askOntology);
qEl.addEventListener('keydown', e => { if (e.key === 'Enter' && (e.metaKey || e.ctrlKey)) askOntology(); });

async function askOntology() {
  const q = qEl.value.trim();
  if (!q) { qEl.focus(); return; }

  if (abortCtrl) abortCtrl.abort();
  abortCtrl = new AbortController();

  const btn = document.getElementById('askBtn');
  btn.disabled = true;

  const card = document.getElementById('resultCard');
  const text = document.getElementById('resultText');
  const status = document.getElementById('status');

  card.classList.add('visible');
  text.textContent = '';
  status.innerHTML = '<div class="dot loading"></div> AI가 온톨로지를 분석하는 중...';

  const timeoutId = setTimeout(() => {
    if (abortCtrl) abortCtrl.abort();
    status.innerHTML = '<div class="dot" style="background:#ef4444"></div> 응답 시간 초과 (15초). 다시 시도해 주세요.';
    btn.disabled = false;
  }, 15000);

  try {
    const res = await fetch(BASE_URL + '/api/generate', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({
        agencyName: 'KRDS 온톨로지',
        agencyType: '중앙행정기관',
        mode: 'guide-draft',
        samples: [
          `[온톨로지 질문 모드: ${currentMode}]\n질문: ${q}\n\n${ONTOLOGY_CONTEXT}`
        ],
        taskBrief: '온톨로지 데이터를 기반으로 질문에 정확히 답변해 주세요. 마크다운 표와 구체적 숫자를 활용하세요.',
      }),
      signal: abortCtrl.signal,
    });

    clearTimeout(timeoutId);

    if (!res.ok) {
      const msg = res.status === 429
        ? 'AI 요청 한도를 초과했습니다. 1시간 후 다시 시도해 주세요.'
        : `서버 오류 (${res.status}). 다시 시도해 주세요.`;
      status.innerHTML = `<div class="dot" style="background:#ef4444"></div> ${msg}`;
      btn.disabled = false;
      return;
    }

    const reader = res.body.getReader();
    const decoder = new TextDecoder();
    let buffer = '', accumulated = '';

    while (true) {
      const { done, value } = await reader.read();
      if (done) break;
      buffer += decoder.decode(value, { stream: true });
      const lines = buffer.split('\n');
      buffer = lines.pop();
      for (const line of lines) {
        const trimmed = line.trim();
        if (!trimmed.startsWith('data:')) continue;
        const jsonStr = trimmed.slice(5).trim();
        if (!jsonStr || jsonStr === '[DONE]') continue;
        try {
          const evt = JSON.parse(jsonStr);
          if (evt.type === 'chunk') {
            accumulated += evt.text;
            text.textContent = accumulated + '▋';
          } else if (evt.type === 'done') {
            text.textContent = accumulated;
            status.innerHTML = '<div class="dot"></div> 답변 완료';
          } else if (evt.type === 'error') {
            status.innerHTML = '<div class="dot" style="background:#ef4444"></div> AI 처리 오류';
          }
        } catch(e) {}
      }
    }
    if (accumulated) text.textContent = accumulated;
    if (!status.textContent.includes('완료')) {
      status.innerHTML = '<div class="dot"></div> 답변 완료';
    }
  } catch(e) {
    clearTimeout(timeoutId);
    if (e.name === 'AbortError') return;
    const offline = !navigator.onLine;
    status.innerHTML = `<div class="dot" style="background:#ef4444"></div> ${offline ? '오프라인 상태 — 인터넷 연결을 확인해 주세요.' : '연결 오류. 다시 시도해 주세요.'}`;
  }

  btn.disabled = false;
}
