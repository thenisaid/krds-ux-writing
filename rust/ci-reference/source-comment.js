const newErrors = parseInt(process.env.LINT_NEW_ERRORS || '0');
const existingErrors = parseInt(process.env.LINT_EXISTING_ERRORS || '0');
const totalWarnings = parseInt(process.env.LINT_TOTAL_WARNINGS || '0');
const failCount = parseInt(process.env.LINT_FAIL_COUNT || '0');
const fileCount = parseInt(process.env.LINT_FILE_COUNT || '0');
// 린트 단계가 출력값 없이 죽은 경우를 "이슈 없음"으로 오해하지 않도록 outcome 도 본다
const stepCrashed = process.env.LINT_OUTCOME === 'failure' && newErrors === 0;
let report = process.env.LINT_REPORT || '';
// 코멘트 길이 제한(65536자) 대비
if (report.length > 50000) report = report.slice(0, 50000) + '\n\n... (길이 제한으로 이하 생략)';

const blocked = newErrors > 0 || stepCrashed;
const statusIcon = blocked ? '❌' : totalWarnings > 0 ? '⚠️' : '✅';
const statusText = stepCrashed
  ? '린트 단계가 비정상 종료되어 판정할 수 없음 — 워크플로 로그 확인 필요'
  : newErrors > 0
    ? `이 PR 이 새로 만든 오류 **${newErrors}건** — 머지 전 수정 필요`
    : totalWarnings > 0
      ? `신규 오류 없음 (경고 **${totalWarnings}건** — 검토 권장)`
      : '신규 오류 없음';

const body = [
  `## ${statusIcon} KRDS UX 라이팅 린팅 결과`,
  '',
  `| 항목 | 결과 |`,
  `|------|------|`,
  `| 검사 파일 수 | ${fileCount}개 |`,
  `| 신규 오류 (이 PR 이 만든 것, 게이트 기준) | ${newErrors}건 |`,
  `| 기존 오류 (base 에 이미 있음, 참고) | ${existingErrors}건 |`,
  `| 경고 | ${totalWarnings}건 |`,
  ...(failCount > 0 ? [`| 비교 불가(FAIL) 파일 | ${failCount}개 |`] : []),
  `| 상태 | ${statusText} |`,
  '',
  ...(report && report.trim() ? [
    '<details>',
    '<summary>📋 상세 결과 펼치기 (파일별 기존/신규, 신규 오류만 나열)</summary>',
    '',
    report.trim(),
    '',
    '</details>',
    '',
  ] : []),
  `> 📖 [KRDS UX 라이팅 가이드](https://thenisaid.github.io/krds-ux-writing/) · [린터 도구](https://thenisaid.github.io/krds-ux-writing/lint.html)`,
  `> 🤖 \`@krds/cli\` (bin/krds-lint) — 파일별 base 대비 신규 오류만 게이트합니다. [IND-182](/IND/issues/IND-182)`,
].join('\n');

// 기존 봇 코멘트 찾기 (업데이트 또는 새 코멘트)
const marker = '<!-- krds-lint-comment -->';
const fullBody = marker + '\n' + body;

const { data: comments } = await github.rest.issues.listComments({
  owner: context.repo.owner,
  repo: context.repo.repo,
  issue_number: context.issue.number,
});

const existing = comments.find(c =>
  c.user.type === 'Bot' && c.body.includes(marker)
);

if (existing) {
  await github.rest.issues.updateComment({
    owner: context.repo.owner,
    repo: context.repo.repo,
    comment_id: existing.id,
    body: fullBody,
  });
  console.log('기존 KRDS 린팅 코멘트를 업데이트했습니다.');
} else {
  await github.rest.issues.createComment({
    owner: context.repo.owner,
    repo: context.repo.repo,
    issue_number: context.issue.number,
    body: fullBody,
  });
  console.log('새 KRDS 린팅 코멘트를 게시했습니다.');
}
