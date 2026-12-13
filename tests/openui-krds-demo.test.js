/**
 * OpenUI × KRDS 데모 — openui-demo.html / openui-krds-spec.js / openui-krds-lib.js /
 * openui-krds-samples.js / api/openui-demo.js 검증
 *
 * 이 데모의 위험은 "화면 라이브러리와 모델 프롬프트가 따로 논다"는 것이다.
 * 그래서 (1) 스펙에서 만든 시그니처가 라이브러리의 실제 시그니처와 같은지,
 * (2) 샘플 OpenUI Lang 프로그램이 실제 파서를 통과하는지,
 * (3) 렌더러가 실제로 그 HTML 을 만드는지,
 * (4) krds-lint 연동이 진짜 점수를 내는지,
 * (5) 엔드포인트가 프롬프트·린트·스트림을 올바로 내보내는지를 확인한다.
 */
import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';
import { createRequire } from 'node:module';
import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import React from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { createParser, Renderer } from '@openuidev/react-lang';

import {
  KRDS_COMPONENT_SPECS,
  KRDS_COMPONENT_NAMES,
  KRDS_LIBRARY_ID,
  KRDS_PROMPT_RULES,
  KRDS_ROOT_COMPONENT,
  buildKrdsSystemPrompt,
  formatComponentSignature,
  summarizeLintForPrompt,
} from '../openui-krds-spec.js';
import { krdsLibrary, librarySignatures, extractCopyFromNodes, lintCopy } from '../openui-krds-lib.js';
import { KRDS_SAMPLES, DEFAULT_SAMPLE } from '../openui-krds-samples.js';

const require = createRequire(import.meta.url);
const KRDSLint = require('../krds-lint.js');

// 브라우저에서 쓰는 전역 주입 방식(window.KRDSLint)을 테스트에서도 그대로 쓴다.
globalThis.KRDSLint = KRDSLint;

const ROOT = process.cwd();
const ALLOWED_ORIGIN = 'http://localhost:3000';

let handler;
let originalFetch;
let savedApiKey;

beforeAll(async () => {
  ({ default: handler } = await import('../api/openui-demo.js'));
});

beforeEach(() => {
  originalFetch = global.fetch;
  savedApiKey = process.env.ANTHROPIC_API_KEY;
  process.env.ANTHROPIC_API_KEY = 'test-key';
  delete process.env.KV_REST_API_URL;
  delete process.env.KV_REST_API_TOKEN;
});

afterEach(() => {
  global.fetch = originalFetch;
  if (savedApiKey === undefined) delete process.env.ANTHROPIC_API_KEY;
  else process.env.ANTHROPIC_API_KEY = savedApiKey;
  vi.restoreAllMocks();
});

function buildRequest(method, body, options) {
  const opts = options || {};
  const headers = {
    Origin: opts.origin || ALLOWED_ORIGIN,
  };
  if (body !== undefined) headers['Content-Type'] = 'application/json';
  if (!opts.noIp) headers['X-Forwarded-For'] = opts.ip || '203.0.' + Math.floor(Math.random() * 250) + '.' + Math.floor(Math.random() * 250);

  return new Request('http://localhost/api/openui-demo', {
    method,
    headers,
    body: body === undefined ? undefined : JSON.stringify(body),
  });
}

function mockUpstream(sseText, status) {
  const calls = [];
  global.fetch = vi.fn(async (url, init) => {
    calls.push({ url, init });
    return new Response(sseText, {
      status: status || 200,
      headers: { 'Content-Type': 'text/event-stream' },
    });
  });
  return calls;
}

async function readEvents(response) {
  const text = await response.text();
  return text
    .split('\n\n')
    .map((block) => block.trim())
    .filter(Boolean)
    .map((block) => {
      const line = block.split('\n').find((entry) => entry.startsWith('data:'));
      return line ? JSON.parse(line.slice(5).trim()) : null;
    })
    .filter(Boolean);
}

