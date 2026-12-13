/**
 * openui-krds-spec.js — OpenUI 컴포넌트 스펙 (단일 소스)
 *
 * OpenUI(thesysdev/openui)의 OpenUI Lang으로 KRDS UX 라이팅 결과를 그리기 위한
 * 컴포넌트 스펙이다. 이 파일 하나가 다음 세 곳에서 동시에 쓰인다.
 *
 *   1. 브라우저  openui-krds-lib.js — 이 스펙으로 zod 스키마를 만들고
 *                `@openuidev/react-lang` 라이브러리를 구성한다.
 *   2. 브라우저  openui-demo.js — 시스템 프롬프트를 화면에 그대로 보여 준다.
 *   3. 서버      api/openui-demo.js — 모델에 보내는 시스템 프롬프트를 만든다.
 *
 * 그래서 프롬프트에 적히는 시그니처와 파서가 검증하는 스키마가 어긋나지 않는다.
 * 스펙을 고치면 세 곳이 함께 바뀐다 (tests/openui-krds-demo.test.js 가
 * 라이브러리의 실제 시그니처와 이 파일의 서명 문자열이 같은지 검사한다).
 *
 * 의존성: `@openuidev/lang-core`(프레임워크 비의존, React 없음)만 쓴다.
 * 서버(엣지 함수)에서도 이 파일을 그대로 import 하기 위해서다.
 */

import { generatePrompt } from '@openuidev/lang-core';

export const KRDS_LIBRARY_ID = 'krds-ux-writing/openui-demo@1';

/** KRDS 3대 원칙 + 보이스·톤. KrdsBeforeAfter 의 principle 값과 같다. */
export const KRDS_PRINCIPLES = ['무번역', '정보핵심화', '심리적 안전망', '보이스·톤'];

/**
 * 컴포넌트 스펙.
 *
 * props 배열의 순서가 곧 OpenUI Lang 의 위치 인자 순서다
 * (파서는 zod 객체 키 순서로 위치 인자를 이름 있는 props 로 바꾼다).
 * description 은 모델에 그대로 전달되므로, 규칙을 지시문 형태로 적는다.
 */
