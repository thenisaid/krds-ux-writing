/**
 * api/openui-demo.js — OpenUI × KRDS 데모용 엣지 함수
 *
 * `api/generate.js`(기존 생성기)와는 별개 엔드포인트다. 하는 일은 세 가지.
 *
 *   1. 시스템 프롬프트 생성 — openui-krds-spec.js 의 컴포넌트 스펙에서
 *      OpenUI Lang 시스템 프롬프트를 만든다. 브라우저 라이브러리와 같은 스펙을
 *      쓰므로 프롬프트의 시그니처가 화면의 컴포넌트와 어긋나지 않는다.
 *   2. krds-lint 연동 — 사용자가 넣은 문구를 먼저 lint 해서, 지적된 표현을
 *      프롬프트에 붙여 준다. 모델이 "무엇을 고쳐야 하는지" 알고 시작한다.
 *   3. 스트리밍 — Claude 응답(OpenUI Lang)을 그대로 SSE 로 흘려보낸다.
 *
 * 응답 이벤트 (SSE data 줄, JSON):
 *   { type: 'meta',  library, components, model }
 *   { type: 'lint',  result }        사용자 문구의 krds-lint 결과
 *   { type: 'chunk', text }          OpenUI Lang 조각
 *   { type: 'done' }
 *   { type: 'error', message }
 *
 * GET 은 데모 페이지가 "실시간 생성을 쓸 수 있는 배포인지" 확인하는 데 쓴다.
 * 키가 없으면 configured:false 를 돌려주고, 페이지는 샘플 프리셋 모드로 동작한다.
 */

import { buildApiEndpoint, getAnthropicApiKey } from './shared/anthropic-edge.js';
import {
  KRDS_LIBRARY_ID,
  KRDS_COMPONENT_NAMES,
  buildKrdsSystemPrompt,
  summarizeLintForPrompt,
} from '../openui-krds-spec.js';

// krds-lint.js 는 UMD 다. Node/번들러에서는 default export(module.exports)로,
// 브라우저에서는 globalThis.KRDSLint 로 엔진이 나온다 — 둘 다 받아 둔다.
import lintEngineModule from '../krds-lint.js';

export const config = { runtime: 'edge' };

const MODEL = 'claude-sonnet-4-6';
const MAX_INPUT = 500;
const MAX_OUTPUT_TOKENS = 1600;
const UPSTREAM_TIMEOUT_MS = 45_000;

const RATE_LIMIT_MAX = 5;
const RATE_LIMIT_WINDOW_MS = 60 * 60 * 1000;
const RATE_LIMIT_MAP_MAX = 1000;
const rateLimitMap = new Map();

const SERVICE_CONFIG_ERROR =
  'AI 서비스 구성이 완료되지 않았습니다. 관리자에게 문의해 주세요.';

// 배포 도메인 + 프리뷰 도메인 + 로컬 개발. 프리뷰 도메인은 커밋마다 달라지므로
// 이 프로젝트의 프리뷰 호스트 패턴을 함께 허용한다.
const ALLOWED_ORIGINS = new Set([
  'https://krds-ux-writing.vercel.app',
  'https://thenisaid.github.io',
  'http://localhost:3000',
  'http://127.0.0.1:3000',
  'http://localhost:8300',
  'http://127.0.0.1:8300',
]);

const PREVIEW_ORIGIN = /^https:\/\/krds-ux-writing[a-z0-9-]*\.vercel\.app$/;

function isAllowedOrigin(origin) {
  if (!origin) return false;
  if (ALLOWED_ORIGINS.has(origin)) return true;
  return PREVIEW_ORIGIN.test(origin);
}

function jsonResponse(data, status, extraHeaders) {
  return new Response(JSON.stringify(data), {
    status,
    headers: { 'Content-Type': 'application/json', ...(extraHeaders || {}) },
  });
}

function getClientIp(request) {
  // Vercel 이 실제 클라이언트 IP 를 채워 넣는다고 보증하는 헤더는 x-forwarded-for 뿐이다
  // (api/generate.js 와 같은 판단).
  const forwarded = request.headers.get('x-forwarded-for');
  if (forwarded) {
    const parts = forwarded.split(',').map((part) => part.trim()).filter(Boolean);
    const clientIp = parts[parts.length - 1];
    if (clientIp) return clientIp;
  }
  return 'unknown';
}

function checkRateLimit(ip) {
  const now = Date.now();
  const entry = rateLimitMap.get(ip);

  if (!entry || now - entry.windowStart > RATE_LIMIT_WINDOW_MS) {
    if (rateLimitMap.size >= RATE_LIMIT_MAP_MAX) {
      for (const [key, value] of rateLimitMap) {
        if (now - value.windowStart > RATE_LIMIT_WINDOW_MS) rateLimitMap.delete(key);
        if (rateLimitMap.size < RATE_LIMIT_MAP_MAX) break;
      }
    }
    if (rateLimitMap.size < RATE_LIMIT_MAP_MAX) {
      rateLimitMap.set(ip, { windowStart: now, count: 1 });
      return true;
    }
    return false;
  }

  if (entry.count >= RATE_LIMIT_MAX) return false;
  entry.count += 1;
  return true;
}