describe('OpenUI KRDS 스펙과 라이브러리', () => {
  it('스펙에서 만든 시그니처가 라이브러리의 실제 시그니처와 같다 (프롬프트·파서 불일치 방지)', () => {
    const actual = librarySignatures();
    for (const component of KRDS_COMPONENT_SPECS) {
      expect(actual[component.name], component.name + ' 시그니처').toBe(
        formatComponentSignature(component),
      );
    }
  });

  it('스펙의 모든 컴포넌트가 라이브러리에 렌더러와 함께 등록되어 있다', () => {
    expect(Object.keys(krdsLibrary.components).sort()).toEqual([...KRDS_COMPONENT_NAMES].sort());
    for (const name of KRDS_COMPONENT_NAMES) {
      expect(typeof krdsLibrary.components[name].component, name).toBe('function');
      expect(krdsLibrary.components[name].description.length, name).toBeGreaterThan(20);
    }
    expect(krdsLibrary.root).toBe(KRDS_ROOT_COMPONENT);
    expect(KRDS_ROOT_COMPONENT).toBe('KrdsPage');
  });

  it('props 설명에 KRDS 규칙(해요체·능동형·동사형 레이블·행정어)이 들어 있다', () => {
    const text = KRDS_COMPONENT_SPECS.map((component) => (
      [component.description].concat(component.props.map((prop) => prop.description)).join(' ')
    )).join(' ');

    expect(text).toContain('해요체');
    expect(text).toContain('능동형');
    expect(text).toContain('동사');
    expect(text).toContain('귀하');
    expect(text).toContain('심리적 안전망');
  });

  it('시스템 프롬프트에 컴포넌트 목록·KRDS 규칙·린트 요약이 모두 들어간다', () => {
    const prompt = buildKrdsSystemPrompt();
    for (const name of KRDS_COMPONENT_NAMES) expect(prompt).toContain(name + '(');
    for (const rule of KRDS_PROMPT_RULES) expect(prompt).toContain(rule);
    expect(prompt).toContain('root = KrdsPage(...)');
    expect(prompt).not.toContain('krds-lint 결과');

    const withLint = buildKrdsSystemPrompt({ lintSummary: '품질 점수 40/100, 오류 3건' });
    expect(withLint).toContain('[현재 문구 krds-lint 결과] 품질 점수 40/100, 오류 3건');
  });

  it('린트 결과를 프롬프트 한 줄로 줄인다', () => {
    const summary = summarizeLintForPrompt(KRDSLint.lint('귀하의 차량은 당해년도 대상입니다.'));
    expect(summary).toContain('품질 점수');
    expect(summary).toContain('귀하');
    expect(summary).not.toContain('\n');
    expect(summarizeLintForPrompt(null)).toBe('');
  });
});