export const KRDS_COMPONENT_SPECS = [
  {
    name: 'KrdsPage',
    root: true,
    description:
      'KRDS 점검 결과 화면의 루트. 프로그램마다 정확히 하나, root 로만 쓴다. '
      + 'root = KrdsPage([...]) 를 첫 줄에 두어 화면 틀이 먼저 스트리밍되게 한다.',
    props: [
      {
        name: 'children',
        type: 'block-array',
        required: true,
        description: '화면에 위에서 아래로 쌓을 블록 목록. 정의한 블록은 반드시 여기 넣는다.',
      },
      {
        name: 'title',
        type: 'string',
        required: false,
        description: '화면 제목. "○○ 안내 문구 점검"처럼 무엇을 고친 결과인지 20자 안으로 쓴다. 마침표를 쓰지 않는다.',
      },
      {
        name: 'lede',
        type: 'string',
        required: false,
        description: '한 줄 설명. 해요체 한 문장("공공기관 안내 문구를 시민 언어로 바꿨어요.")으로 쓰고, 기능 자랑("AI가 자동으로 분석합니다")은 쓰지 않는다.',
      },
    ],
  },
  {
    name: 'KrdsProse',
    root: false,
    description:
      '설명 문단. 해요체 한두 문장. "~에 대한 안내를 제공합니다" 같은 사무적 문장이나 '
      + '"또한", "따라서"로 시작하는 접속사 문장은 쓰지 않는다.',
    props: [
      {
        name: 'body',
        type: 'string',
        required: true,
        description: '문단 본문. 해요체, 능동형. 200자 안. 줄바꿈은 쓰지 않는다.',
      },
      {
        name: 'tone',
        type: 'enum',
        values: ['안내', '주의', '독려'],
        required: false,
        description: '문단의 성격. 주의는 꼭 지켜야 할 조건, 독려는 다음 행동을 권할 때만 쓴다.',
      },
    ],
  },
  {
    name: 'KrdsBeforeAfter',
    root: false,
    description:
      '고치기 전 문구와 KRDS 기준으로 고친 문구를 나란히 보여 준다. '
      + 'after 는 해요체·능동형이고 행정어("귀하", "상기", "당해", "미비서류", "이루어지다")가 없어야 하며, '
      + '금액·기한은 "3일 이내", "5만 원"처럼 숫자로 쓴다. 문장은 마침표까지 완결한다.',
    props: [
      {
        name: 'before',
        type: 'string',
        required: true,
        description: '원문 그대로. 요약하거나 다듬지 말고 화면에 있던 문장을 옮긴다.',
      },
      {
        name: 'after',
        type: 'string',
        required: true,
        description: '고친 문안. 원문의 정보(금액·기한·대상·다음 행동)를 하나도 빠뜨리지 않고 유지한다.',
      },
      {
        name: 'principle',
        type: 'enum',
        values: KRDS_PRINCIPLES,
        required: false,
        description: '이 수정이 기대는 KRDS 원칙 하나.',
      },
      {
        name: 'reason',
        type: 'string',
        required: false,
        description: '왜 이렇게 고쳤는지 한 문장. 바꾼 행정어나 덜어낸 말을 구체적으로 짚는다. "가독성을 높였습니다" 같은 뭉뚱그린 이유는 쓰지 않는다.',
      },
    ],
  },
  {
    name: 'KrdsAlertCard',
    root: false,
    description:
      '오류·경고·안내 메시지. KRDS 심리적 안전망 원칙에 따라 (상황) → (이유) → (다음 행동) '
      + '순서로 세 요소를 모두 채운다. 사용자를 탓하는 말("잘못 입력하셨습니다", "틀렸습니다")은 금지한다.',
    props: [
      {
        name: 'level',
        type: 'enum',
        values: ['info', 'success', 'warning', 'error'],
        required: true,
        description: '메시지 종류. error 는 입력 실패, warning 은 조건 미충족, success 는 완료, info 는 일반 안내.',
      },
      {
        name: 'situation',
        type: 'string',
        required: true,
        description: '무슨 일이 있었는지 사실만. "신청서를 접수하지 못했어요"처럼 사용자 행동이 아니라 상태를 쓴다.',
      },
      {
        name: 'reason',
        type: 'string',
        required: false,
        description: '왜 그런지. 확인 가능한 사실로 쓴다("첨부한 신분증 사진이 흐려서 확인할 수 없어요"). 모르면 추측하지 않는다.',
      },
      {
        name: 'nextAction',
        type: 'string',
        required: false,
        description: '사용자가 지금 할 수 있는 일. "밝은 곳에서 다시 찍어 올려 주세요"처럼 실행 가능한 동사로 시작한다. error·warning 에서는 비우지 않는다.',
      },
    ],
  },
  {
    name: 'KrdsLintBadge',
    root: false,
    description:
      '문구를 krds-lint 엔진으로 즉시 검사해 품질 점수와 오류·경고 건수를 배지로 보여 준다. '
      + '검사는 브라우저에서 실제로 돌아가므로 점수를 지어내지 않는다. '
      + 'after 문안이나 완성된 안내 문장을 넣어 스스로 검증하는 용도로 쓴다.',
    props: [
      {
        name: 'text',
        type: 'string',
        required: true,
        description: '검사할 문구. 화면에 보일 최종 문안 전체를 넣는다.',
      },
      {
        name: 'label',
        type: 'string',
        required: false,
        description: '배지 앞에 붙는 이름("수정 후 문안", "오류 메시지"). 20자 안.',
      },
    ],
  },
  {
    name: 'KrdsChecklist',
    root: false,
    description:
      '즉시 적용 체크리스트. 담당자가 오늘 바로 확인할 항목을 3~6개 쓴다.',
    props: [
      {
        name: 'items',
        type: 'string-array',
        required: true,
        description: '체크 항목. 각 항목은 "~했는지 확인해요" 형태의 해요체 한 문장으로 끝낸다.',
      },
      {
        name: 'title',
        type: 'string',
        required: false,
        description: '목록 제목. 기본값은 "바로 적용할 체크리스트"',
      },
    ],
  },
  {
    name: 'KrdsButton',
    root: false,
    description:
      '다음 행동 버튼. 레이블은 "신청하기", "다시 확인하기"처럼 동사로 끝나는 2~6자. '
      + '"확인"만 단독으로 쓰거나 "클릭하세요", "여기를 누르세요" 같은 지시문은 쓰지 않는다.',
    props: [
      {
        name: 'label',
        type: 'string',
        required: true,
        description: '버튼 레이블. 동사형.',
      },
      {
        name: 'action',
        type: 'action',
        required: false,
        description: '버튼을 눌렀을 때의 동작. @ToAssistant("...") 로 다시 쓰기를 요청하거나 @OpenUrl("https://...") 로 이동한다.',
      },
      {
        name: 'variant',
        type: 'enum',
        values: ['primary', 'secondary'],
        required: false,
        description: 'primary 는 화면의 주 행동 하나에만 쓴다.',
      },
    ],
  },
];

