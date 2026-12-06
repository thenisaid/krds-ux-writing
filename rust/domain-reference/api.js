import fs from 'node:fs';
function createOriginalLint(jargonDict) {

  // ─── 1. 행정어·전문용어 금지어 데이터베이스 (principles.md 2.1) ──────────────
  // Node.js: jargon-dictionary.json 자동 로드 (scripts/extract-jargon.js 로 재생성)
  // 브라우저: <script src="jargon-dictionary.js"> 또는 window.KRDS_JARGON_DICT 주입

  // 에러 메시지 금지 표현 (4.1) — jargon-dictionary.json 로드 여부와 무관하게 항상 포함
  const INLINE_JARGON = [
    { banned: '잘못 입력하셨습니다', alt: '"일치하지 않습니다" / "확인이 필요합니다"', cat: '에러 메시지' },
    { banned: '올바르지 않은 정보입니다', alt: '구체적 필드명 + 기대 형식 명시', cat: '에러 메시지' },
    { banned: '맞춤법 오류가 있는지 확인해 주세요', alt: '"결과를 찾지 못했습니다" + 검색 팁', cat: '에러 메시지' },
    { banned: '철자를 확인해 주세요', alt: '"결과를 찾지 못했습니다" + 검색 팁', cat: '에러 메시지' },
    { banned: '죄송합니다', alt: '공감 없이 건조하게 상황+행동만 제시', cat: '에러 메시지' },
    { banned: '비밀번호가 틀렸습니다', alt: '비밀번호가 일치하지 않습니다', cat: '에러 메시지' },
    { banned: '잘못 입력한 항목이 있습니다', alt: '확인이 필요한 항목이 있습니다', cat: '에러 메시지' },
  ];

  function normalizePlaceholderTildes(value) {
    return String(value || '').replace(/~/g, '').trim();
  }

  function normalizeJargonEntry(entry) {
    if (!entry || typeof entry !== 'object') return null;

    var banned = normalizePlaceholderTildes(entry.banned);
    var alt = normalizePlaceholderTildes(entry.alt);
    var cat = String(entry.cat || '').trim();

    if (!banned || !alt || !cat) return null;

    return {
      banned: banned,
      alt: alt,
      cat: cat,
      bannedRegex: buildBannedRegex(banned),
    };
  }

  function escapeRegExp(value) {
    return String(value || '').replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
  }

  function placeholderPattern(label) {
    var token = String(label || '').trim();

    if (/금액|요금|세액|가격|금전/.test(token)) {
      return '(?:\\d{1,3}(?:,\\d{3})*|\\d+)(?:\\.\\d+)?\\s*(?:원|만원|천원|억원|조원)';
    }
    if (/기간|기한|일정|시점|날짜/.test(token)) {
      return '(?:\\d{4}\\.\\d{2}~\\d{4}\\.\\d{2}|\\d{4}\\.\\d{2}(?:\\.\\d{2})?|\\d+~\\d+\\s*(?:일|개월|년)|\\d+\\s*(?:일|개월|년)(?:\\s*(?:이내|후|남음))?)';
    }
    if (/이름|명칭|기관|대상/.test(token)) {
      return '[\\uAC00-\\uD7A3A-Za-z0-9·\\s]+?';
    }

    return '[^\\n/]+?';
  }

  function buildBannedRegex(banned) {
    var placeholderRe = /\[([^\]]+)\]/g;
    if (!placeholderRe.test(banned)) return null;

    placeholderRe.lastIndex = 0;

    var source = '';
    var lastIndex = 0;
    var match;

    while ((match = placeholderRe.exec(banned)) !== null) {
      source += escapeRegExp(banned.slice(lastIndex, match.index));
      source += placeholderPattern(match[1]);
      lastIndex = match.index + match[0].length;
    }

    source += escapeRegExp(banned.slice(lastIndex));

    return new RegExp(source, 'g');
  }

  function buildJargonEntries(entries) {
    var seen = new Set();

    return entries
      .map(normalizeJargonEntry)
      .filter(function (entry) {
        if (!entry) return false;
        if (seen.has(entry.banned)) return false;
        seen.add(entry.banned);
        return true;
      });
  }

  // jargon-dictionary.json이 로드되면 INLINE_JARGON을 병합 (dedup by banned)
  const ADMIN_JARGON = (jargonDict && jargonDict.entries)
    ? buildJargonEntries([...jargonDict.entries, ...INLINE_JARGON.filter(function(e) {
        return !jargonDict.entries.some(function(d) { return d && d.banned === e.banned; });
      })])
    : buildJargonEntries([
    // 카테고리 1: 행정 관습어 (한자어·관청 은어)
    { banned: '명일까지', alt: '내일까지', cat: '행정 관습어' },
    { banned: '직접 내방하여', alt: '직접 방문하여', cat: '행정 관습어' },
    { banned: '내방하여', alt: '방문하여', cat: '행정 관습어' },
    { banned: '내방해', alt: '방문해', cat: '행정 관습어' },
    { banned: '기표 완료', alt: '등록 완료', cat: '행정 관습어' },
    { banned: '상기 사항', alt: '위 내용', cat: '행정 관습어' },
    { banned: '동 기간 내', alt: '같은 기간 안에', cat: '행정 관습어' },
    { banned: '익일까지', alt: '다음 날까지', cat: '행정 관습어' },
    { banned: '전일 기준', alt: '전날 기준', cat: '행정 관습어' },
    { banned: '교부 신청', alt: '발급 신청', cat: '행정 관습어' },
    { banned: '교부 청구', alt: '발급 요청', cat: '행정 관습어' },
    { banned: '교부서류', alt: '발급 서류', cat: '행정 관습어' },
    { banned: '귀책사유', alt: '잘못, 책임', cat: '행정 관습어' },
    { banned: '귀하', alt: '고객님, 신청인', cat: '행정 관습어' },
    { banned: '파기', alt: '삭제', cat: '행정 관습어' },
    { banned: '정보주체', alt: '(본인), 개인정보 보유 대상자', cat: '행정 관습어' },
    { banned: '피부양자', alt: '부양가족', cat: '행정 관습어' },
    { banned: '본인일부부담금', alt: '본인부담금', cat: '행정 관습어' },
    { banned: '산정특례', alt: '중증질환 본인부담 감면', cat: '행정 관습어' },
    { banned: '법정대리인', alt: '부모님 또는 후견인', cat: '행정 관습어' },
    { banned: '인우인 보증서', alt: '신원 보증서', cat: '행정 관습어' },
    { banned: '소명자료', alt: '증빙 자료', cat: '행정 관습어' },
    { banned: '변상금', alt: '손해배상금, 보상금', cat: '행정 관습어' },
    { banned: '과태료 부과', alt: '과태료 청구', cat: '행정 관습어' },
    { banned: '행정처분', alt: '행정 제재', cat: '행정 관습어' },
    { banned: '전출 신고', alt: '주소 옮김 신고', cat: '행정 관습어' },
    { banned: '경정청구', alt: '세금 환급 신청', cat: '행정 관습어' },
    { banned: '원천징수', alt: '급여에서 미리 뗀 세금', cat: '행정 관습어' },
    { banned: '연말정산', alt: '한 해 세금 정산', cat: '행정 관습어' },
    { banned: '가산세', alt: '추가 세금', cat: '행정 관습어' },
    { banned: '체납', alt: '세금·보험료 미납', cat: '행정 관습어' },
    { banned: '결손처분', alt: '세금 면제 처리', cat: '행정 관습어' },
    { banned: '예정신고', alt: '미리 신고', cat: '행정 관습어' },
    { banned: '예정고지', alt: '미리 청구', cat: '행정 관습어' },
    { banned: '부득이한 사유', alt: '불가피한 사정, 어쩔 수 없는 경우', cat: '행정 관습어' },
    { banned: '탈세제보', alt: '불법 탈세 신고', cat: '행정 관습어' },
    { banned: '신분증명서', alt: '신분증', cat: '행정 관습어' },
    { banned: '기초생활수급자', alt: '기초생활 지원 대상자', cat: '행정 관습어' },
    { banned: '차상위계층', alt: '기초생활 지원 바로 위 소득 계층', cat: '행정 관습어' },
    { banned: '수급권자', alt: '지원 대상자', cat: '행정 관습어' },
    { banned: '의료급여', alt: '의료비 지원', cat: '행정 관습어' },
    { banned: '현물지급', alt: '물품으로 지급', cat: '행정 관습어' },
    { banned: '선정기준', alt: '지원 자격', cat: '행정 관습어' },
    { banned: '취약계층', alt: '도움이 필요한 분, 어려운 형편의 가구', cat: '행정 관습어' },
    { banned: '지급개시일', alt: '지원 시작일', cat: '행정 관습어' },
    { banned: '고유식별정보', alt: '주민등록번호 (병기 설명 사용)', cat: '행정 관습어' },
    { banned: '신청간주', alt: '자동 신청 처리', cat: '행정 관습어' },
    { banned: '공시가격', alt: '정부가 발표한 기준 가격', cat: '행정 관습어' },
    { banned: '연부연납', alt: '분할 납부', cat: '행정 관습어' },
    { banned: '납부유예', alt: '납부 연기, 나중에 내기', cat: '행정 관습어' },
    { banned: '과세이연', alt: '세금 납부 미루기', cat: '행정 관습어' },
    { banned: '국선대리인', alt: '무료 세무 대리인', cat: '행정 관습어' },
    { banned: '자활', alt: '자립, 스스로 살아가기', cat: '행정 관습어' },

    // 카테고리 3: 외래어·전문 용어
    { banned: '행태정보', alt: '행동 패턴 정보, 브라우징 기록', cat: '전문 용어' },
    { banned: '디스클로저', alt: '접기·펼치기', cat: '전문 용어' },
    { banned: '코치마크', alt: '초보자 안내 표시', cat: '전문 용어' },
    { banned: '플로팅 버튼', alt: '떠 있는 버튼, 빠른 버튼', cat: '전문 용어' },
    { banned: '아카이브', alt: '자료실, 기록 보관소', cat: '전문 용어' },
    { banned: '레거시', alt: '기존 시스템, 이전 방식', cat: '전문 용어' },
    { banned: 'API 연동', alt: '시스템 연결', cat: '전문 용어' },
    { banned: '임의비급여', alt: '보험 미적용 비용', cat: '전문 용어' },
    { banned: '요양급여', alt: '의료비 지원, 건강보험 혜택', cat: '전문 용어' },
    { banned: '전자바우처', alt: '전자 서비스 이용권, 복지카드', cat: '전문 용어' },
    { banned: '수탁자', alt: '위탁 업체', cat: '전문 용어' },
    { banned: '파생상품', alt: '선물·옵션 등 파생금융상품', cat: '전문 용어' },

    // 카테고리 5: 과도한 경어
    { banned: '하시기 바랍니다', alt: '해 주세요', cat: '과도한 경어' },
    { banned: '하여 주시기 바랍니다', alt: '해 주세요', cat: '과도한 경어' },
    { banned: '하시길 권장드립니다', alt: '하세요 / 하는 것을 권합니다', cat: '과도한 경어' },
    { banned: '해 주시어 감사합니다', alt: '해 주셔서 감사합니다', cat: '과도한 경어' },
    { banned: '하실 수 있으십니다', alt: '하실 수 있습니다', cat: '과도한 경어' },
    { banned: '이용해 주시면 감사하겠습니다', alt: '이용해 주세요', cat: '과도한 경어' },
    { banned: '문의하여 주시기 바랍니다', alt: '문의해 주세요', cat: '과도한 경어' },
    { banned: '되오니 양지하여 주시기 바랍니다', alt: '이오니 참고해 주세요', cat: '과도한 경어' },
    { banned: '드리오니', alt: '드리니', cat: '과도한 경어' },
    { banned: '협조를 부탁드리오며', alt: '협조 부탁드립니다', cat: '과도한 경어' },
    { banned: '하여야 합니다', alt: '해야 합니다 / 하세요', cat: '과도한 경어' },
    { banned: '제출하시기 바랍니다', alt: '제출하세요', cat: '과도한 경어' },
    { banned: '확인하시기 바랍니다', alt: '확인하세요', cat: '과도한 경어' },
    { banned: '갈음할 수 있습니다', alt: '대신합니다', cat: '행정 관습어' },
    { banned: '한 것으로 간주됩니다', alt: '한 것으로 봅니다', cat: '행정 관습어' },
    { banned: '이행하지 아니한 경우에는', alt: '하지 않으면', cat: '이중 부정' },

    // 에러 메시지 금지 표현 (4.1)
    { banned: '잘못 입력하셨습니다', alt: '"일치하지 않습니다" / "확인이 필요합니다"', cat: '에러 메시지' },
    { banned: '올바르지 않은 정보입니다', alt: '구체적 필드명 + 기대 형식 명시', cat: '에러 메시지' },
    { banned: '맞춤법 오류가 있는지 확인해 주세요', alt: '"결과를 찾지 못했습니다" + 검색 팁', cat: '에러 메시지' },
    { banned: '철자를 확인해 주세요', alt: '"결과를 찾지 못했습니다" + 검색 팁', cat: '에러 메시지' },
    { banned: '죄송합니다', alt: '공감 없이 건조하게 상황+행동만 제시', cat: '에러 메시지' },
    { banned: '비밀번호가 틀렸습니다', alt: '비밀번호가 일치하지 않습니다', cat: '에러 메시지' },
    { banned: '잘못 입력한 항목이 있습니다', alt: '확인이 필요한 항목이 있습니다', cat: '에러 메시지' },
  ]);

  const ADMIN_JARGON_MATCH_ORDER = ADMIN_JARGON.slice().sort(function (a, b) {
    return b.banned.length - a.banned.length;
  });

  // ─── 2. 패턴 기반 규칙 ───────────────────────────────────────────────────────

  const PATTERN_RULES = [

    // 이중 피동형
    {
      id: 'double-passive',
      name: '이중 피동형',
      severity: 'error',
      pattern: /되어지다|받아지다|되어져|받아져|되어지|받아지/g,
      message: (match) => `이중 피동형 "${match}" — "되다" 또는 능동형으로 교체하세요.`,
      alt: '"처리됩니다", "완료됩니다" 등 단순 피동형 사용',
    },

    // 과잉 존칭 (-시- 남용)
    {
      id: 'excessive-honorific',
      name: '과잉 존칭',
      severity: 'warning',
      pattern: /처리되시겠습니다|완료되시겠습니다|진행되시겠습니다|발송되시겠습니다|입력되시면|확인되시면|[\uac00-\ud7a3\w]{1,5}되시[\uac00-\ud7a3\w]{0,5}겠습니다/g,
      message: (match) => `과잉 존칭 "${match}" — 주어를 명확히 하고 "-시-"를 제거하세요.`,
      alt: '"처리됩니다", "완료됩니다"',
    },

    // 주관적 부사
    {
      id: 'subjective-adverb',
      name: '주관적 부사',
      severity: 'warning',
      // 빠르게(?!\s*\S*하려면): 절차 안내 문맥 ("빠르게 처리하려면 ~하세요") 면제
      pattern: /빠르게(?!\s*\S*하려면)|빠른|신속하게|신속히|간편하게|간편한|쉽게|쉬운|편리하게|편리한|안전하게|안전한|정확하게|편하게/g,
      message: (match) => `주관적 부사 "${match}" — 수치 또는 구체적 사실로 대체하세요.`,
      alt: '"3초 안에", "2단계로", "99.9% 정확도" 등 수치 기반 표현',
    },

    // 금지 문자 패턴
    {
      id: 'forbidden-char-excl',
      name: '금지 문자: 느낌표 연속',
      severity: 'error',
      pattern: /!{2,}/g,
      message: () => '느낌표 2개 이상(!!) — 단일 느낌표 또는 제거하세요. 오류 메시지에는 느낌표 금지.',
      alt: '느낌표 제거 또는 1개만 사용',
    },
    {
      id: 'forbidden-char-tilde',
      name: '금지 문자: 물결표(~)',
      severity: 'warning',
      pattern: /~/g,
      message: () => '물결표(~) — "부터", "까지", "-" 또는 구체적 표현으로 대체하세요.',
      alt: '"5만원부터 10만원까지", "5-10만원"',
    },
    {
      id: 'forbidden-char-mandatory',
      name: '금지 표현: (필수)',
      severity: 'warning',
      pattern: /\(필수\)/g,
      message: () => '"(필수)" — 별표(*)와 범례("*필수 항목") 패턴으로 대체하거나 레이블 디자인으로 표현하세요.',
      alt: '레이블 옆 * 표시 + 페이지 하단 "* 필수 입력 항목" 안내',
    },
    {
      id: 'forbidden-char-note',
      name: '금지 문자: 참고 기호(※)',
      severity: 'warning',
      pattern: /※/g,
      message: () => '"※" — "참고:", "주의:", "[안내]" 등 일상어 레이블로 대체하세요.',
      alt: '"참고:", "주의:", "안내:"',
    },

    // 이중 부정
    {
      id: 'double-negative',
      name: '이중 부정',
      severity: 'error',
      // 한국어에서 실제로 자주 쓰이는 이중 부정 템플릿만 잡아 과검출을 줄인다.
      // 선두 반복에 상한(40)을 둔 것은 공백 없는 긴 입력의 O(n²) 재시도를 막기 위함.
      pattern: /(?:[\uac00-\ud7a3A-Za-z0-9_-]{1,40}지\s*않(?:으면|는다면?)\s*안\s*(?:됩(?:니다|니까)?|된다|되다|됨|돼요|돼)|없지\s*않(?:습니다|는다|다)|미비하지\s*않(?:으면|습니다|다)|불가능하지\s*않(?:습니다|다))/g,
      message: (match) => `이중 부정 "${match.substring(0,30)}..." — 긍정문으로 전환하세요.`,
      alt: '"모두 준비되면 신청할 수 있습니다" 등 긍정문 사용',
    },

    // 오류 메시지 단독 금지 (연속 패턴은 한 번만 카운트)
    {
      id: 'standalone-error-retry',
      name: '에러 메시지: 단독 재시도 요청',
      severity: 'warning',
      // 재시도 단독 요청 + 원인 없는 오류 문장을 하나의 패턴으로 묶어 중복 억제
      pattern: /(?:오류가 발생했습니다\.\s*(?:다시 시도해 주세요\.)?|시스템 오류입니다\.\s*(?:다시 시도해 주세요\.)?|잠시 후 다시 시도해 주세요\.|(?<!(?:오류가 발생했습니다|시스템 오류입니다)\.\s*)다시 시도해 주세요\.)/g,
      message: (match) => `에러 메시지 금지 표현 — 3단 구조(상황+원인+행동)로 대체하세요.`,
      alt: '1단(상황) + 2단(원인) + 3단(행동) 구조',
    },

    // ERROR 코드 단독 노출
    {
      id: 'error-code-standalone',
      name: '에러 코드 단독 노출',
      severity: 'error',
      pattern: /ERROR\s*\d+/gi,
      message: (match) => `에러 코드 "${match}" 단독 노출 — 1단(상황 설명)으로 대체하고 코드는 괄호 병기.`,
      alt: '"파일을 올리지 못했습니다. (오류 코드: 4023)"',
    },

    // 명사 체인 (14자 이상 수식어)
    {
      id: 'noun-chain',
      name: '과도한 명사 체인',
      severity: 'info',
      // 상한(80)은 공백 없는 긴 입력의 O(n²) 재시도를 막기 위함.
      pattern: /[\uac00-\ud7a3·]{14,80}(이|을|를|의|에|으로|로|와|과|이다|합니다)/g,
      message: (match) => `명사 체인 의심 "${match.substring(0,20)}..." — 동사 구조로 풀어쓰세요.`,
      alt: '"UI를 만드는 기본 재료입니다" 등 동사 구조 사용',
    },

    // 번역투: ~에 대한/에 대하여 명사 수식 (일본어·영어 번역 잔재)
    {
      id: 'translation-artifact',
      name: '번역투 표현',
      severity: 'warning',
      // "~에 대한 안내", "~에 대하여 설명" 등 (선두 상한 40: O(n²) 재시도 방지)
      // 단, FAQ·영문 단어 바로 뒤 레이블성 표현은 면제
      pattern: /[가-힣A-Za-z0-9]{2,40}에\s*대한\s*[가-힣]{2,}|[가-힣A-Za-z0-9]{2,40}에\s*대하여/g,
      message: (match) => `번역투 "${match}" — 동사 구조로 바꾸세요.`,
      alt: '"~을 안내합니다", "~를 설명합니다" 등 직접 서술 구조',
    },

    // 일본어 관청 번역투: ~를 실시하다/도모하다/에 즈음하여
    {
      id: 'japanese-translation',
      name: '일본어 번역투',
      severity: 'warning',
      pattern: /을\s*실시하|를\s*실시하|을\s*도모하|를\s*도모하|에\s*즈음하여|을\s*강구하|에\s*임하여|에\s*관한\s*건/g,
      message: (match) => `일본어 번역투 "${match}" — 직접 서술형으로 바꾸세요.`,
      alt: '"~합니다", "~를 추진합니다" 등 자연스러운 한국어 표현',
    },

    // 명사화 남용: -화/-성/-적 과도한 추상화 (GOV.UK·국어원 공통 지적)
    {
      id: 'over-nominalization',
      name: '명사화 남용',
      severity: 'info',
      // "-화를", "-성을", "-적인" 이 명사 뒤에 오는 패턴 (선두 상한 40: O(n²) 재시도 방지)
      pattern: /[가-힣]{2,40}화를\s|[가-힣]{2,40}화가\s|[가-힣]{2,40}화에\s|[가-힣]{2,40}성을\s확보|[가-힣]{2,40}성이\s요구|[가-힣]{2,40}적인\s[가-힣]/g,
      message: (match) => `명사화 남용 "${match}" — 동사 구조로 풀어쓰세요.`,
      alt: '"~을 확보합니다", "~이 필요합니다" 등 동사형 표현',
    },

    // 에러 메시지: 행동 지침 누락 (GOV.UK·NARA 3단 구조 기준)
    // 에러성 키워드로 끝나는 문장 → 같은 줄에 행동 지침("하세요" 등)이 없을 때
    {
      id: 'error-no-action',
      name: '에러 메시지: 행동 지침 누락',
      severity: 'error',
      // 에러 키워드 + "습니다/됩니다" + 마침표 → 같은 줄에서 마침표 뒤 160자 내에 행동 지침 없으면 감지
      // 같은 줄에 "하세요/해 주세요/바랍니다" 등이 있으면 면제 (부정 전방탐색)
      // 면제 창은 두 가지다.
      //  (가) 기존: 마침표 없는 같은 문장 120자 (동작 변경 없음 — 새 이슈가 생기지 않게 목록·범위를 그대로 둔다).
      //  (나) 신규: 문장 경계(. 。)를 넘어 최대 160자. 에러 문장 뒤에 원인 문장이 한 번 더 오고
      //       그 뒤에 버튼 라벨("[간편인증으로 다시 시도하기]")이 오는 좋은 메시지가 오탐이던 문제를 막는다.
      //       표의 이웃 셀(| · <td> · </td> · <th> · </th> · <tr> · </tr>)은 넘지 않는다 — 행동이 없는
      //       Before 셀이 이웃 After 셀의 "다시 시도해 주세요" 덕에 면제되면 정당한 지적이 사라진다.
      //       창 크기를 160자로 고정해 줄 길이에 비례해 느려지지 않게 한다(줄 끝 \n 도 넘지 않는다).
      //       (나)에서만 시도하·다시 시도·재시도·하기] (재시도 안내와 버튼 라벨 [~하기])를 행동 표현으로 본다.
      pattern: /(?:오류|실패|불가능|처리할 수 없|등록할 수 없|확인할 수 없|만료|초과|완료되지 않|처리되지 않|되지 않았)[^.。\n]*?(?:습니다|됩니다|입니다)[.。](?!(?:[^.。\n]{0,120})(?:하세요|해 주세요|해주세요|바랍니다|하시기 바랍니다|눌러|선택하|입력하)|(?:(?!\||<\/?t[dhr]\b)[^\n]){0,160}?(?:하세요|해 주세요|해주세요|바랍니다|하시기 바랍니다|눌러|선택하|입력하|시도하|다시 시도|재시도|하기\]))/g,
      message: () => '에러 메시지에 행동 지침("~하세요")이 없습니다. 상황+원인+행동 3단 구조로 완성하세요.',
      alt: '"파일 크기가 초과되었습니다. 5MB 이하로 줄여 다시 업로드해 주세요."',
    },

    // 슬래시 병렬 나열: "신청/이수", "신고/납부" 등 (GOV.UK: 슬래시 대신 "또는"/"과" 권고)
    {
      id: 'slash-parallel',
      name: '슬래시 병렬 나열',
      severity: 'warning',
      pattern: /[가-힣]{1,8}\/[가-힣]{1,8}/g,
      message: (match) => `슬래시 병렬 "${match}" — "또는"/"과"/"및"으로 풀어쓰세요.`,
      alt: '"신청 또는 이수", "신고 및 납부" 등 명확한 접속사 사용',
    },

    // 불명확 링크 텍스트: "바로가기>", "여기를 클릭" (GOV.UK·WCAG 2.4.6)
    {
      id: 'ambiguous-link-text',
      name: '불명확 링크 텍스트',
      severity: 'warning',
      pattern: /바로가기\s*[>\)»]|(?:여기|클릭)\s*(?:를|을)\s*(?:클릭|눌러)/g,
      message: (match) => `불명확 링크 텍스트 "${match}" — 링크 대상을 구체적으로 명시하세요.`,
      alt: '"민원 신청하기", "서류 다운로드" 등 목적지를 설명하는 텍스트 사용',
    },

    // 안내·에러 메시지에 느낌표: 공공 서비스에 부적절 (국어원·GOV.UK)
    {
      id: 'exclamation-in-guidance',
      name: '안내 메시지에 느낌표',
      severity: 'warning',
      pattern: /(?:입력하세요|확인하세요|선택하세요|시도하세요|신청하세요|이용하세요)[!！]/g,
      message: (match) => `"${match}" — 공공 서비스 안내에 느낌표는 부적절합니다.`,
      alt: '느낌표 제거하고 마침표 사용',
    },

    // 한국어 UI 내 영문 단독 레이블: COMING SOON, NEW, HOT 등 미번역 (무번역 원칙)
    {
      id: 'english-only-label',
      name: '영문 단독 레이블',
      severity: 'error',
      // 3자 이상 연속 대문자 단어 (URL·약어 예외: GNB, UX, ID, ERROR, HTML, CSS 등 2자 이하 또는 알려진 약어 제외)
      // 단, 코드·파일명 맥락("ERROR 404") 제외 — ERROR는 error-code-standalone이 별도 처리
      // KRDS/KWCAG: 정부 공식 디자인 시스템·접근성 지침의 고유명사 — 번역 대상 아님 (제품/표준 이름)
      // JSON: 데이터 형식 이름이라 번역 대상이 아니다 (JSONL 같은 더 긴 단어는 \b 로 계속 잡는다).
      // CASE: '사례 번호 체계' 이름("CASE 12", "CASE 묶음", "CASE 번호", "CASE 시작점")일 때만 제외한다.
      //       뒤따르는 말이 이 문맥이 아니면(CASE입니다, SHOWCASE, COMING SOON 등) 계속 잡는다.
      pattern: /\b(?!ERROR|HTML|CSS|URL|PDF|UX|UI|API|GNB|LNB|FAQ|KRDS\b|KWCAG\b|NEW(?:\s|$)|HOT(?:\s|$)|ID\b|JSON\b|CASE(?=\s*(?:\d|묶음|번호|시작점)))[A-Z]{4,}(?:\s+[A-Z]{3,})*\b/g,
      message: (match) => `영문 단독 표기 "${match}" — 한국어로 번역하거나 병기하세요.`,
      alt: '"출시 예정", "신규", "인기" 등 한국어 레이블 사용',
    },

    // 문장 길이: 60자 초과 단일 문장 (국어원 구어적 문서 60자, 공문서 70자 기준)
    // ※ PATTERN_RULES는 줄 단위 적용 — 마침표 없이 이어지는 긴 구문을 감지
    {
      id: 'long-sentence',
      name: '과도하게 긴 문장',
      severity: 'info',
      // 마침표 없이 60자 이상 이어지는 한글+공백 연속 구문
      pattern: /[가-힣][가-힣\s,·]{58,}[가-힣]/g,
      message: (match) => `긴 문장 (${match.length}자) — 국어원 권고 60~70자 이내로 분리하세요.`,
      alt: '한 문장에 하나의 정보만 담고, 긴 문장은 두 문장으로 분리하세요.',
    },
  ];

  // ─── 2.5. 기관 특화 규칙 (Phase 3 — agency 옵션으로 활성화) ────────────────

  /**
   * 기관별 특화 PATTERN_RULES — agency 옵션에 따라 선택적 적용
   * agency: 'hometax' | 'efamily' | 'jeongbu24' | null (미설정 시 적용 안 함)
   */
  var AGENCY_RULES = {
    hometax: [
      // 홈택스: 세금 전문어 설명 없이 단독 사용 시 안내 요청
      {
        id: 'hometax-tax-jargon',
        name: '세금 전문용어 미설명',
        severity: 'warning',
        // 가산세·원천징수·예정신고 등을 설명 없이 단독 사용
        pattern: /가산세|원천징수(?!\s*란|\s*이란|\s*는\s*)|예정신고(?!\s*란|\s*이란)|세액공제(?!\s*란|\s*이란)/g,
        message: (match) => `세금 전문어 "${match}" — 첫 등장 시 괄호로 설명을 추가하세요.`,
        alt: '"원천징수(급여에서 미리 공제하는 세금)"처럼 첫 사용 시 설명 병기',
      },
    ],
    efamily: [
      // 전가등록: 법원 내부 행정어
      {
        id: 'efamily-court-jargon',
        name: '법원 내부 행정어',
        severity: 'error',
        pattern: /가족관계등록예규|등록선례|(?:등록|판결)\s*선례|^선례|촉탁\s*신청|친족관계(?!\s*증명)|준호적/g,
        message: (match) => `법원 내부 용어 "${match}" — 시민이 이해하기 어렵습니다. 쉬운 말로 풀어쓰세요.`,
        alt: '"가족관계 등록 규정", "법원이 알려주는 판례" 등 풀어쓰기',
      },
    ],
    jeongbu24: [
      // 정부24: 복잡한 서비스 연계 표현
      {
        id: 'jeongbu24-link-jargon',
        name: '정부24 연계 전문어',
        severity: 'info',
        pattern: /연계\s*서비스|부처\s*연계|행정\s*공유|정보\s*연계/g,
        message: (match) => `연계 전문어 "${match}" — 사용자 관점의 혜택으로 바꾸세요.`,
        alt: '"바로 연결", "함께 이용 가능" 등 혜택 중심 표현',
      },
    ],
  };

  // ─── 2.6. 자동 적용 안전성 판별 ────────────────────────────────────────────

  /**
   * alt(대안) 문구가 텍스트에 그대로 삽입해도 안전한 "단순 1:1 치환"인지 판별합니다.
   * 행정어 사전(290개) 감사 결과, 대다수는 단순 치환("명일까지"→"내일까지")이지만
   * 일부는 복합 안내문("환급금: [금액]"→"환급 결정 완료 / 예상 입금일 확인 + ...")이라
   * 그대로 삽입하면 문장이 깨진다. PATTERN_RULES의 alt는 전부 예시 나열형
   * (예: '"처리됩니다", "완료됩니다" 등 단순 피동형 사용')이라 원천적으로 삽입 불가.
   * 이 함수는 "적용" 가능 여부만 판별하고, 실제 텍스트 교체(undo-safe 방식)는
   * 확장의 content.js(브라우저 DOM IIFE, 별도 스크립트)에서 담당한다
   * (2026-08-20, TODO-026 — accept 액션 undo-safety 검증 후 도입).
   */
  function isSimpleReplacement(alt) {
    if (typeof alt !== 'string' || !alt) return false;
    if (alt.length > 20) return false;
    // "/", "+"는 이 사전에서 복수 대안·복합 단계를 나열할 때만 쓰인다.
    // "—"(em dash)와 괄호는 "왜/어떻게 쓰는지"를 덧붙이는 설명용으로 쓰인다.
    // ","도 이 사전에서 거의 전부 "고객님, 신청인"처럼 복수 대안을 나열하는
    // 용도로만 쓰인다(18개 항목 감사로 확인, 2026-08-20 codex 리뷰) — 콤마가
    // 있으면 텍스트에 그대로 넣었을 때 "고객님, 신청인"처럼 어색한 나열이 그대로
    // 삽입되어 완성된 대체 문구가 아니게 된다.
    if (/[/+—(),]/.test(alt)) return false;
    if (/\n/.test(alt)) return false;
    return true;
  }

  // ─── 3. 린팅 핵심 함수 ──────────────────────────────────────────────────────

  /**
   * 텍스트를 린팅합니다.
   * @param {string} text - 검사할 텍스트
   * @param {object} options
   * @param {boolean} options.checkAdminJargon - 행정어 검사 여부 (기본 true)
   * @param {boolean} options.checkPatterns - 패턴 검사 여부 (기본 true)
   * @param {string|null} options.agency - 기관 특화 규칙 활성화 ('hometax'|'efamily'|'jeongbu24'|null)
   * @param {string} options.minSeverity - 최소 심각도 필터 ('error'|'warning'|'info')
   * @returns {LintResult}
   */
  /**
   * <script>...</script>, <!DOCTYPE ...>, 마크다운 펜스드/인라인 코드 구간을
   * 같은 길이의 공백으로 치환합니다. 줄바꿈은 보존해 line/col이 그대로 유지됩니다.
   * 이 구간은 코드·파일명·ID이지 사용자에게 보이는 문구가 아니므로 검사 대상에서 제외합니다.
   */
  // 마스킹 치환 문자 — 공백을 쓰면 long-sentence 규칙의 허용 문자([가-힣\s,·])와
  // 겹쳐 마스킹된 구간 양옆의 무관한 한글 구절이 하나의 긴 문장으로 오탐된다.
  // String.fromCharCode(0)(NUL)은 어떤 PATTERN_RULES 문자 클래스에도 속하지
  // 않아 안전하게 끊어준다. 소스에 리터럴 NUL 바이트를 직접 넣으면 grep/file
  // 등 텍스트 도구가 파일을 바이너리로 오인하므로 런타임에 생성한다
  // (2026-08-19 codex 리뷰에서 발견).
  var MASK_CHAR = String.fromCharCode(0);

  // 여는 표지마다 정규식으로 닫는 표지를 다시 찾으면, 닫는 표지가 없는 열림이
  // 길게 반복될 때 모든 시작점에서 끝까지 재탐색해 O(n²)이 된다(`<!--` 2.5만 번
  // 약 0.8초). 닫는 표지를 못 찾으면 그 뒤의 열림도 못 찾으므로 즉시 멈춘다.
  // 닫히지 않은 열림은 마스킹하지 않는다: 마크다운에서 문장 중간의 `<!--` 하나가
  // 이후 본문 전체를 가려 린트가 통째로 사라지는 쪽이 더 위험하다.
  // findEnd(str, from)는 닫는 표지 끝 위치(없으면 -1)를 반환한다.
  function maskPairs(str, openRe, findEnd) {
    var out = [];
    var last = 0;
    var m;
    openRe.lastIndex = 0;
    while ((m = openRe.exec(str)) !== null) {
      var end = findEnd(str, m.index + m[0].length);
      if (end < 0) break;
      out.push(str.slice(last, m.index), str.slice(m.index, end).replace(/[^\n]/g, MASK_CHAR));
      last = end;
      openRe.lastIndex = end;
    }
    out.push(str.slice(last));
    return out.join('');
  }

  // HTML 주석 <!-- ... --> (렌더되지 않는 개발자 메모)
  // 닫는 표지 탐색을 여는 표지 안쪽(`<!`의 뒤)부터 시작해 HTML5의 빈 주석
  // `<!-->`, `<!--->`를 즉시 닫힌 것으로 처리한다 — 그렇지 않으면 뒤쪽 본문의
  // 다음 `-->`까지 가려진다.
  function maskHtmlComments(text) {
    return maskPairs(text, /<!--/g, function (str, from) {
      var i = str.indexOf('-->', from - 2);
      return i < 0 ? -1 : i + 3;
    });
  }

  // <style ...> ... </style > (CSS 셀렉터·주석은 사용자에게 보이는 문구가 아님)
  var STYLE_CLOSE_RE = /<\/style\s*>/gi;
  function maskStyleBlocks(text) {
    return maskPairs(text, /<style\b/gi, function (str, from) {
      var gt = str.indexOf('>', from);
      if (gt < 0) return -1;
      STYLE_CLOSE_RE.lastIndex = gt + 1;
      var c = STYLE_CLOSE_RE.exec(str);
      return c ? c.index + c[0].length : -1;
    });
  }

  // data-lint-ignore 속성이 붙은 HTML 요소 전체(여는 태그 ~ 짝이 맞는 닫는 태그)를
  // 마스킹한다. 가이드 사이트의 Before/After 예시처럼 '의도된 나쁜 문구'를 린트에서
  // 제외하는 명시적 표시 방식이다. 속성 값(이유 문자열)은 선택이며 비어 있어도 된다.
  //
  // 정규식으로 짝을 찾으면 같은 태그가 중첩된 입력(<div> 안 <div>)을 못 맞추고, 닫히지
  // 않은 열림이 반복되면 O(n²)이 된다. 그래서 문자열을 한 번만 훑어 태그를 토큰화하고,
  // 태그 이름별 스택으로 짝을 맞춘다(전체 O(n)). 정책은 주석·<style> 마스킹과 같다:
  //  - 짝을 못 찾으면 마스킹하지 않는다(린트가 통째로 사라지는 사고 방지).
  //  - void 요소(<br> 등)와 self-closing(<x />)은 내용이 없으므로 대상이 아니다.
  //  - 태그 파싱이 EOF까지 닫히지 않으면(`>` 없음·닫히지 않은 따옴표) 그 뒤는 훑지
  //    않는다: 시작점마다 끝까지 재탐색하는 O(n²)을 막고, 덜 마스킹하는 쪽이 안전하다.
  // 코드 펜스·인라인 코드·주석은 이 함수보다 먼저 마스킹되므로, 그 안의 예시 속성은
  // 토큰으로 보이지 않아 본문을 가리지 못한다.
  var IGNORE_ATTR = 'data-lint-ignore';
  var VOID_ELEMENTS = {
    area: 1, base: 1, br: 1, col: 1, embed: 1, hr: 1, img: 1, input: 1,
    link: 1, meta: 1, param: 1, source: 1, track: 1, wbr: 1
  };

  function isAsciiLetter(c) { return (c >= 65 && c <= 90) || (c >= 97 && c <= 122); }
  function isTagNameChar(c) { return isAsciiLetter(c) || (c >= 48 && c <= 57) || c === 45; }
  function isHtmlSpace(c) { return c === 32 || c === 9 || c === 10 || c === 12 || c === 13; }

  // 여는 태그를 파싱한다. 반환: { end, selfClosing, ignore } 또는 null(EOF까지 안 닫힘).
  // i는 태그 이름 직후 위치.
  function parseOpenTagTail(str, i) {
    var n = str.length;
    var ignore = false;
    while (i < n) {
      var c = str.charCodeAt(i);
      if (isHtmlSpace(c)) { i += 1; continue; }
      if (c === 62) return { end: i + 1, selfClosing: false, ignore: ignore };
      if (c === 47) {
        if (str.charCodeAt(i + 1) === 62) return { end: i + 2, selfClosing: true, ignore: ignore };
        i += 1;
        continue;
      }
      // 속성 이름
      var ns = i;
      while (i < n) {
        c = str.charCodeAt(i);
        if (isHtmlSpace(c) || c === 47 || c === 62 || c === 61) break;
        i += 1;
      }
      if (i === ns) { i += 1; continue; } // 이름 없이 '=' 로 시작하는 비정상 입력
      if (str.slice(ns, i).toLowerCase() === IGNORE_ATTR) ignore = true;
      while (i < n && isHtmlSpace(str.charCodeAt(i))) i += 1;
      if (str.charCodeAt(i) !== 61) continue;
      i += 1;
      while (i < n && isHtmlSpace(str.charCodeAt(i))) i += 1;
      c = str.charCodeAt(i);
      if (c === 34 || c === 39) {
        var q = str.indexOf(c === 34 ? '"' : "'", i + 1);
        if (q < 0) return null;
        i = q + 1;
      } else {
        while (i < n) {
          c = str.charCodeAt(i);
          if (isHtmlSpace(c) || c === 62) break;
          i += 1;
        }
      }
    }
    return null;
  }

  function maskIgnoredElements(text) {
    if (!/data-lint-ignore/i.test(text)) return text;
    var n = text.length;
    var stacks = Object.create(null); // 태그 이름 → 열린 태그 스택 [{ start, ignore }]
    var ranges = [];
    var i = text.indexOf('<');
    while (i >= 0 && i < n) {
      var next = i + 1;
      var closing = text.charCodeAt(next) === 47;
      var ns = closing ? next + 1 : next;
      if (isAsciiLetter(text.charCodeAt(ns))) {
        var ne = ns + 1;
        while (ne < n && isTagNameChar(text.charCodeAt(ne))) ne += 1;
        var after = text.charCodeAt(ne);
        // 이름 직후가 공백·'/'·'>' 가 아니면(`<https://…>` 자동 링크 등) 태그로 보지 않는다.
        if (isHtmlSpace(after) || after === 47 || after === 62) {
          var name = text.slice(ns, ne).toLowerCase();
          if (closing) {
            var gt = text.indexOf('>', ne);
            if (gt < 0) break;
            var st = stacks[name];
            if (st && st.length) {
              var open = st.pop();
              if (open.ignore) ranges.push([open.start, gt + 1]);
            }
            next = gt + 1;
          } else {
            var tail = parseOpenTagTail(text, ne);
            if (!tail) break;
            if (!tail.selfClosing && !VOID_ELEMENTS[name]) {
              (stacks[name] || (stacks[name] = [])).push({ start: i, ignore: tail.ignore });
            }
            next = tail.end;
          }
        }
      }
      i = text.indexOf('<', next);
    }
    if (!ranges.length) return text;
    // 짝은 닫는 순서(안쪽 먼저)로 나오므로 시작 위치로 정렬한 뒤, 이미 바깥 범위에
    // 포함된 안쪽 범위는 건너뛰어 같은 글자를 두 번 치환하지 않는다.
    ranges.sort(function (a, b) { return a[0] - b[0] || b[1] - a[1]; });
    var out = [];
    var last = 0;
    for (var r = 0; r < ranges.length; r += 1) {
      var s = ranges[r][0];
      var e = ranges[r][1];
      if (e <= last) continue;
      out.push(text.slice(last, s), text.slice(s, e).replace(/[^\n]/g, MASK_CHAR));
      last = e;
    }
    out.push(text.slice(last));
    return out.join('');
  }

  function maskNonProseRegions(text) {
    var maskRanges = function (str, regex) {
      return str.replace(regex, function (match) {
        return match.replace(/[^\n]/g, MASK_CHAR);
      });
    };
    // 닫는 태그 앞 공백 허용 (</script >)
    text = maskRanges(text, /<script\b[^>]*>[\s\S]*?<\/script\s*>/gi);
    text = maskRanges(text, /<!DOCTYPE[^>]*>/gi);
    text = maskFencedCodeBlocks(text);
    // 인라인 코드 스팬: N개 백틱으로 열고 정확히 같은 개수로 닫음 (줄바꿈 포함
    // 가능, 스팬 내부에 더 짧은 백틱 런이 있어도 안전). CommonMark은 여는
    // 백틱 개수와 정확히 같은 개수로만 닫히므로, 닫는 런의 앞뒤 모두에
    // 백틱이 더 있으면 안 된다 — 뒤쪽만 확인하면 3개 이상 이어진 백틱 런
    // 안에서 앞쪽 한 글자를 "내용"으로 흡수해 다른 조합으로 재시도하다
    // 결국 닫히는 걸로 잘못 인식한다 (2026-08-19 6차 codex 리뷰에서 발견).
    text = maskRanges(text, /(`+)[\s\S]*?(?<!`)\1(?!`)/g);
    // HTML 주석·<style>은 코드 펜스·인라인 코드 뒤에 처리한다: 코드 안의 예시
    // `<!--`가 본문의 `-->`와 짝지어져 그 사이 본문을 가리는 사고를 막기 위함.
    // (CommonMark에서도 코드 스팬이 raw HTML보다 우선한다.)
    text = maskHtmlComments(text);
    text = maskStyleBlocks(text);
    // 가장 마지막: 코드·주석·<style> 안의 예시 태그가 먼저 지워진 뒤에 짝을 맞춘다.
    text = maskIgnoredElements(text);
    return text;
  }

  // 리스트 항목("- ", "1. " 등)이나 블록인용("> ")으로 시작하는 줄에서 그
  // 컨테이너 표시를 제거한 나머지로 펜스 여부를 판정한다. 그렇지 않으면
  // 리스트/인용 안에 중첩된 펜스의 여는 줄을 못 찾아 실제로는 닫는 펜스인
  // 줄을 새 여는 펜스로 오인해, 그 뒤 실제 문구가 EOF까지 통째로 마스킹될
  // 수 있다 (2026-08-19 5차 codex 리뷰).
  var CONTAINER_PREFIX_RE = /^(?:[ \t]{0,3}>[ \t]?)+|^[ \t]{0,3}(?:[-*+]|\d{1,9}[.)])[ \t]+/;
  function stripContainerPrefix(line) {
    var m = CONTAINER_PREFIX_RE.exec(line);
    return m ? line.slice(m[0].length) : line;
  }

  // 알려진 한계 (2026-08-19/20 codex 리뷰, 6~8차에서 발견 — 의도적으로 미수정):
  // 이스케이프된 백틱(\`), 인용문+리스트 복합 중첩 컨테이너, 중첩 리스트의
  // 닫는 펜스 들여쓰기, 그리고 한 줄짜리 인라인 코드 스팬으로 시작하는
  // 문단(예: "```TODO``` 귀하")이 펜스 여는 줄로 오인식되는 경우는 정확히
  // 처리하지 못한다. 이 저장소의 실제 콘텐츠 어디에도 해당 패턴이 없어
  // (전수 검색 확인 완료) 완전한 CommonMark 파서 수준까지는 가지 않기로 함.
  // 또한 인라인 코드 스팬 정규식은 특정 형태의 입력(내림차순으로 짧아지는
  // 백틱 런 반복)에서 처리 시간이 급격히 늘어날 수 있음 — krds-lint.js는
  // lint.html에서 순수 클라이언트 사이드로만 실행되므로(서버 처리 없음)
  // 영향 범위는 실행한 브라우저 탭 자신으로 한정됨.
  /**
   * 펜스드 코드 블록(``` 또는 ~~~, 3개 이상)을 줄 단위로 스캔해 마스킹합니다.
   * 정규식 백레퍼런스는 "닫는 펜스 길이 >= 여는 펜스 길이"(CommonMark 규칙)를
   * 표현할 수 없어 — 정확히 같은 길이만 요구하면 여는 쪽보다 긴 닫는 펜스 뒤의
   * 실제 문구가 전부 마스킹되고, "3개 이상이면 무엇이든 닫는다"로 완화하면
   * 4개 백틱 펜스 안에 포함된 3개 백틱 줄에서 조기에 닫혀버린다 — 줄 단위
   * 스캔으로 두 문제를 모두 정확히 처리한다 (2026-08-19 2차 codex 리뷰).
   */
  function maskFencedCodeBlocks(text) {
    var lines = text.split('\n');
    var openRe = /^([ \t]{0,3})(`{3,}|~{3,})/;
    var i = 0;
    while (i < lines.length) {
      var open = openRe.exec(stripContainerPrefix(lines[i]));
      if (!open) {
        i += 1;
        continue;
      }
      var fenceChar = open[2][0];
      var fenceLen = open[2].length;
      // CRLF 개행(\r\n)으로 split('\n')하면 각 줄 끝에 \r이 남으므로 허용한다
      // (2026-08-19 4차 codex 리뷰에서 발견)
      var closeRe = new RegExp('^[ \\t]{0,3}\\' + fenceChar + '{' + fenceLen + ',}[ \\t]*\\r?$');
      var j = i + 1;
      while (j < lines.length && !closeRe.test(stripContainerPrefix(lines[j]))) {
        j += 1;
      }
      var end = Math.min(j, lines.length - 1);
      for (var k = i; k <= end; k += 1) {
        lines[k] = lines[k].replace(/[^\n]/g, MASK_CHAR);
      }
      i = end + 1;
    }
    return lines.join('\n');
  }

  // ─── 3-0. admin-jargon 예외: 고유 용어 · 괄호 병기 ───────────────────────────
  // 사전(jargon-dictionary.*)은 principles.md 에서 생성되므로 고치지 않고, 매칭 단계에서 좁게 제외한다.

  /**
   * 고유 용어 예외 — 아래 용어 '구간 안'의 금지어만 지적에서 제외한다.
   * 같은 줄의 다른 위치에 있는 금지어 단독 사용은 계속 지적한다.
   * 새 항목은 tests/krds-lint-compound-terms.test.js 의 허용 스냅샷을 함께 고쳐야 추가할 수 있다(리뷰 강제).
   *   term   : 공식 제도명·메뉴명 등 고유 용어 전체
   *   banned : term 안에서 지적을 제외할 사전 금지어 (term 에 포함되어야 함)
   *   usage  : 현재 사용처
   *   reason : 예외 근거
   */
  const COMPOUND_TERM_EXCEPTIONS = Object.freeze([
    Object.freeze({
      term: '육아휴직 급여',
      banned: '급여',
      usage: 'index.html After 예시 "육아휴직 급여 신청하기" 등 (고용보험 포털 유사 화면)',
      reason: '고용보험법상 공식 제도명이라 일상어로 바꿀 수 없다. 사전의 "급여" 는 단독 사용(복지 맥락 "지원금")을 겨냥한다. principles.md A.4 법령상 공식 명칭 병기 허용.',
    }),
    Object.freeze({
      term: '이슈 아카이브',
      banned: '아카이브',
      usage: 'index.html 진입 카드 레이블 "이슈 아카이브" (archive.html 메뉴·페이지 이름)',
      reason: '사이트 자체의 메뉴·페이지 이름이라 본문 문구처럼 "자료실" 로 바꾸면 이름이 달라져 길을 잃는다. 사전의 "아카이브" 는 일반 본문 사용을 겨냥한다.',
    }),
  ]);

  // 괄호 병기 허용 대상 카테고리: 어휘 치환형 금지어만. 경어·수식·이중 부정·에러 메시지 문구는
  // 괄호로 병기해도 정당화되지 않으므로 대상에서 뺀다.
  var PAREN_GLOSS_CATEGORIES = { '행정 관습어': true, '전문 용어': true };

  /**
   * 한 줄에서 고유 용어 예외 구간을 모은다: [{ banned, start, end }]
   */
  function findCompoundTermRanges(line) {
    var ranges = [];
    COMPOUND_TERM_EXCEPTIONS.forEach(function (exc) {
      var offset = exc.term.indexOf(exc.banned);
      var pos = line.indexOf(exc.term);
      while (pos !== -1) {
        ranges.push({ banned: exc.banned, start: pos + offset, end: pos + offset + exc.banned.length });
        pos = line.indexOf(exc.term, pos + exc.term.length);
      }
    });
    return ranges;
  }

  /**
   * 일상어 바로 뒤 괄호 안 병기인지 판정한다. 예: "추가 세금(가산세)", "세금 상담 전화(국세상담센터 126)".
   * 근거: principles.md:4463 "기능 설명을 먼저 쓰고 브랜드나 공식 명칭은 괄호로 보조",
   *       principles.md A.4 "법령상 공식 명칭인 경우 병기 허용". 사이트 정책을 린터가 따른다.
   * 조건 — 금지어 바로 앞 문자가 '(' 이고 그 앞(공백 건너뜀)이 한글, 금지어 뒤는 번호·공백류만 있다가
   *       ')' 로 닫힐 것. 줄 첫머리·태그 뒤·숫자 뒤의 괄호나, 괄호 안에 다른 말이 이어지면 병기로 보지 않는다.
   */
  function isParenGloss(line, start, end) {
    if (line.charAt(start - 1) !== '(') return false;
    var before = start - 2;
    while (before >= 0 && (line.charAt(before) === ' ' || line.charAt(before) === '\t')) before -= 1;
    if (before < 0 || !/[가-힣]/.test(line.charAt(before))) return false;
    return /^[\s\d\-·]{0,20}\)/.test(line.slice(end, end + 21));
  }

  function isJargonSuppressed(line, entryBanned, cat, start, end, compoundRanges) {
    var inCompound = compoundRanges.some(function (r) {
      return r.banned === entryBanned && start >= r.start && end <= r.end;
    });
    if (inCompound) return true;
    return PAREN_GLOSS_CATEGORIES[cat] === true && isParenGloss(line, start, end);
  }

  function lint(text, options) {
    options = Object.assign({ checkAdminJargon: true, checkPatterns: true, minSeverity: 'info', agency: null }, options || {});
    const SEV_ORDER = { error: 0, warning: 1, info: 2 };
    const minSevOrd = SEV_ORDER[options.minSeverity] != null ? SEV_ORDER[options.minSeverity] : 2;
    text = text == null ? '' : String(text);

    const issues = [];
    const maskedText = maskNonProseRegions(text);
    const lines = maskedText.split('\n');

    // 3-1. 행정어 검사
    if (options.checkAdminJargon) {
      lines.forEach(function (line, lineIdx) {
        var occupiedRanges = [];
        var compoundRanges = findCompoundTermRanges(line);

        ADMIN_JARGON_MATCH_ORDER.forEach(function (entry) {
          if (entry.bannedRegex) {
            var re = new RegExp(entry.bannedRegex.source, entry.bannedRegex.flags);
            var match;

            while ((match = re.exec(line)) !== null) {
              var matchedText = match[0];
              var start = match.index;
              var end = start + matchedText.length;
              var overlaps = occupiedRanges.some(function (range) {
                return start < range.end && end > range.start;
              });

              if (!overlaps) {
                // 면제된 구간도 점유 처리한다: 안 그러면 면제된 긴 금지어("원천징수영수증") 안의
                // 더 짧은 금지어("원천징수")가 대신 지적되어 새 이슈가 생긴다.
                if (!isJargonSuppressed(line, entry.banned, entry.cat, start, end, compoundRanges)) {
                  issues.push({
                    type: 'admin-jargon',
                    severity: 'error',
                    category: entry.cat,
                    line: lineIdx + 1,
                    col: start + 1,
                    match: matchedText,
                    message: '행정어/금지어: "' + matchedText + '"',
                    suggestion: '→ ' + entry.alt,
                    applyable: isSimpleReplacement(entry.alt),
                    applyText: entry.alt,
                  });
                }
                occupiedRanges.push({ start: start, end: end });
              }

              if (matchedText.length === 0) re.lastIndex += 1;
            }

            return;
          }

          let idx = line.indexOf(entry.banned);
          while (idx !== -1) {
            var end = idx + entry.banned.length;
            var overlaps = occupiedRanges.some(function (range) {
              return idx < range.end && end > range.start;
            });

            if (!overlaps) {
              if (!isJargonSuppressed(line, entry.banned, entry.cat, idx, end, compoundRanges)) {
                issues.push({
                  type: 'admin-jargon',
                  severity: 'error',
                  category: entry.cat,
                  line: lineIdx + 1,
                  col: idx + 1,
                  match: entry.banned,
                  message: '행정어/금지어: "' + entry.banned + '"',
                  suggestion: '→ ' + entry.alt,
                  applyable: isSimpleReplacement(entry.alt),
                  applyText: entry.alt,
                });
              }
              occupiedRanges.push({ start: idx, end: end });
            }

            idx = line.indexOf(entry.banned, idx + 1);
          }
        });
      });
    }

    // 3-2. 패턴 규칙 검사
    if (options.checkPatterns) {
      PATTERN_RULES.forEach(function (rule) {
        lines.forEach(function (line, lineIdx) {
          var re = new RegExp(rule.pattern.source, rule.pattern.flags.replace('g', '') + 'g');
          var m;
          while ((m = re.exec(line)) !== null) {
            issues.push({
              type: rule.id,
              severity: rule.severity,
              category: rule.name,
              line: lineIdx + 1,
              col: m.index + 1,
              match: m[0],
              message: rule.message(m[0]),
              suggestion: '→ ' + rule.alt,
              // PATTERN_RULES의 alt는 전부 예시 나열형 안내문이라 텍스트에 그대로
              // 삽입할 완성된 대체 문구가 아니다 — 항상 자동 적용 불가.
              applyable: false,
            });
          }
        });
      });

      // 3-2b. 기관 특화 규칙 (agency 옵션 설정 시)
      var agencyRules = options.agency && AGENCY_RULES[options.agency];
      if (agencyRules) {
        agencyRules.forEach(function (rule) {
          lines.forEach(function (line, lineIdx) {
            var re = new RegExp(rule.pattern.source, rule.pattern.flags.replace('g', '') + 'g');
            var m;
            while ((m = re.exec(line)) !== null) {
              issues.push({
                type: rule.id,
                severity: rule.severity,
                category: rule.name,
                line: lineIdx + 1,
                col: m.index + 1,
                match: m[0],
                message: rule.message(m[0]),
                suggestion: '→ ' + rule.alt,
              });
            }
          });
        });
      }
    }

    // 3-3. 중복 제거 (같은 줄+위치+타입)
    const seen = new Set();
    const deduped = issues.filter(function (issue) {
      const key = issue.type + ':' + issue.line + ':' + issue.col + ':' + issue.match;
      if (seen.has(key)) return false;
      seen.add(key);
      return true;
    });

    // 3-4. minSeverity 필터 (Vale 스타일 옵션)
    const filtered = minSevOrd < 2
      ? deduped.filter(function (i) { return (SEV_ORDER[i.severity] || 0) <= minSevOrd; })
      : deduped;

    // 3-5. 정렬 (줄 → 열 순)
    filtered.sort(function (a, b) {
      return a.line !== b.line ? a.line - b.line : a.col - b.col;
    });

    // 3-6. 요약 생성
    const summary = {
      total: filtered.length,
      errors: filtered.filter(function (i) { return i.severity === 'error'; }).length,
      warnings: filtered.filter(function (i) { return i.severity === 'warning'; }).length,
      infos: filtered.filter(function (i) { return i.severity === 'info'; }).length,
    };

    return {
      issues: filtered,
      summary: summary,
      // 마스킹된 텍스트 기준으로 점수 계산 — 원본 text를 쓰면 코드/인용 구간의
      // 부피가 분모를 부풀려 실제 검사 대상 밖의 텍스트가 많을수록 점수가
      // 실제보다 후하게 나온다 (2026-08-19 2차 codex 리뷰에서 발견).
      score: computeScore(maskedText, summary),
    };
  }

  // 이슈 심각도별 패널티 가중치 (RSI Phase4 개선 — 글자 수 기반)
  var PENALTY_ERROR   = 15;  // Phase4: 10→15 (error 심각도 강화)
  var PENALTY_WARNING = 8;   // Phase4: 5→8
  var PENALTY_INFO    = 3;   // Phase4: 2→3

  /**
   * 품질 점수 계산 (0~100)
   * 이슈가 없을수록 100에 가까움
   *
   * Phase 4 개선: 어절(공백) → 한글 글자 수 기반
   * 한국어는 교착어(조사 결합)이므로 어절 수보다 글자 수가
   * 텍스트 규모를 더 정확하게 반영함 (국어원 권고 기준 참고)
   */
  function computeScore(text, summary) {
    // 한글 글자 수 기반 기준점 (공백·숫자·특수문자 제외)
    const koreanChars = (text.match(/[가-힣]/g) || []).length;
    // 최소 기준: 한글 없으면 전체 글자 수 사용 (영문 텍스트 대비)
    // MASK_CHAR(NUL)는 공백이 아니라서 \s+ 제거로 안 걸러짐 — 마스킹된
    // 코드·인용 구간의 부피가 영문 텍스트 기준점을 부풀리지 않도록 먼저
    // 제거한다 (2026-08-19 4차 codex 리뷰에서 발견).
    const base = Math.max(koreanChars || text.split(MASK_CHAR).join('').replace(/\s+/g, '').length, 1);
    const penalty = (summary.errors * PENALTY_ERROR) + (summary.warnings * PENALTY_WARNING) + (summary.infos * PENALTY_INFO);
    const score = Math.max(0, Math.min(100, Math.round(100 - (penalty / base) * 100)));
    return score;
  }

  /**
   * CLI 출력용 포맷터
   */
  function formatCLI(result) {
    const lines = [];
    result.issues.forEach(function (issue) {
      const icon = { error: '❌', warning: '⚠️', info: 'ℹ️' }[issue.severity] || '•';
      lines.push(icon + ' [' + issue.line + ':' + issue.col + '] [' + issue.category + '] ' + issue.message);
      lines.push('   ' + issue.suggestion);
    });
    lines.push('');
    lines.push('─'.repeat(50));
    lines.push('총 이슈: ' + result.summary.total +
      ' (오류 ' + result.summary.errors +
      ' / 경고 ' + result.summary.warnings +
      ' / 안내 ' + result.summary.infos + ')');
    lines.push('품질 점수: ' + result.score + '/100');
    return lines.join('\n');
  }

  // ─── 4. 공개 API ────────────────────────────────────────────────────────────

  return {
    lint: lint,
    formatCLI: formatCLI,
    ADMIN_JARGON: ADMIN_JARGON,
    COMPOUND_TERM_EXCEPTIONS: COMPOUND_TERM_EXCEPTIONS,
    PATTERN_RULES: PATTERN_RULES,
    isSimpleReplacement: isSimpleReplacement,
    version: '1.0.0',
  };

}
function createOriginalSchema() {
  'use strict';

  var DATE_FORMAT_REGEX = /^\d{4}-\d{2}-\d{2}$/;

  var MAX_FILE_SIZE_BYTES = 100 * 1024; // 100KB
  var MAX_ENTRIES = 500;

  // 최상위 객체: { agencyName, version, entries: [...] }
  var TOP_LEVEL_STRING_LIMITS = {
    agencyName: { min: 1, max: 50 },
  };

  // entries[] 항목별 필드
  var ENTRY_STRING_LIMITS = {
    term: { min: 1, max: 50 },
    agencyName: { min: 1, max: 50 },
    rationale: { min: 1, max: 500 },
    approver: { min: 1, max: 50 },
  };

  var ENTRY_DATE_FIELDS = ['approvedDate', 'reviewDate'];

  function isPlainObject(value) {
    return !!value && typeof value === 'object' && !Array.isArray(value);
  }

  return {
    DATE_FORMAT_REGEX: DATE_FORMAT_REGEX,
    MAX_FILE_SIZE_BYTES: MAX_FILE_SIZE_BYTES,
    MAX_ENTRIES: MAX_ENTRIES,
    TOP_LEVEL_STRING_LIMITS: TOP_LEVEL_STRING_LIMITS,
    ENTRY_STRING_LIMITS: ENTRY_STRING_LIMITS,
    ENTRY_DATE_FIELDS: ENTRY_DATE_FIELDS,
    isPlainObject: isPlainObject,
  };
}
function createOriginalValidator(Schema) {
  'use strict';

  function byteLength(str) {
    if (typeof TextEncoder !== 'undefined') {
      return new TextEncoder().encode(str).length;
    }
    return Buffer.byteLength(str, 'utf8');
  }

  function isValidDateString(str) {
    if (typeof str !== 'string' || !Schema.DATE_FORMAT_REGEX.test(str)) return false;
    var parts = str.split('-');
    var y = Number(parts[0]);
    var m = Number(parts[1]);
    var d = Number(parts[2]);
    var date = new Date(Date.UTC(y, m - 1, d));
    return date.getUTCFullYear() === y && date.getUTCMonth() === m - 1 && date.getUTCDate() === d;
  }

  function checkStringField(obj, field, limits, prefix, errors) {
    if (!(field in obj)) {
      errors.push(prefix + "'" + field + "' 필드가 없습니다.");
      return;
    }
    var value = obj[field];
    if (typeof value !== 'string') {
      errors.push(prefix + "'" + field + "' 필드는 문자열이어야 합니다.");
      return;
    }
    if (value.length < limits.min || value.length > limits.max) {
      errors.push(prefix + "'" + field + "' 필드는 " + limits.min + '자 이상 ' + limits.max + '자 이하이어야 합니다.');
    }
  }

  function validateEntry(entry, index, errors) {
    var prefix = 'entries[' + index + '] ';

    if (!Schema.isPlainObject(entry)) {
      errors.push(prefix + '항목이 객체가 아닙니다.');
      return;
    }

    ['term', 'agencyName', 'rationale', 'approver'].forEach(function (field) {
      checkStringField(entry, field, Schema.ENTRY_STRING_LIMITS[field], prefix, errors);
    });

    Schema.ENTRY_DATE_FIELDS.forEach(function (field) {
      if (!(field in entry)) {
        errors.push(prefix + "'" + field + "' 필드가 없습니다.");
        return;
      }
      if (!isValidDateString(entry[field])) {
        errors.push(prefix + "'" + field + "' 필드는 YYYY-MM-DD 형식의 유효한 날짜여야 합니다.");
      }
    });

    if (isValidDateString(entry.approvedDate) && isValidDateString(entry.reviewDate)) {
      if (entry.reviewDate < entry.approvedDate) {
        errors.push(prefix + "'reviewDate'는 'approvedDate'보다 이전일 수 없습니다.");
      }
    }
  }

  /**
   * Rule Pack JSON 문자열을 검증한다.
   * @param {string} jsonString
   * @returns {{valid:true,data:object}|{valid:false,errors:string[]}}
   */
  function validateRulePack(jsonString) {
    var errors = [];

    if (typeof jsonString !== 'string') {
      return { valid: false, errors: ['입력값이 문자열이 아닙니다.'] };
    }

    if (byteLength(jsonString) > Schema.MAX_FILE_SIZE_BYTES) {
      return {
        valid: false,
        errors: ['파일 크기가 최대 허용치(' + (Schema.MAX_FILE_SIZE_BYTES / 1024) + 'KB)를 초과했습니다.'],
      };
    }

    var data;
    try {
      data = JSON.parse(jsonString);
    } catch (e) {
      return { valid: false, errors: ['유효한 JSON 형식이 아닙니다.'] };
    }

    if (!Schema.isPlainObject(data)) {
      return { valid: false, errors: ['최상위 값은 객체({ agencyName, version, entries }) 형태여야 합니다.'] };
    }

    checkStringField(data, 'agencyName', Schema.TOP_LEVEL_STRING_LIMITS.agencyName, '', errors);

    if (!('version' in data)) {
      errors.push("'version' 필드가 없습니다.");
    } else if (typeof data.version !== 'string' && typeof data.version !== 'number') {
      errors.push("'version' 필드는 문자열 또는 숫자여야 합니다.");
    }

    if (!('entries' in data)) {
      errors.push("'entries' 필드가 없습니다.");
    } else if (!Array.isArray(data.entries)) {
      errors.push("'entries' 필드는 배열이어야 합니다.");
    } else {
      if (data.entries.length > Schema.MAX_ENTRIES) {
        errors.push(
          "'entries' 배열은 최대 " + Schema.MAX_ENTRIES + '개까지 허용됩니다. (현재 ' + data.entries.length + '개)'
        );
      }
      data.entries.forEach(function (entry, index) {
        validateEntry(entry, index, errors);
      });

      // 동일한 term이 여러 항목에 걸쳐 반복되면 어느 승인 근거를 적용해야
      // 할지 모호해지므로 거부한다. Map을 사용해 term이 "__proto__" 같은
      // 값이어도 프로토타입 오염 없이 안전하게 집계한다.
      var termIndices = new Map();
      data.entries.forEach(function (entry, index) {
        if (Schema.isPlainObject(entry) && typeof entry.term === 'string') {
          if (!termIndices.has(entry.term)) {
            termIndices.set(entry.term, []);
          }
          termIndices.get(entry.term).push(index);
        }
      });
      termIndices.forEach(function (indices, term) {
        if (indices.length > 1) {
          errors.push(
            "'term' 값이 중복되었습니다: \"" + term + '" (entries[' + indices.join('], entries[') + '])'
          );
        }
      });
    }

    if (errors.length > 0) {
      return { valid: false, errors: errors };
    }

    return { valid: true, data: data };
  }

  return {
    validateRulePack: validateRulePack,
  };
}

const dictionary = JSON.parse(fs.readFileSync(new URL('./assets/jargon-dictionary.json', import.meta.url), 'utf8'));
const Original = createOriginalLint(dictionary);
const Schema = createOriginalSchema();
const Validator = createOriginalValidator(Schema);
export function lint(text, options) { return Original.lint(text, options); }
export function formatCLI(result) { return Original.formatCLI(result); }
export function isSimpleReplacement(alt) { return Original.isSimpleReplacement(alt); }
export function lintWithDictionary(text, options, jargonDict) { return createOriginalLint(jargonDict).lint(text, options); }
export function validateRulePack(jsonString) { return Validator.validateRulePack(jsonString); }
export function isPlainObject(value) { return Schema.isPlainObject(value); }
export function getJargonDictionary() { return dictionary; }
export default { lint, formatCLI, isSimpleReplacement, validateRulePack, isPlainObject, ADMIN_JARGON: Original.ADMIN_JARGON,
  COMPOUND_TERM_EXCEPTIONS: Original.COMPOUND_TERM_EXCEPTIONS, PATTERN_RULES: Original.PATTERN_RULES, version:Original.version };