async function checkRateLimitKV(ip) {
  const kvUrl = process.env.KV_REST_API_URL;
  const kvToken = process.env.KV_REST_API_TOKEN;
  if (!kvUrl || !kvToken) return checkRateLimit(ip);

  const key = 'openui:' + ip;
  const headers = { Authorization: 'Bearer ' + kvToken };
  const windowSec = Math.ceil(RATE_LIMIT_WINDOW_MS / 1000);

  try {
    const incrRes = await fetch(kvUrl + '/incr/' + key, { method: 'POST', headers });
    const { result: count } = await incrRes.json();
    if (typeof count !== 'number') return checkRateLimit(ip);
    if (count === 1) {
      await fetch(kvUrl + '/expire/' + key + '/' + windowSec, { method: 'POST', headers });
    }
    return count <= RATE_LIMIT_MAX;
  } catch {
    return checkRateLimit(ip);
  }
}

function getCorsHeaders(origin) {
  const allowed = isAllowedOrigin(origin) ? origin : null;
  return {
    ...(allowed ? { 'Access-Control-Allow-Origin': allowed } : {}),
    Vary: 'Origin',
  };
}

/** krds-lint 엔진. 엣지 번들 환경에 따라 나오는 자리가 달라서 둘 다 확인한다. */
function resolveLintEngine() {
  const fromModule = lintEngineModule && typeof lintEngineModule.lint === 'function'
    ? lintEngineModule
    : null;
  if (fromModule) return fromModule;

  const globalEngine = typeof globalThis !== 'undefined' ? globalThis.KRDSLint : null;
  if (globalEngine && typeof globalEngine.lint === 'function') return globalEngine;

  return null;
}

function lintInput(text) {
  const engine = resolveLintEngine();
  if (!engine) return null; // 클라이언트가 어차피 자기 브라우저에서 검사한다
  try {
    const result = engine.lint(text);
    return {
      score: result.score,
      summary: result.summary,
      issues: (result.issues || []).slice(0, 20).map((issue) => ({
        match: issue.match,
        severity: issue.severity,
        category: issue.category,
        suggestion: issue.suggestion,
      })),
    };
  } catch {
    return null;
  }
}

