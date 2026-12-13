/**
 * openui-krds-lib.js — OpenUI 컴포넌트 라이브러리 (브라우저)
 *
 * openui-krds-spec.js 의 스펙에서 zod 스키마를 만들어
 * `@openuidev/react-lang` 의 createLibrary() 로 KRDS 전용 라이브러리를 만든다.
 * 스펙이 유일한 출처라서, 모델이 받는 시그니처/설명과 파서가 검증하는 스키마가
 * 자동으로 같은 모양을 유지한다.
 *
 * import 하는 모듈 이름(react, zod/v4, @openuidev/react-lang)은 브라우저에서는
 * openui-demo.html 의 import map 이 CDN 주소로 바꿔 주고, Node(테스트)에서는
 * package.json 의 devDependencies 로 해석된다.
 */

import React from 'react';
import { z } from 'zod/v4';
import { action, createLibrary, defineComponent, useTriggerAction } from '@openuidev/react-lang';
import { KRDS_COMPONENT_SPECS, KRDS_ROOT_COMPONENT } from './openui-krds-spec.js';

const h = React.createElement;

// ─────────────────────────────────────────────────────────────────────────────
// 1. 스펙 → zod 스키마
// ─────────────────────────────────────────────────────────────────────────────

function zodForProp(prop) {
  let schema;
  switch (prop.type) {
    case 'string':
      schema = z.string();
      break;
    case 'number':
      schema = z.number();
      break;
    case 'boolean':
      schema = z.boolean();
      break;
    case 'string-array':
      schema = z.array(z.string());
      break;
    case 'block-array':
      // 블록 배열은 하위 컴포넌트 참조를 그대로 담는다. 순환 참조를 피하려고 any[] 로 둔다
      // (라이브러리 시그니처도 `children: any[]` 로 나가므로 프롬프트와 일치한다).
      schema = z.array(z.any());
      break;
    case 'action':
      schema = action();
      break;
    case 'enum':
      schema = z.enum(prop.values);
      break;
    default:
      throw new Error('알 수 없는 prop 타입: ' + prop.type);
  }
  return prop.required ? schema : schema.optional();
}

/* props 배열 순서가 위치 인자 순서이므로 순서를 바꾸지 않는다. */
function zodShapeFor(component) {
  const shape = {};
  for (const prop of component.props) {
    shape[prop.name] = zodForProp(prop);
  }
  return shape;
}

// ─────────────────────────────────────────────────────────────────────────────
// 2. krds-lint 연결
// ─────────────────────────────────────────────────────────────────────────────

/** 브라우저에 로드된 krds-lint.js (window.KRDSLint) 로 문구를 검사한다. */
export function lintCopy(text) {
  const engine = typeof globalThis !== 'undefined' ? globalThis.KRDSLint : null;
  if (!engine || typeof engine.lint !== 'function') return null;
  try {
    return engine.lint(String(text || ''));
  } catch {
    return null;
  }
}

const LINT_LEVELS = [
  { min: 90, level: 'good', label: '통과' },
  { min: 70, level: 'warn', label: '주의' },
  { min: 0, level: 'bad', label: '보완 필요' },
];

export function lintLevelOf(score) {
  return LINT_LEVELS.find((entry) => score >= entry.min) || LINT_LEVELS[LINT_LEVELS.length - 1];
}

/**
 * 파싱 결과 트리에서 화면에 보일 한국어 문안만 모은다.
 * 모델이 만든 문안을 다시 krds-lint 로 검사하는 데 쓴다.
 *
 * 'reason'(왜 고쳤는지)은 일부러 뺀다 — 바꾼 행정어를 인용하는 설명이라
 * ("'귀하'를 걷어냈어요") 검사하면 오탐이 난다.
 */
export const COPY_PROP_NAMES = ['after', 'situation', 'nextAction', 'body', 'lede'];

export function extractCopyFromNodes(node, collected) {
  if (!node || typeof node !== 'object') return collected || [];
  const out = collected || [];

  if (Array.isArray(node)) {
    for (const child of node) extractCopyFromNodes(child, out);
    return out;
  }

  if (node.type !== 'element') return out;

  const props = node.props || {};
  for (const name of COPY_PROP_NAMES) {
    const value = props[name];
    if (typeof value === 'string' && value.trim()) out.push(value.trim());
  }
  if (Array.isArray(props.items)) {
    for (const item of props.items) {
      if (typeof item === 'string' && item.trim()) out.push(item.trim());
    }
  }
  if (props.children) extractCopyFromNodes(props.children, out);

  return out;
}

// ─────────────────────────────────────────────────────────────────────────────
// 3. 렌더러 (KRDS 톤의 순수 HTML + 클래스)
// ─────────────────────────────────────────────────────────────────────────────

function KrdsPage({ props, renderNode }) {
  return h(
    'section',
    { className: 'oui-page' },
    props.title
      ? h(
          'header',
          { className: 'oui-page__head' },
          h('p', { className: 'oui-eyebrow' }, 'KRDS UX Writing'),
          h('h2', { className: 'oui-page__title' }, props.title),
          props.lede ? h('p', { className: 'oui-page__lede' }, props.lede) : null,
        )
      : null,
    h('div', { className: 'oui-page__body' }, renderNode(props.children)),
  );
}

function KrdsProse({ props }) {
  const tone = props.tone === '주의' || props.tone === '독려' ? props.tone : '안내';
  return h(
    'p',
    { className: 'oui-prose oui-prose--' + (tone === '주의' ? 'caution' : tone === '독려' ? 'encourage' : 'info') },
    props.body,
  );
}