/** props 타입 → 시그니처 표기. 라이브러리가 만드는 문자열과 같아야 한다. */
export function formatPropType(prop) {
  switch (prop.type) {
    case 'string':
      return 'string';
    case 'number':
      return 'number';
    case 'boolean':
      return 'boolean';
    case 'block-array':
      return 'any[]';
    case 'string-array':
      return 'string[]';
    case 'action':
      return 'ActionExpression';
    case 'enum':
      return prop.values.map((value) => '"' + value + '"').join(' | ');
    default:
      throw new Error('알 수 없는 prop 타입: ' + prop.type);
  }
}

/** `KrdsBeforeAfter(before: string, after: string, principle?: "무번역" | ...)` */
export function formatComponentSignature(component) {
  const args = component.props.map((prop) => {
    const optional = prop.required ? '' : '?';
    return prop.name + optional + ': ' + formatPropType(prop);
  });
  return component.name + '(' + args.join(', ') + ')';
}

/** 이 스펙이 유일한 KRDS 컴포넌트 목록의 출처다. */
export const KRDS_COMPONENT_NAMES = KRDS_COMPONENT_SPECS.map((component) => component.name);

export const KRDS_ROOT_COMPONENT = KRDS_COMPONENT_SPECS.find((component) => component.root).name;

/**
 * 모델에게 주는 KRDS 작성 규칙. OpenUI 문법 규칙 위에 덧붙는다.
 * krds-lint.js 가 잡는 패턴과 같은 기준을 문장으로 옮겼다.
 */
export const KRDS_PROMPT_RULES = [
  '모든 문장은 해요체로 쓴다. "~합니다/~하십시오"체로 쓰지 않는다.',
  '능동형으로 쓴다. "~되어집니다", "~이루어지다", "~지게 됩니다"를 쓰지 않는다.',
  '행정어를 쓰지 않는다: 귀하, 상기, 당해, 당해년도, 미비서류, 본 시스템, 당사, 소정의, 여하.',
  '버튼 레이블은 동사형 2~6자("신청하기", "다시 확인하기")로 쓴다. "확인", "클릭", "여기를 누르세요"는 쓰지 않는다.',
  '오류·경고 메시지는 (상황) → (이유) → (다음 행동) 순서로 KrdsAlertCard 에 모두 담는다.',
  '사용자를 탓하는 표현("잘못 입력하셨습니다", "틀렸습니다", "오류가 있는지 확인하세요")을 쓰지 않는다.',
  '금액·기한은 "5만 원", "3일 이내"처럼 구체적인 숫자로 쓴다. "소정의", "빠르게", "곧"은 쓰지 않는다.',
  '완료 화면에서 "수고하셨습니다", "잘하셨습니다", 이모지로 칭찬하지 않는다. 완료 사실과 다음 일정만 쓴다.',
  '덜어낼 말("소중한", "더욱 편리하고 안전한", "최선을 다해")은 쓰지 않는다.',
  '원문의 정보(금액·기한·대상·절차)를 빠뜨리지 않는다. 원문에 없는 사실을 지어내지 않는다.',
  '사용자가 준 문구에서 krds-lint 오류로 짚인 항목은 반드시 after 문안에서 고친다.',
  'after·situation·nextAction 문안은 가능하면 KrdsLintBadge 로 한 번 더 검사해 점수를 보여 준다.',
  '프로그램 밖에 설명 문장을 쓰지 않는다. 응답 전체가 OpenUI Lang 이어야 한다.',
];