export default async function handler(request) {
  const origin = request.headers.get('origin') || '';
  const corsHeaders = getCorsHeaders(origin);

  if (request.method === 'OPTIONS') {
    return new Response(null, {
      status: 204,
      headers: {
        ...corsHeaders,
        'Access-Control-Allow-Methods': 'GET, POST, OPTIONS',
        'Access-Control-Allow-Headers': 'Content-Type',
      },
    });
  }

  const apiKey = getAnthropicApiKey(process.env.ANTHROPIC_BASE_URL, process.env.ANTHROPIC_API_KEY);

  // ── GET: 데모 페이지가 실시간 생성 가능 여부를 확인한다 ──
  if (request.method === 'GET') {
    return jsonResponse(
      {
        ok: true,
        configured: Boolean(apiKey),
        reason: apiKey ? '' : 'ANTHROPIC_API_KEY 가 설정되지 않았어요',
        library: KRDS_LIBRARY_ID,
        components: KRDS_COMPONENT_NAMES,
        model: MODEL,
        lintEngine: Boolean(resolveLintEngine()),
      },
      200,
      corsHeaders,
    );
  }

  if (request.method !== 'POST') {
    return jsonResponse({ error: '허용되지 않는 메서드입니다.' }, 405, corsHeaders);
  }

  // CORS 허용 목록 강제 — 허용되지 않은 출처는 처리 자체를 거부한다
  // (api/generate.js 와 같은 이유: no-cors 요청으로도 함수는 실행되므로).
  if (!isAllowedOrigin(origin)) {
    return jsonResponse({ error: '허용되지 않은 출처입니다.' }, 403, corsHeaders);
  }

  if (!await checkRateLimitKV(getClientIp(request))) {
    return jsonResponse(
      { error: '요청 한도를 초과했습니다. 1시간 후 다시 시도해 주세요.' },
      429,
      corsHeaders,
    );
  }

  let body;
  try {
    body = await request.json();
  } catch {
    return jsonResponse({ error: '요청 형식이 올바르지 않습니다.' }, 400, corsHeaders);
  }

  if (!body || typeof body !== 'object' || Array.isArray(body)) {
    return jsonResponse({ error: '요청 형식이 올바르지 않습니다.' }, 400, corsHeaders);
  }

  if (typeof body.text !== 'string' || !body.text.trim()) {
    return jsonResponse({ error: '고칠 문구를 1자 이상 입력해 주세요.' }, 400, corsHeaders);
  }

  const text = body.text.trim();
  if (text.length > MAX_INPUT) {
    return jsonResponse(
      { error: '문구는 ' + MAX_INPUT + '자까지 넣을 수 있어요.' },
      400,
      corsHeaders,
    );
  }

  if (!apiKey) {
    return jsonResponse({ error: SERVICE_CONFIG_ERROR }, 503, corsHeaders);
  }

  const lintResult = lintInput(text);
  const systemPrompt = buildKrdsSystemPrompt({
    lintSummary: lintResult ? summarizeLintForPrompt(lintResult) : '',
  });

  const { readable, writable } = new TransformStream();
  const writer = writable.getWriter();
  const encoder = new TextEncoder();

  function writeSSE(data) {
    writer.write(encoder.encode('data: ' + JSON.stringify(data) + '\n\n'));
  }

  (async () => {
    writeSSE({ type: 'meta', library: KRDS_LIBRARY_ID, components: KRDS_COMPONENT_NAMES, model: MODEL });
    if (lintResult) writeSSE({ type: 'lint', result: lintResult });

    try {
      const upstream = await fetch(buildApiEndpoint(process.env.ANTHROPIC_BASE_URL), {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
          'x-api-key': apiKey,
          'anthropic-version': '2023-06-01',
        },
        body: JSON.stringify({
          model: MODEL,
          max_tokens: MAX_OUTPUT_TOKENS,
          stream: true,
          system: systemPrompt,
          messages: [
            {
              role: 'user',
              content: '[고칠 문구]\n' + text
                + '\n\n[요청]\n이 문구를 KRDS UX 라이팅 기준으로 고쳐서, '
                + '위 라이브러리의 컴포넌트로 OpenUI Lang 화면 하나를 만드세요. '
                + 'root = KrdsPage(...) 를 첫 줄에 두고, 실행 문장 밖에 설명을 쓰지 마세요.',
            },
          ],
        }),
        signal: AbortSignal.timeout(UPSTREAM_TIMEOUT_MS),
      });

      if (!upstream.ok) {
        writeSSE({
          type: 'error',
          message: 'AI 서비스 연결에 실패했습니다. 샘플 프리셋으로 확인해 주세요.',
        });
        writer.close();
        return;
      }

      const reader = upstream.body.getReader();
      const decoder = new TextDecoder('utf-8');
      let buffer = '';
      let sawContent = false;

      async function closeReader() {
        try { await reader.cancel(); } catch { /* 이미 닫혔다 */ }
      }

      function processLine(line) {
        const trimmed = String(line || '').trim();
        if (!trimmed.startsWith('data:')) return false;

        const payload = trimmed.slice(5).trim();
        if (!payload || payload === '[DONE]') return false;

        let event;
        try {
          event = JSON.parse(payload);
        } catch {
          return false;
        }

        if (event.type === 'content_block_delta' && event.delta && event.delta.type === 'text_delta') {
          sawContent = true;
          writeSSE({ type: 'chunk', text: event.delta.text });
          return false;
        }

        if (event.type === 'message_stop') {
          writeSSE({ type: 'done' });
          writer.close();
          return true;
        }

        if (event.type === 'error') {
          writeSSE({
            type: 'error',
            message: 'AI 처리 중 오류가 발생했습니다. 샘플 프리셋으로 확인해 주세요.',
          });
          writer.close();
          return true;
        }

        return false;
      }

      try {
        while (true) {
          const { done, value } = await reader.read();
          if (done) break;

          buffer += decoder.decode(value, { stream: true });
          const lines = buffer.split('\n');
          buffer = lines.pop();

          for (const line of lines) {
            if (processLine(line)) { await closeReader(); return; }
          }
        }

        buffer += decoder.decode();
        if (buffer.trim() && processLine(buffer)) { await closeReader(); return; }

        if (sawContent) {
          writeSSE({ type: 'done' });
        } else {
          writeSSE({
            type: 'error',
            message: 'AI 서비스 연결에 실패했습니다. 샘플 프리셋으로 확인해 주세요.',
          });
        }
        writer.close();
      } catch {
        await closeReader();
        writeSSE({ type: 'error', message: '연결이 끊겼습니다. 샘플 프리셋으로 확인해 주세요.' });
        writer.close();
      }
    } catch {
      writeSSE({
        type: 'error',
        message: 'AI 서비스에 연결할 수 없습니다. 샘플 프리셋으로 확인해 주세요.',
      });
      writer.close();
    }
  })();

  return new Response(readable, {
    status: 200,
    headers: {
      'Content-Type': 'text/event-stream',
      'Cache-Control': 'no-cache',
      ...corsHeaders,
    },
  });
}
