import { describe, expect, it } from 'vitest';
import fs from 'node:fs';
import path from 'node:path';

const ROOT = process.cwd();
const readJson = (relPath) => JSON.parse(fs.readFileSync(path.join(ROOT, relPath), 'utf8'));

// 2026-12-08: 운영 도메인 https://krds-ux-writing.vercel.app 이 전 경로 500으로
// 떨어진 원인은 vercel.json에 builds/buildCommand가 없는 상태에서 Vercel의
// zero-config가 저장소 루트의 server.js(로컬 개발 서버)를 Node 백엔드
// 엔트리포인트로 오감지한 것이었다. 그 배포는 정적 산출물 없이 람다 하나만
// 올렸고, 람다는 require()로 불렸기 때문에 listen()도 하지 못해 요청마다
// FUNCTION_INVOCATION_FAILED가 났다. 아래 테스트는 같은 형태의 재발
// (루트 엔트리포인트 후보 재등장, /generator rewrite·보안 헤더 소실)을 막는다.
describe('Vercel 배포 구성 (2026-12-08 전 경로 500 회귀 방지)', () => {
  it('저장소 루트에 zero-config가 백엔드 엔트리포인트로 잡는 파일명을 두지 않는다', () => {
    // Vercel 백엔드 감지 후보: 루트(와 src/)의 app|index|server|main + JS 확장자.
    const candidateNames = ['app', 'index', 'server', 'main'];
    const extensions = ['.js', '.cjs', '.mjs', '.ts', '.cts', '.mts'];
    const found = [];

    for (const dir of [ROOT, path.join(ROOT, 'src')]) {
      for (const name of candidateNames) {
        for (const ext of extensions) {
          const file = path.join(dir, `${name}${ext}`);
          if (fs.existsSync(file)) found.push(path.relative(ROOT, file));
        }
      }
    }

    expect(found).toEqual([]);
  });

  it('package.json에 Vercel이 백엔드 엔트리포인트로 읽을 main 필드를 두지 않는다', () => {
    // @vercel/backends는 루트 후보 파일이 없을 때도 package.json main이 실제
    // 파일이면 그것을 엔트리포인트로 삼는다(2026-12-08 837359a 배포에서
    // `Using krds-lint.js as the root entrypoint.`로 재현). 이 패키지는
    // npm에 배포되지 않고 CLI는 bin으로만 노출되므로 main은 필요 없다.
    const pkg = readJson('package.json');
    expect(pkg.main).toBeUndefined();
    expect(pkg.bin).toEqual({ 'krds-lint': 'bin/krds-lint' });
  });

  it('로컬 개발 서버는 저장소 루트 밖(tools/)에 있고 루트 server.js는 없다', () => {
    expect(fs.existsSync(path.join(ROOT, 'server.js'))).toBe(false);
    expect(fs.existsSync(path.join(ROOT, 'tools', 'local-server.js'))).toBe(true);
  });

  it('vercel.json builds로 zero-config 백엔드 감지를 끄고 정적·Edge 구조를 명시한다', () => {
    // builds가 있으면 Vercel zero-config 감지가 아예 동작하지 않는다. 이 프로젝트는
    // 루트 엔트리포인트를 지워도 `Error: No entrypoint found`로 빌드가 실패할 만큼
    // 백엔드 모드로 잡히므로, 정적 사이트 + Edge 함수 1개 구조를 명시하는 것이
    // 유일하게 확실한 방법이다(2026-12-08 진단·검증).
    const config = readJson('vercel.json');

    expect(config.builds).toEqual([
      { src: 'api/generate.js', use: '@vercel/edge' },
      { src: '**/*', use: '@vercel/static' },
    ]);
  });

  it('vercel.json은 /generator rewrite와 기존 보안 헤더를 그대로 유지한다', () => {
    const config = readJson('vercel.json');

    expect(config.rewrites).toEqual([
      { source: '/generator', destination: '/generator/index.html' },
    ]);

    const globalHeaders = (config.headers || []).find((entry) => entry.source === '/(.*)');
    expect(globalHeaders).toBeTruthy();
    const headerPairs = Object.fromEntries(
      globalHeaders.headers.map(({ key, value }) => [key, value]),
    );
    expect(headerPairs).toEqual({
      'X-Frame-Options': 'DENY',
      'X-Content-Type-Options': 'nosniff',
      'Referrer-Policy': 'strict-origin-when-cross-origin',
      'Permissions-Policy': 'geolocation=(), microphone=(), camera=()',
    });
  });

  it('배포 대상 API의 CORS 허용 목록에 운영 도메인이 들어 있다', () => {
    const apiSource = fs.readFileSync(path.join(ROOT, 'api', 'generate.js'), 'utf8');
    const cloudflareSource = fs.readFileSync(path.join(ROOT, 'functions', 'api', 'generate.js'), 'utf8');

    expect(apiSource).toContain("'https://krds-ux-writing.vercel.app'");
    expect(cloudflareSource).toContain("'https://krds-ux-writing.vercel.app'");
  });
});
