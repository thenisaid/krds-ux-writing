const fs = require('fs');
const path = require('path');
const KRDSLint = require('./krds-lint.js');
const targetFile = String(process.env.TARGET_FILE || '').trim();

// 검사 대상 파일 수집
const targetExtensions = ['.md', '.txt', '.html'];
const ignore = ['node_modules', '.git', 'lint.html'];

function collectFiles(dir) {
  const results = [];
  if (!fs.existsSync(dir)) return results;
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    if (ignore.some(i => entry.name.includes(i))) continue;
    const fullPath = path.join(dir, entry.name);
    if (entry.isDirectory()) {
      results.push(...collectFiles(fullPath));
    } else if (targetExtensions.includes(path.extname(entry.name))) {
      results.push(fullPath);
    }
  }
  return results;
}

if (targetFile && !fs.existsSync(targetFile)) {
  console.error(`❌ 대상 파일을 찾을 수 없습니다: ${targetFile}`);
  process.exit(1);
}

const files = targetFile ? [targetFile] : collectFiles('.');
let totalErrors = 0;
let totalWarnings = 0;
const summary = [];

for (const file of files) {
  try {
    const text = fs.readFileSync(file, 'utf8');
    // HTML 파일은 태그 제거 후 텍스트만 검사
    const plainText = text.replace(/<[^>]+>/g, ' ').replace(/\s+/g, ' ');
    const result = KRDSLint.lint(plainText);

    if (result.summary.total > 0) {
      summary.push({ file, result });
      totalErrors += result.summary.errors;
      totalWarnings += result.summary.warnings;
      console.log(`\n📄 ${file} — 점수: ${result.score}/100 (오류 ${result.summary.errors}, 경고 ${result.summary.warnings})`);
      result.issues.slice(0, 10).forEach(issue => {
        const icon = { error: '❌', warning: '⚠️', info: 'ℹ️' }[issue.severity];
        console.log(`  ${icon} [${issue.line}줄] [${issue.category}] "${issue.match}" → ${issue.suggestion}`);
      });
      if (result.issues.length > 10) {
        console.log(`  ... 외 ${result.issues.length - 10}건`);
      }
    }
  } catch (e) {
    // 바이너리 파일 등 스킵
  }
}

console.log('\n' + '═'.repeat(60));
console.log(`KRDS UX 라이팅 린팅 완료`);
console.log(`검사 모드: ${targetFile ? `단일 파일 (${targetFile})` : '전체 저장소'}`);
console.log(`검사 파일: ${files.length}개`);
console.log(`이슈 발생 파일: ${summary.length}개`);
console.log(`총 오류: ${totalErrors}건 / 총 경고: ${totalWarnings}건`);

// GitHub Actions 출력 변수 설정
const output = `total_errors=${totalErrors}\ntotal_warnings=${totalWarnings}\nissue_files=${summary.length}`;
if (process.env.GITHUB_OUTPUT) {
  fs.appendFileSync(process.env.GITHUB_OUTPUT, output + '\n');
}

// 오류가 일정 수 이상이면 실패
if (totalErrors > 50) {
  console.error(`\n❌ 오류 ${totalErrors}건 초과 (임계값: 50). 검사를 실패로 처리합니다.`);
  process.exit(1);
}