function KrdsBeforeAfter({ props }) {
  return h(
    'div',
    { className: 'oui-ba' },
    h(
      'div',
      { className: 'oui-ba__col oui-ba__col--before' },
      h('p', { className: 'oui-ba__label' }, '고치기 전'),
      h('p', { className: 'oui-ba__text' }, props.before),
    ),
    h(
      'div',
      { className: 'oui-ba__col oui-ba__col--after' },
      h('p', { className: 'oui-ba__label' }, '고친 후'),
      h('p', { className: 'oui-ba__text' }, props.after),
    ),
    props.principle || props.reason
      ? h(
          'div',
          { className: 'oui-ba__meta' },
          props.principle ? h('span', { className: 'oui-tag' }, props.principle) : null,
          props.reason ? h('span', { className: 'oui-ba__reason' }, props.reason) : null,
        )
      : null,
  );
}

const ALERT_LABELS = {
  info: '안내',
  success: '완료',
  warning: '주의',
  error: '오류',
};

function KrdsAlertCard({ props }) {
  const level = ALERT_LABELS[props.level] ? props.level : 'info';
  const rows = [
    { key: '상황', value: props.situation, required: true },
    { key: '이유', value: props.reason, required: false },
    { key: '다음 행동', value: props.nextAction, required: false },
  ];
  const missing = rows.filter((row) => !row.required && !row.value).map((row) => row.key);

  return h(
    'div',
    { className: 'oui-alert oui-alert--' + level },
    h(
      'div',
      { className: 'oui-alert__head' },
      h('span', { className: 'oui-alert__level' }, ALERT_LABELS[level]),
    ),
    h(
      'dl',
      { className: 'oui-alert__rows' },
      rows.map((row) =>
        h(
          'div',
          { className: 'oui-alert__row', key: row.key },
          h('dt', null, row.key),
          h(
            'dd',
            { className: row.value ? '' : 'oui-alert__row--empty' },
            row.value || '비어 있음',
          ),
        ),
      ),
    ),
    missing.length
      ? h(
          'p',
          { className: 'oui-alert__warn' },
          '심리적 안전망 원칙: ' + missing.join('·') + ' 요소가 빠졌어요.',
        )
      : null,
  );
}

function KrdsLintBadge({ props }) {
  const result = lintCopy(props.text);
  const label = props.label || '문안 검사';

  if (!result) {
    return h(
      'div',
      { className: 'oui-lint oui-lint--unknown' },
      h('span', { className: 'oui-lint__label' }, label),
      h('span', { className: 'oui-lint__fallback' }, 'krds-lint 엔진을 불러오지 못했어요.'),
    );
  }

  const level = lintLevelOf(result.score);
  const topIssues = (result.issues || []).slice(0, 3);

  return h(
    'div',
    { className: 'oui-lint oui-lint--' + level.level },
    h('span', { className: 'oui-lint__label' }, label),
    h('span', { className: 'oui-lint__score' }, String(result.score)),
    h('span', { className: 'oui-lint__unit' }, '점'),
    h('span', { className: 'oui-lint__state' }, level.label),
    h(
      'span',
      { className: 'oui-lint__counts' },
      '오류 ' + result.summary.errors + ' / 경고 ' + result.summary.warnings + ' / 안내 ' + result.summary.infos,
    ),
    topIssues.length
      ? h(
          'ul',
          { className: 'oui-lint__issues' },
          topIssues.map((issue, index) =>
            h(
              'li',
              { key: index },
              h('strong', null, issue.match),
              ' ',
              h('span', { className: 'oui-lint__hint' }, String(issue.suggestion || '').replace(/^→\s*/, '')),
            ),
          ),
        )
      : null,
  );
}

function KrdsChecklist({ props }) {
  const items = Array.isArray(props.items) ? props.items : [];
  return h(
    'div',
    { className: 'oui-check' },
    h('p', { className: 'oui-check__title' }, props.title || '바로 적용할 체크리스트'),
    h(
      'ul',
      { className: 'oui-check__list' },
      items.map((item, index) =>
        h(
          'li',
          { key: index, className: 'oui-check__item' },
          h('span', { className: 'oui-check__box', 'aria-hidden': 'true' }),
          h('span', null, item),
        ),
      ),
    ),
  );
}

function KrdsButton({ props }) {
  const triggerAction = useTriggerAction();
  const variant = props.variant === 'secondary' ? 'secondary' : 'primary';

  return h(
    'button',
    {
      type: 'button',
      className: 'oui-btn oui-btn--' + variant,
      onClick: () => triggerAction(props.label, undefined, props.action),
    },
    props.label,
  );
}

const RENDERERS = {
  KrdsPage,
  KrdsProse,
  KrdsBeforeAfter,
  KrdsAlertCard,
  KrdsLintBadge,
  KrdsChecklist,
  KrdsButton,
};

// ─────────────────────────────────────────────────────────────────────────────
// 4. 라이브러리
// ─────────────────────────────────────────────────────────────────────────────

export const krdsLibrary = createLibrary({
  id: 'krds-ux-writing/openui-demo',
  root: KRDS_ROOT_COMPONENT,
  components: KRDS_COMPONENT_SPECS.map((component) =>
    defineComponent({
      name: component.name,
      props: z.object(zodShapeFor(component)),
      description: component.description,
      component: RENDERERS[component.name],
    }),
  ),
});

/** 라이브러리가 실제로 만들어 낸 시그니처 — 스펙 서명과 같은지 테스트에서 대조한다. */
export function librarySignatures() {
  const spec = krdsLibrary.toSpec();
  const out = {};
  for (const [name, entry] of Object.entries(spec.components)) out[name] = entry.signature;
  return out;
}

export default krdsLibrary;