describe('샘플 OpenUI Lang 프로그램', () => {
  const parser = createParser(krdsLibrary.toJSONSchema(), krdsLibrary.root);

  it('프리셋 3개가 있고 기본 프리셋이 첫 항목이다', () => {
    expect(KRDS_SAMPLES).toHaveLength(3);
    expect(DEFAULT_SAMPLE).toBe(KRDS_SAMPLES[0]);
    for (const sample of KRDS_SAMPLES) {
      expect(sample.id).toBeTruthy();
      expect(sample.source.length).toBeGreaterThan(20);
      expect(sample.program.split('\n')[0]).toMatch(/^root = KrdsPage\(/);
    }
  });

  it.each(KRDS_SAMPLES.map((sample) => [sample.id, sample]))(
    '%s 프로그램이 실제 파서를 오류 없이 통과한다',
    (id, sample) => {
      const result = parser.parse(sample.program);
      expect(result.meta.errors, JSON.stringify(result.meta.errors)).toEqual([]);
      expect(result.meta.orphaned).toEqual([]);
      expect(result.meta.unresolved).toEqual([]);
      expect(result.meta.incomplete).toBe(false);
      expect(result.root && result.root.typeName).toBe('KrdsPage');
    },
  );

  it.each(KRDS_SAMPLES.map((sample) => [sample.id, sample]))(
    '%s 프로그램이 Renderer 로 실제 HTML 을 그린다',
    (id, sample) => {
      const html = renderToStaticMarkup(
        React.createElement(Renderer, { library: krdsLibrary, response: sample.program }),
      );
      expect(html).toContain('oui-page');
      expect(html).toContain('고치기 전');
      expect(html).toContain('고친 후');
      expect(html).toContain('oui-lint');
      // 렌더 결과에 우리 컴포넌트의 클래스가 살아 있어야 한다 (기본 라이브러리로 대체되지 않았다)
      expect(html).toContain('oui-ba__text');
    },
  );

  it('스트리밍 도중(중간 잘림)에도 파서가 화면 틀을 먼저 만든다', () => {
    // 제목 문자열 중간에서 잘라 "아직 스트리밍 중"인 상태를 만든다.
    const cut = DEFAULT_SAMPLE.program.indexOf('주차 스티커 발급 안내 문구 점검') + 6;
    const result = parser.parse(DEFAULT_SAMPLE.program.slice(0, cut));
    expect(result.meta.incomplete).toBe(true);
    expect(result.root && result.root.typeName).toBe('KrdsPage');
    expect(result.meta.errors).toEqual([]);
  });

  it('화면에 보이는 문안만 골라 다시 검사할 수 있다', () => {
    const result = parser.parse(DEFAULT_SAMPLE.program);
    const copy = extractCopyFromNodes(result.root);
    expect(copy.length).toBeGreaterThan(4);
    expect(copy.join(' ')).toContain('올해 주차 스티커');

    const lint = lintCopy(copy.join(' '));
    expect(lint).not.toBeNull();
    expect(lint.score).toBeGreaterThanOrEqual(90);
  });
});

describe('krds-lint 연동', () => {
  it('샘플 원문은 실제로 지적되고, 고친 문안은 통과한다', () => {
    for (const sample of KRDS_SAMPLES) {
      const before = KRDSLint.lint(sample.source);
      expect(before.summary.errors, sample.id).toBeGreaterThan(0);
      expect(before.score, sample.id).toBeLessThan(100);

      const badgeCopies = [...sample.program.matchAll(/KrdsLintBadge\("((?:[^"\\]|\\.)*)"/g)]
        .map((match) => match[1].replace(/\\"/g, '"'));
      expect(badgeCopies.length, sample.id).toBeGreaterThan(0);
      for (const copy of badgeCopies) {
        const after = KRDSLint.lint(copy);
        expect(after.score, sample.id + ': ' + copy).toBe(100);
      }
    }
  });

  it('브라우저 전역이 없으면 lintCopy 는 null 을 돌려준다 (조용히 실패하지 않도록 화면에서 안내)', () => {
    const saved = globalThis.KRDSLint;
    delete globalThis.KRDSLint;
    expect(lintCopy('귀하의 신청')).toBeNull();
    globalThis.KRDSLint = saved;
  });
});

describe('api/openui-demo 엣지 함수', () => {
  it('GET 은 실시간 생성 가능 여부와 라이브러리 정보를 알려 준다', async () => {
    const response = await handler(buildRequest('GET'));
    expect(response.status).toBe(200);
    const body = await response.json();
    expect(body.configured).toBe(true);
    expect(body.library).toBe(KRDS_LIBRARY_ID);
    expect(body.components).toEqual(KRDS_COMPONENT_NAMES);
    expect(body.lintEngine).toBe(true);
  });

  it('API 키가 없으면 GET 은 configured:false, POST 는 503 이다', async () => {
    delete process.env.ANTHROPIC_API_KEY;
    delete process.env.ANTHROPIC_BASE_URL;

    const getResponse = await handler(buildRequest('GET'));
    expect((await getResponse.json()).configured).toBe(false);

    const postResponse = await handler(buildRequest('POST', { text: '귀하의 신청서' }));
    expect(postResponse.status).toBe(503);
    expect((await postResponse.json()).error).toContain('AI 서비스 구성');
  });

  it('허용되지 않은 출처는 처리 자체를 거부한다', async () => {
    const response = await handler(buildRequest('POST', { text: '안내 문구' }, { origin: 'https://evil.example' }));
    expect(response.status).toBe(403);

    const preflight = await handler(new Request('http://localhost/api/openui-demo', {
      method: 'OPTIONS',
      headers: { Origin: 'https://evil.example' },
    }));
    expect(preflight.status).toBe(204);
    expect(preflight.headers.get('access-control-allow-origin')).toBeNull();
  });

  it('프리뷰 도메인은 허용한다', async () => {
    const response = await handler(buildRequest('GET', undefined, {
      origin: 'https://krds-ux-writing-git-feat-openui-krds-demo-team.vercel.app',
    }));
    expect(response.status).toBe(200);
    expect(response.headers.get('access-control-allow-origin'))
      .toBe('https://krds-ux-writing-git-feat-openui-krds-demo-team.vercel.app');
  });

  it('문구가 비었거나 500자를 넘으면 400 이다', async () => {
    const empty = await handler(buildRequest('POST', { text: '   ' }));
    expect(empty.status).toBe(400);

    const tooLong = await handler(buildRequest('POST', { text: '가'.repeat(501) }));
    expect(tooLong.status).toBe(400);
    expect((await tooLong.json()).error).toContain('500자');

    const notString = await handler(buildRequest('POST', { text: 42 }));
    expect(notString.status).toBe(400);
  });

  it('meta → lint → chunk → done 순서로 스트리밍하고, 프롬프트에 린트 결과를 넣는다', async () => {
    const sse = [
      'data: {"type":"content_block_delta","delta":{"type":"text_delta","text":"root = KrdsPage([a], \\"제목\\")\\n"}}',
      '',
      'data: {"type":"content_block_delta","delta":{"type":"text_delta","text":"a = KrdsProse(\\"안내예요.\\")\\n"}}',
      '',
      'data: {"type":"message_stop"}',
      '',
    ].join('\n');
    const calls = mockUpstream(sse);

    const response = await handler(buildRequest('POST', {
      text: '귀하의 차량은 당해년도 주차 스티커 발급 대상에 해당됨을 안내드립니다.',
    }));

    expect(response.status).toBe(200);
    expect(response.headers.get('content-type')).toContain('text/event-stream');

    const events = await readEvents(response);
    expect(events.map((event) => event.type)).toEqual(['meta', 'lint', 'chunk', 'chunk', 'done']);
    expect(events[0].library).toBe(KRDS_LIBRARY_ID);
    expect(events[1].result.issues.length).toBeGreaterThan(0);
    expect(events.slice(2, 4).map((event) => event.text).join('')).toContain('root = KrdsPage');

    const upstreamBody = JSON.parse(calls[0].init.body);
    expect(upstreamBody.system).toContain('[현재 문구 krds-lint 결과]');
    expect(upstreamBody.system).toContain('KrdsBeforeAfter(');
    expect(upstreamBody.messages[0].content).toContain('귀하의 차량은');
    expect(upstreamBody.stream).toBe(true);
  });

  it('상류가 실패하면 error 이벤트로 알리고 done 을 보내지 않는다', async () => {
    mockUpstream('', 500);
    const response = await handler(buildRequest('POST', { text: '안내 문구를 고쳐 주세요.' }));
    const events = await readEvents(response);
    expect(events[0].type).toBe('meta');
    expect(events.some((event) => event.type === 'error')).toBe(true);
    expect(events.some((event) => event.type === 'done')).toBe(false);
  });

  it('1시간 5회 요청 제한을 넘으면 429 다', async () => {
    const ip = '198.51.100.' + Math.floor(Math.random() * 250);
    mockUpstream('data: {"type":"message_stop"}\n\n');
    for (let index = 0; index < 5; index += 1) {
      const ok = await handler(buildRequest('POST', { text: '안내 문구' }, { ip }));
      expect(ok.status).toBe(200);
      await ok.text();
    }
    const blocked = await handler(buildRequest('POST', { text: '안내 문구' }, { ip }));
    expect(blocked.status).toBe(429);
  });
});

describe('데모 페이지 결선', () => {
  const html = fs.readFileSync(path.join(ROOT, 'openui-demo.html'), 'utf8');
  const script = fs.readFileSync(path.join(ROOT, 'openui-demo.js'), 'utf8');

  it('openui-demo.js 가 쓰는 모든 id 가 HTML 에 있다', () => {
    const ids = [...script.matchAll(/\$\('([^']+)'\)/g)].map((match) => match[1]);
    expect(ids.length).toBeGreaterThan(10);
    for (const id of ids) {
      expect(html, id).toContain('id="' + id + '"');
    }
  });

  it('OpenUI·React·zod 를 CDN ESM 으로 고정해 불러온다', () => {
    expect(html).toContain('"@openuidev/react-lang": "https://esm.sh/@openuidev/react-lang@1.3.0');
    expect(html).toContain('"react": "https://esm.sh/react@19.3.1"');
    expect(html).toContain('"zod/v4": "https://esm.sh/zod@3.25.76/v4"');
    expect(html).toContain('<meta http-equiv="Content-Security-Policy"');
    expect(html).toContain("script-src 'self' 'unsafe-inline' https://esm.sh");
  });

  it('검사 엔진(krds-lint.js)을 모듈 스크립트보다 먼저 로드한다', () => {
    const dictIndex = html.indexOf('src="jargon-dictionary.js"');
    const lintIndex = html.indexOf('src="krds-lint.js"');
    const moduleIndex = html.indexOf('<script type="module">');
    expect(dictIndex).toBeGreaterThan(-1);
    expect(lintIndex).toBeGreaterThan(dictIndex);
    expect(moduleIndex).toBeGreaterThan(lintIndex);
  });

  it('기존 페이지(생성기)를 건드리지 않고 독립 페이지로 둔다', () => {
    expect(html).toContain('OpenUI × KRDS 데모');
    expect(html).not.toContain('id="app"');
    expect(fs.existsSync(path.join(ROOT, 'api/generate.js'))).toBe(true);
  });
});