/** 프롬프트에 넣는 예시. 문법과 톤을 동시에 보여 주는 가장 짧은 프로그램. */
export const KRDS_PROMPT_EXAMPLE = [
  'root = KrdsPage([lead, pair, badge], "주차 스티커 발급 안내 문구 점검", "행정어를 시민 언어로 바꿨어요.")',
  'lead = KrdsProse("발급 조건과 준비물을 한 문장씩 풀어 썼어요.")',
  'pair = KrdsBeforeAfter("귀하의 차량은 당해년도 주차 스티커 발급 대상에 해당됨을 안내드립니다.", "올해 주차 스티커를 받을 수 있어요.", "무번역", "\\"귀하\\"와 \\"당해년도\\", \\"해당됨을 안내드립니다\\"를 걷어냈어요.")',
  'badge = KrdsLintBadge("올해 주차 스티커를 받을 수 있어요.", "수정 후 문안")',
].join('\n');

/** PromptSpec — generatePrompt() 에 그대로 넣는 값. */
export function buildKrdsPromptSpec(options) {
  const opts = options || {};
  const components = {};
  for (const component of KRDS_COMPONENT_SPECS) {
    components[component.name] = {
      signature: formatComponentSignature(component),
      description: component.description,
    };
  }

  const rulePrefix = opts.lintSummary
    ? ['[현재 문구 krds-lint 결과] ' + opts.lintSummary]
    : [];

  return {
    id: KRDS_LIBRARY_ID,
    root: KRDS_ROOT_COMPONENT,
    components,
    preamble:
      '당신은 한국 공공기관의 KRDS(Korea Reference Design System) UX 라이팅 전문가입니다. '
      + '사용자가 준 안내 문구를 KRDS 기준으로 고치고, 그 결과를 OpenUI Lang 화면으로 만듭니다. '
      + '설명은 화면 안의 컴포넌트로만 표현하고, 응답은 OpenUI Lang 프로그램 하나여야 합니다.',
    additionalRules: rulePrefix.concat(KRDS_PROMPT_RULES),
    examples: [KRDS_PROMPT_EXAMPLE],
  };
}

/** 모델에 보낼 시스템 프롬프트 문자열. */
export function buildKrdsSystemPrompt(options) {
  return generatePrompt(buildKrdsPromptSpec(options));
}

/**
 * krds-lint 결과(issues/summary)를 프롬프트 한 줄로 줄인다.
 * 서버가 사용자 문구를 미리 검사해 "무엇을 고쳐야 하는지" 알려 주는 용도다.
 */
export function summarizeLintForPrompt(lintResult) {
  if (!lintResult || !lintResult.summary) return '';
  const issues = (lintResult.issues || []).slice(0, 6).map((issue) => {
    return '"' + issue.match + '" → ' + String(issue.suggestion || '').replace(/^→\s*/, '');
  });
  const head = '품질 점수 ' + lintResult.score + '/100, 오류 ' + lintResult.summary.errors
    + '건, 경고 ' + lintResult.summary.warnings + '건';
  return issues.length ? head + '. 지적된 표현: ' + issues.join(' / ') : head + '. 지적된 표현은 없습니다.';
}
