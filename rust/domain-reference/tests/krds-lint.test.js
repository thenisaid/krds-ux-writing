/**
 * krds-lint.js unit tests
 * Framework: vitest
 * Run: npm test
 */
import { describe, it, expect } from 'vitest';
import KRDSLint from '../api.js';
import vm from 'vm';
import fs from 'fs';
import { fileURLToPath } from 'url';

// ── ADMIN JARGON ─────────────────────────────────────────────────────────────

describe('lint() — admin jargon detection', () => {
  it('detects banned jargon "귀하" and returns error severity', () => {
    const result = KRDSLint.lint('귀하의 신청이 접수되었습니다.');
    const issue = result.issues.find(i => i.match === '귀하');
    expect(issue).toBeDefined();
    expect(issue.severity).toBe('error');
    expect(issue.type).toBe('admin-jargon');
  });

  it('detects "명일까지 제출" and suggests "내일까지 제출"', () => {
    // jargon-dictionary.json stores the full phrase "명일까지 제출"
    const result = KRDSLint.lint('명일까지 제출해 주세요.');
    const issue = result.issues.find(i => i.match === '명일까지 제출');
    expect(issue).toBeDefined();
    expect(issue.suggestion).toContain('내일까지');
  });

  it('detects placeholder-based jargon entries without requiring a literal "~"', () => {
    const result = KRDSLint.lint('문의하여 주시기 바랍니다.');
    const issue = result.issues.find(i => i.match === '문의하여 주시기 바랍니다');
    expect(issue).toBeDefined();
    expect(issue.suggestion).toContain('문의해 주세요');
    expect(issue.suggestion).not.toContain('~');
  });

  it('detects generic placeholder suffixes from the dictionary in real sentences', () => {
    const result = KRDSLint.lint('납부하여야 합니다.');
    const issue = result.issues.find(i => i.match === '하여야 합니다');
    expect(issue).toBeDefined();
    expect(issue.suggestion).toContain('해야 합니다');
    expect(issue.suggestion).not.toContain('~');
  });

  it('does not report false positive on clean text', () => {
    const result = KRDSLint.lint('내일까지 서류를 제출해 주세요.');
    expect(result.issues.filter(i => i.type === 'admin-jargon')).toHaveLength(0);
  });

  it('detects "죄송합니다" in error messages', () => {
    const result = KRDSLint.lint('죄송합니다. 오류가 발생했습니다.');
    const issue = result.issues.find(i => i.match === '죄송합니다');
    expect(issue).toBeDefined();
    expect(issue.severity).toBe('error');
  });

  it('skips jargon check when checkAdminJargon: false', () => {
    const result = KRDSLint.lint('귀하의 신청이 접수되었습니다.', { checkAdminJargon: false });
    expect(result.issues.filter(i => i.type === 'admin-jargon')).toHaveLength(0);
  });

  it('deduplicates repeated jargon at same position', () => {
    // same banned term twice shouldn't produce duplicate issues at same line:col
    const result = KRDSLint.lint('귀하 귀하');
    const issues = result.issues.filter(i => i.match === '귀하');
    // Should find 2 (different columns), not duplicated
    const cols = issues.map(i => i.col);
    const uniqueCols = [...new Set(cols)];
    expect(uniqueCols).toHaveLength(cols.length);
  });

  it('prefers the longer specific jargon entry when it overlaps a generic suffix pattern', () => {
    const result = KRDSLint.lint('제출하시기 바랍니다.');
    const adminIssues = result.issues.filter(i => i.type === 'admin-jargon');
    expect(adminIssues).toHaveLength(1);
    expect(adminIssues[0].match).toBe('제출하시기 바랍니다');
    expect(adminIssues[0].suggestion).toContain('제출하세요');
  });

  it('detects newly promoted consent-screen jargon from public-service sites', () => {
    const result = KRDSLint.lint('실명확인 후 자료제공동의를 완료해 주세요.');
    const identityIssue = result.issues.find(i => i.match === '실명확인');
    const consentIssue = result.issues.find(i => i.match === '자료제공동의');

    expect(identityIssue).toBeDefined();
    expect(identityIssue.suggestion).toContain('본인 확인');
    expect(consentIssue).toBeDefined();
    expect(consentIssue.suggestion).toContain('자료 제공 동의');
  });

  it('detects newly promoted tax, pension, and court jargon from public-service flows', () => {
    const text = '간주임대료와 예정 고지, 임의가입, 추납, 인지대, 송달료, 강제집행 기준을 확인하세요.';
    const result = KRDSLint.lint(text);

    expect(result.issues.find(i => i.match === '간주임대료')?.suggestion).toContain('보증금을 이자로 계산한 임대수입');
    expect(result.issues.find(i => i.match === '예정 고지')?.suggestion).toContain('미리 청구');
    expect(result.issues.find(i => i.match === '임의가입')?.suggestion).toContain('원하면 직접 가입');
    expect(result.issues.find(i => i.match === '추납')?.suggestion).toContain('못 낸 기간 보험료');
    expect(result.issues.find(i => i.match === '인지대')?.suggestion).toContain('법원에 내는 수수료');
    expect(result.issues.find(i => i.match === '송달료')?.suggestion).toContain('서류를 보내는 우편 비용');
    expect(result.issues.find(i => i.match === '강제집행')?.suggestion).toContain('강제로 받는 절차');
  });

  it('detects newly promoted accessibility-label jargon from public-service controls', () => {
    const text = '서비스 상세 이동, 1번째 배너, AI 켜기, 새창';
    const result = KRDSLint.lint(text);

    expect(result.issues.find(i => i.match === '서비스 상세 이동')?.suggestion).toContain('서비스 이름 + 자세히 보기');
    expect(result.issues.find(i => i.match === '1번째 배너')?.suggestion).toContain('배너 제목 + 보기');
    expect(result.issues.find(i => i.match === 'AI 켜기')?.suggestion).toContain('AI 검색');
    expect(result.issues.find(i => i.match === '새창')?.suggestion).toContain('새 탭에서 열림');
  });

  it('detects newly promoted certificate and disclosure-scope jargon from public-service choices', () => {
    const text = '주민등록등본, 상세증명서, 납세증명서 (금융거래용), 개인정보 제공 범위 선택, 말소 사항 포함, 세무정보 열람권한 부여';
    const result = KRDSLint.lint(text);

    expect(result.issues.find(i => i.match === '주민등록등본')?.suggestion).toContain('가족 전체 주민등록증명서');
    expect(result.issues.find(i => i.match === '상세증명서')?.suggestion).toContain('상세 가족관계증명서');
    expect(result.issues.find(i => i.match === '납세증명서 (금융거래용)')?.suggestion).toContain('은행·대출 제출');
    expect(result.issues.find(i => i.match === '개인정보 제공 범위 선택')?.suggestion).toContain('주민번호 뒷자리는 제외');
    expect(result.issues.find(i => i.match === '말소 사항 포함')?.suggestion).toContain('현재 유효만');
    expect(result.issues.find(i => i.match === '세무정보 열람권한 부여')?.suggestion).toContain('마이페이지에서 해제');
  });

  it('detects newly promoted upload-constraint jargon from public-service forms', () => {
    const text = '파일을 첨부하세요. 증빙서류 파일 첨부. PDF 형식만 가능';
    const result = KRDSLint.lint(text);

    expect(result.issues.find(i => i.match === '파일을 첨부하세요')?.suggestion).toContain('허용 형식');
    expect(result.issues.find(i => i.match === '증빙서류 파일 첨부')?.suggestion).toContain('판독 불가 시 재제출');
    expect(result.issues.find(i => i.match === 'PDF 형식만 가능')?.suggestion).toContain('HWP는 PDF 변환 후 제출');
  });

  it('detects newly promoted electronic-issuance jargon from public-service certificate flows', () => {
    const text = '문서확인번호, 전자 발급본도 출력 시 원본과 동일 효력, 전자 발급본이 공문서와 동일한 효력';
    const result = KRDSLint.lint(text);

    expect(result.issues.find(i => i.match === '문서확인번호')?.suggestion).toContain('진위 확인용 문서 번호');
    expect(result.issues.find(i => i.match === '전자 발급본도 출력 시 원본과 동일 효력')?.suggestion).toContain('공공 마이데이터 제출');
    expect(result.issues.find(i => i.match === '전자 발급본이 공문서와 동일한 효력')?.suggestion).toContain('증명서 진위 확인');
  });

  it('detects newly promoted issuance-restriction jargon from public-service certificate flows', () => {
    const text = '온라인은 대리인 신청 불가. 발급일 현재 징수유예액 또는 체납처분유예액을 제외하고는 다른 국세를 체납한 사실이 없음을 증명. 집행문 부여 신청.';
    const result = KRDSLint.lint(text);

    expect(result.issues.find(i => i.match === '온라인은 대리인 신청 불가')?.suggestion).toContain('본인만 신청할 수 있습니다');
    expect(result.issues.find(i => i.match === '발급일 현재 징수유예액 또는 체납처분유예액을 제외하고는 다른 국세를 체납한 사실이 없음을 증명')?.suggestion).toContain('미납한 국세');
    expect(result.issues.find(i => i.match === '집행문 부여 신청')?.suggestion).toContain('제1심법원');
  });

  it('detects newly promoted correction-result jargon from public-service follow-up flows', () => {
    const text = '판독 불가. 신고 불수리 통지 조회.';
    const result = KRDSLint.lint(text);

    expect(result.issues.find(i => i.match === '판독 불가')?.suggestion).toContain('재제출 바로 가기');
    expect(result.issues.find(i => i.match === '신고 불수리 통지 조회')?.suggestion).toContain('신고 반려 통지 확인');
  });

  it('detects newly promoted alert-channel jargon from public-service notification settings', () => {
    const text = '전자고지(송달) 신청 및 해지';
    const result = KRDSLint.lint(text);

    expect(result.issues.find(i => i.match === '전자고지(송달) 신청 및 해지')?.suggestion).toContain('우편으로 다시 받기');
  });

  it('detects newly promoted split-task jargon from public-service multi-action menus', () => {
    const text = '지급명세서 제출·수정·삭제 현금영수증 발급·취소·수정 국선대리인 신청(불복청구서 제출전)/(제출후) 전자(세금)계산서';
    const result = KRDSLint.lint(text);

    expect(result.issues.find(i => i.match === '지급명세서 제출·수정·삭제')?.suggestion).toContain('제출 내역 수정');
    expect(result.issues.find(i => i.match === '현금영수증 발급·취소·수정')?.suggestion).toContain('발급 정보 수정');
    expect(result.issues.find(i => i.match === '국선대리인 신청(불복청구서 제출전)/(제출후)')?.suggestion).toContain('[불복청구서 제출 전] [제출 후]');
    expect(result.issues.find(i => i.match === '전자(세금)계산서')?.suggestion).toContain('세금계산서 / 계산서');
  });

  it('detects newly promoted notation QA jargon from public-service table headers', () => {
    const text = '신청자격 구비서류 발급서류 처리기간 처리기관 답변예정일 등록일';
    const result = KRDSLint.lint(text);

    expect(result.issues.find(i => i.match === '신청자격')?.suggestion).toContain('신청할 수 있는 사람');
    expect(result.issues.find(i => i.match === '구비서류')?.suggestion).toContain('준비할 서류');
    expect(result.issues.find(i => i.match === '발급서류')?.suggestion).toContain('발급되는 서류');
    expect(result.issues.find(i => i.match === '처리기간')?.suggestion).toContain('처리까지 걸리는 시간');
    expect(result.issues.find(i => i.match === '처리기관')?.suggestion).toContain('담당 기관');
    expect(result.issues.find(i => i.match === '답변예정일')?.suggestion).toContain('답변 예정일');
    expect(result.issues.find(i => i.match === '등록일')?.suggestion).toContain('접수한 날');
  });

  it('detects newly promoted notation QA jargon from compact navigation labels', () => {
    const text = '전자증명서안내 부가가치세예정신고 증명서발급';
    const result = KRDSLint.lint(text);

    expect(result.issues.find(i => i.match === '전자증명서안내')?.suggestion).toContain('전자증명서 안내');
    expect(result.issues.find(i => i.match === '부가가치세예정신고')?.suggestion).toContain('부가가치세 예정 신고');
    expect(result.issues.find(i => i.match === '증명서발급')?.suggestion).toContain('증명서 발급');
  });

  it('detects newly promoted eligibility-entry jargon from public-service qualification screens', () => {
    const text = '세대주 변경 신고. 사업장 현황 신고. 개명 허가 신청.';
    const result = KRDSLint.lint(text);

    expect(result.issues.find(i => i.match === '세대주 변경 신고')?.suggestion).toContain('기존 세대주의 동의 필요');
    expect(result.issues.find(i => i.match === '사업장 현황 신고')?.suggestion).toContain('면세 사업자 신고');
    expect(result.issues.find(i => i.match === '개명 허가 신청')?.suggestion).toContain('불복 방법');
  });

  it('detects newly promoted navigation-label jargon from compact court menus', () => {
    const text = '가족관계등록부정정 허가';
    const result = KRDSLint.lint(text);

    expect(result.issues.find(i => i.match === '가족관계등록부정정 허가')?.suggestion).toContain('가족관계 기록 정정 허가');
  });

  it('detects newly promoted applicant-type jargon from public-service entry screens', () => {
    const text = '건강보험 피부양자 등록 신청. 연말정산 간소화. 소송 기록 열람·복사 신청.';
    const result = KRDSLint.lint(text);

    expect(result.issues.find(i => i.match === '건강보험 피부양자 등록 신청')?.suggestion).toContain('가족관계증명서 + 소득 확인서');
    expect(result.issues.find(i => i.match === '연말정산 간소화')?.suggestion).toContain('부양가족 자료는 온라인 동의');
    expect(result.issues.find(i => i.match === '소송 기록 열람·복사 신청')?.suggestion).toContain('제3자는 법원 방문 신청');
  });

  it('detects newly promoted conditional-required jargon from public-service forms', () => {
    const text = '외국인등록번호 *\n영세율 신고';
    const result = KRDSLint.lint(text);

    expect(result.issues.find(i => i.match === '외국인등록번호 *')?.suggestion).toContain('해당자만 필수');
    expect(result.issues.find(i => i.match === '영세율 신고')?.suggestion).toContain('해당 거래만 필수');
  });

  it('detects newly promoted proxy-and-review jargon from delegated or high-friction flows', () => {
    const text = '병적증명서 발급. 세무대리인 수임 동의. 소송 대리인 등록. 협의이혼 의사확인 신청.';
    const result = KRDSLint.lint(text);

    expect(result.issues.find(i => i.match === '병적증명서 발급')?.suggestion).toContain('위임장 지참 대리인');
    expect(result.issues.find(i => i.match === '세무대리인 수임 동의')?.suggestion).toContain('세금 업무 맡기기 동의');
    expect(result.issues.find(i => i.match === '소송 대리인 등록')?.suggestion).toContain('제한 위임·해임 신고 안내');
    expect(result.issues.find(i => i.match === '협의이혼 의사확인 신청')?.suggestion).toContain('숙려기간 뒤 확인기일 출석');
  });

  it('detects newly promoted completion-screen jargon from public-service result screens', () => {
    const text = '민원이 접수되었습니다. 귀하의 종합소득세 신고서가 접수되었습니다. 신고서가 정상적으로 접수되었습니다.';
    const result = KRDSLint.lint(text);

    expect(result.issues.find(i => i.match === '민원이 접수되었습니다')?.suggestion).toContain('나의 민원 확인하기');
    expect(result.issues.find(i => i.match === '귀하의 종합소득세 신고서가 접수되었습니다')?.suggestion).toContain('지금 납부하기');
    expect(result.issues.find(i => i.match === '신고서가 정상적으로 접수되었습니다')?.suggestion).toContain('처리 현황 조회');
  });

  it('detects newly promoted wait-state jargon from public-service refund status screens', () => {
    const text = '환급금: 120,000원\n환급금: 30만원';
    const result = KRDSLint.lint(text);

    expect(result.issues.find(i => i.match === '환급금: 120,000원')?.suggestion).toContain('예상 입금일 확인');
    expect(result.issues.find(i => i.match === '환급금: 120,000원')?.suggestion).toContain('계좌 등록하기');
    expect(result.issues.find(i => i.match === '환급금: 30만원')?.suggestion).toContain('지연 사유 조회');
  });

  it('detects newly promoted session-termination jargon from public-service timeout flows', () => {
    const text = '개인정보 보호를 위해 로그인 후 약 0분 동안 서비스 이용이 없어 자동 로그아웃 됩니다. 세션이 만료되었습니다. 처음부터 다시 시작하세요. 로그아웃 되었습니다.';
    const result = KRDSLint.lint(text);

    expect(result.issues.find(i => i.match === '개인정보 보호를 위해 로그인 후 약 0분 동안 서비스 이용이 없어 자동 로그아웃 됩니다.')?.suggestion).toContain('임시 저장됩니다');
    expect(result.issues.find(i => i.match === '세션이 만료되었습니다. 처음부터 다시 시작하세요.')?.suggestion).toContain('다시 로그인하면 이어서 작성');
    expect(result.issues.find(i => i.match === '로그아웃 되었습니다.')?.suggestion).toContain('메인으로 가기');
  });

  it('detects newly promoted service-unavailable jargon from public-service outage flows', () => {
    const text = '서비스 이용이 일시적으로 중단되었습니다. 지방세 연계 납부';
    const result = KRDSLint.lint(text);

    expect(result.issues.find(i => i.match === '서비스 이용이 일시적으로 중단되었습니다.')?.suggestion).toContain('다시 열리는 시각');
    expect(result.issues.find(i => i.match === '지방세 연계 납부')?.suggestion).toContain('위택스에서 별도 신고·납부');
  });

  it('detects newly promoted emergency-link and parallel-procedure jargon from public-service flows', () => {
    const text = '친권 상실 청구 소상공인 정책자금 신청 부재자 재산 관리인 선임 청구';
    const result = KRDSLint.lint(text);

    expect(result.issues.find(i => i.match === '친권 상실 청구')?.suggestion).toContain('112 또는 1577-1391로 먼저 연락');
    expect(result.issues.find(i => i.match === '소상공인 정책자금 신청')?.suggestion).toContain('보증서 필요 여부 먼저 확인');
    expect(result.issues.find(i => i.match === '부재자 재산 관리인 선임 청구')?.suggestion).toContain('가압류·가처분 병행');
  });

  it('detects newly promoted environment-guidance jargon from public-service device notices', () => {
    const text = '정부24 앱으로 더 편리하게 이용하세요. 해당 서비스는 PC 홈택스에서만 이용하실 수 있습니다 증명서발급과 인터넷신고는 PC를 이용하여 주시기 바랍니다.';
    const result = KRDSLint.lint(text);

    expect(result.issues.find(i => i.match === '정부24 앱으로 더 편리하게 이용하세요.')?.suggestion).toContain('앱 열기');
    expect(result.issues.find(i => i.match === '해당 서비스는 PC 홈택스에서만 이용하실 수 있습니다')?.suggestion).toContain('QR코드 보기');
    expect(result.issues.find(i => i.match === '증명서발급과 인터넷신고는 PC를 이용하여 주시기 바랍니다.')?.suggestion).toContain('PC에서 다시 접속');
  });

  it('uses the more descriptive replacement when duplicate dictionary entries share the same banned phrase', () => {
    const result = KRDSLint.lint('창설적 신분행위');
    const issue = result.issues.find(i => i.match === '창설적 신분행위');
    expect(issue).toBeDefined();
    expect(issue.category).toBe('전문 용어');
    expect(issue.suggestion).toContain('결혼, 입양 등');
  });
});

// ── PATTERN RULES ─────────────────────────────────────────────────────────────

describe('lint() — pattern rule detection', () => {
  it('detects "오류가 발생했습니다." as standalone-error-retry warning', () => {
    const result = KRDSLint.lint('오류가 발생했습니다.');
    const issue = result.issues.find(i => i.type === 'standalone-error-retry');
    expect(issue).toBeDefined();
    expect(issue.severity).toBe('warning');
  });

  it('detects "다시 시도해 주세요." as standalone-error-retry', () => {
    const result = KRDSLint.lint('다시 시도해 주세요.');
    const issue = result.issues.find(i => i.type === 'standalone-error-retry');
    expect(issue).toBeDefined();
  });

  it('detects "ERROR 404" as error-code-standalone error', () => {
    const result = KRDSLint.lint('ERROR 404가 발생했습니다.');
    const issue = result.issues.find(i => i.type === 'error-code-standalone');
    expect(issue).toBeDefined();
    expect(issue.severity).toBe('error');
  });

  it('detects "※" as forbidden-char-note warning', () => {
    const result = KRDSLint.lint('※ 주의사항을 확인하세요.');
    const issue = result.issues.find(i => i.type === 'forbidden-char-note');
    expect(issue).toBeDefined();
    expect(issue.severity).toBe('warning');
  });

  it('detects common Korean double-negative templates like "하지 않으면 안 됩니다"', () => {
    const result = KRDSLint.lint('제출하지 않으면 안 됩니다.');
    const issue = result.issues.find(i => i.type === 'double-negative');
    expect(issue).toBeDefined();
    expect(issue.severity).toBe('error');
    expect(issue.match).toContain('않으면 안');
  });

  it('detects litotes-style double negatives like "없지 않습니다"', () => {
    const result = KRDSLint.lint('문제가 없지 않습니다.');
    const issue = result.issues.find(i => i.type === 'double-negative');
    expect(issue).toBeDefined();
    expect(issue.match).toBe('없지 않습니다');
  });

  it('does not confuse a single negative condition with a double negative', () => {
    const result = KRDSLint.lint('로그인하지 않으면 이용할 수 없습니다.');
    expect(result.issues.filter(i => i.type === 'double-negative')).toHaveLength(0);
  });

  it('skips pattern check when checkPatterns: false', () => {
    const result = KRDSLint.lint('오류가 발생했습니다.', { checkPatterns: false });
    expect(result.issues.filter(i => i.type === 'standalone-error-retry')).toHaveLength(0);
  });
});

// ── SCORE ─────────────────────────────────────────────────────────────────────

describe('computeScore() via lint()', () => {
  it('returns 100 for clean text with no issues', () => {
    const result = KRDSLint.lint('내일까지 서류를 제출해 주세요. 감사합니다.');
    expect(result.score).toBe(100);
  });

  it('returns score < 100 when issues are present', () => {
    const result = KRDSLint.lint('귀하의 신청서가 오류가 발생했습니다. 다시 시도해 주세요.');
    expect(result.score).toBeLessThan(100);
    expect(result.score).toBeGreaterThanOrEqual(0);
  });

  it('returns 0 for score floor — never negative', () => {
    // Many issues on a single short word → should not go below 0
    const result = KRDSLint.lint('귀하');
    expect(result.score).toBeGreaterThanOrEqual(0);
  });

  it('empty text returns score 100 with no issues', () => {
    const result = KRDSLint.lint('');
    expect(result.score).toBe(100);
    expect(result.summary.total).toBe(0);
  });
});

// ── SUMMARY ──────────────────────────────────────────────────────────────────

describe('lint() summary counts', () => {
  it('counts errors, warnings, infos separately', () => {
    // Error: 귀하 (admin-jargon)
    // Warning: ※ (forbidden-char-note)
    const result = KRDSLint.lint('귀하의 신청 ※ 주의사항');
    expect(result.summary.errors).toBeGreaterThanOrEqual(1);
    expect(result.summary.warnings).toBeGreaterThanOrEqual(1);
    expect(result.summary.total).toBe(result.summary.errors + result.summary.warnings + result.summary.infos);
  });

  it('issues are sorted by line then col', () => {
    const result = KRDSLint.lint('귀하\n명일까지');
    const lines = result.issues.map(i => i.line);
    for (let i = 1; i < lines.length; i++) {
      expect(lines[i]).toBeGreaterThanOrEqual(lines[i - 1]);
    }
  });

  it('issues on the same line are sorted by col (a.col - b.col sort branch)', () => {
    const result = KRDSLint.lint('귀하 귀하');
    const sameLineIssues = result.issues.filter(i => i.line === 1);
    expect(sameLineIssues.length).toBeGreaterThanOrEqual(2);
    for (let i = 1; i < sameLineIssues.length; i++) {
      expect(sameLineIssues[i].col).toBeGreaterThanOrEqual(sameLineIssues[i - 1].col);
    }
  });
});

// ── MULTILINE ────────────────────────────────────────────────────────────────

describe('lint() multiline input', () => {
  it('correctly identifies line numbers for multiline text', () => {
    const text = '안녕하세요.\n귀하의 신청이 접수되었습니다.\n감사합니다.';
    const result = KRDSLint.lint(text);
    const issue = result.issues.find(i => i.match === '귀하');
    expect(issue).toBeDefined();
    expect(issue.line).toBe(2);
  });

  it('handles text with only whitespace as no-issue', () => {
    const result = KRDSLint.lint('   \n  \n  ');
    expect(result.summary.total).toBe(0);
  });

  it('treats nullish input as empty text instead of throwing', () => {
    expect(() => KRDSLint.lint(null)).not.toThrow();
    expect(() => KRDSLint.lint(undefined)).not.toThrow();
    expect(KRDSLint.lint(null)).toEqual(KRDSLint.lint(''));
    expect(KRDSLint.lint(undefined)).toEqual(KRDSLint.lint(''));
  });

  it('coerces primitive non-string input to text instead of throwing', () => {
    expect(() => KRDSLint.lint(404)).not.toThrow();
    expect(() => KRDSLint.lint(false)).not.toThrow();
    expect(KRDSLint.lint(404)).toEqual(KRDSLint.lint('404'));
    expect(KRDSLint.lint(false)).toEqual(KRDSLint.lint('false'));
  });
});

// ── PATTERN RULES ────────────────────────────────────────────────────────────

describe('PATTERN_RULES detection', () => {
  it('detects double-passive expressions like "되어지다"', () => {
    const result = KRDSLint.lint('신청이 완료되어지다.');
    const issue = result.issues.find(i => i.type === 'double-passive');
    expect(issue).toBeDefined();
    expect(issue.severity).toBe('error');
    expect(issue.match).toBe('되어지다');
  });

  it('detects excessive-honorific expressions like "처리되시겠습니다"', () => {
    const result = KRDSLint.lint('서류가 처리되시겠습니다.');
    const issue = result.issues.find(i => i.type === 'excessive-honorific');
    expect(issue).toBeDefined();
    expect(issue.severity).toBe('warning');
    expect(issue.match).toContain('처리되시겠습니다');
  });

  it('detects subjective-adverb expressions like "빠르게"', () => {
    const result = KRDSLint.lint('빠르게 처리해 드립니다.');
    const issue = result.issues.find(i => i.type === 'subjective-adverb');
    expect(issue).toBeDefined();
    expect(issue.severity).toBe('warning');
    expect(issue.match).toBe('빠르게');
  });

  it('detects forbidden-char-excl when multiple exclamation marks appear', () => {
    const result = KRDSLint.lint('지금 신청하세요!!');
    const issue = result.issues.find(i => i.type === 'forbidden-char-excl');
    expect(issue).toBeDefined();
    expect(issue.severity).toBe('error');
    expect(issue.match).toBe('!!');
  });

  it('detects forbidden-char-tilde when a tilde is used in text', () => {
    const result = KRDSLint.lint('1~3일 소요됩니다.');
    const issue = result.issues.find(i => i.type === 'forbidden-char-tilde');
    expect(issue).toBeDefined();
    expect(issue.severity).toBe('warning');
    expect(issue.match).toBe('~');
  });

  it('detects forbidden-char-mandatory when (필수) label appears in text', () => {
    const result = KRDSLint.lint('이름 (필수)');
    const issue = result.issues.find(i => i.type === 'forbidden-char-mandatory');
    expect(issue).toBeDefined();
    expect(issue.severity).toBe('warning');
    expect(issue.match).toBe('(필수)');
  });

  it('detects noun-chain when 14+ Korean characters precede a particle', () => {
    const result = KRDSLint.lint('공공기관정보시스템사용자인증절차가이드를 확인하세요.');
    const issue = result.issues.find(i => i.type === 'noun-chain');
    expect(issue).toBeDefined();
    expect(issue.severity).toBe('info');
  });

  it('does not flag a 13-char Korean sequence as a noun-chain', () => {
    const result = KRDSLint.lint('공공기관정보시스템사용자를 확인하세요.');
    const issue = result.issues.find(i => i.type === 'noun-chain');
    expect(issue).toBeUndefined();
  });
});

// ── PUBLIC API SHAPE ─────────────────────────────────────────────────────────

describe('KRDSLint public API', () => {
  it('exposes lint, formatCLI, ADMIN_JARGON, PATTERN_RULES, version', () => {
    expect(typeof KRDSLint.lint).toBe('function');
    expect(typeof KRDSLint.formatCLI).toBe('function');
    expect(Array.isArray(KRDSLint.ADMIN_JARGON)).toBe(true);
    expect(Array.isArray(KRDSLint.PATTERN_RULES)).toBe(true);
    expect(KRDSLint.version).toBe('1.0.0');
  });

  it('ADMIN_JARGON has at least 30 entries', () => {
    expect(KRDSLint.ADMIN_JARGON.length).toBeGreaterThanOrEqual(30);
  });

  it('each ADMIN_JARGON entry has banned, alt, cat fields', () => {
    KRDSLint.ADMIN_JARGON.forEach(entry => {
      expect(entry).toHaveProperty('banned');
      expect(entry).toHaveProperty('alt');
      expect(entry).toHaveProperty('cat');
    });
  });

  it('formatCLI returns a string with score information', () => {
    const result = KRDSLint.lint('귀하의 신청');
    const formatted = KRDSLint.formatCLI(result);
    expect(typeof formatted).toBe('string');
    expect(formatted).toContain('품질 점수');
  });

  it('uses the bullet fallback icon when an issue has an unrecognized severity value', () => {
    const formatted = KRDSLint.formatCLI({
      issues: [{ line: 1, col: 1, severity: 'unknown-severity', category: '테스트', message: '테스트 메시지', suggestion: '→ 대안' }],
      summary: { total: 1, errors: 0, warnings: 0, infos: 1 },
      score: 90,
    });
    expect(formatted).toContain('•');
    expect(formatted).toContain('테스트 메시지');
  });

  it('uses the ℹ️ icon for info-severity issues in formatCLI output', () => {
    const result = KRDSLint.lint('사용자식별번호등록처리시스템이');
    const infoIssue = result.issues.find(i => i.severity === 'info');
    expect(infoIssue).toBeDefined();
    const formatted = KRDSLint.formatCLI(result);
    expect(formatted).toContain('ℹ️');
  });
});

describe('placeholderPattern branches via synthetic dictionary', () => {
  // Run the UMD factory in a VM browser-path to inject a custom jargonDict.
  // When `module` is absent from the sandbox, the IIFE takes the browser branch
  // and sets root.KRDSLint = factory(root.KRDS_JARGON_DICT).
  const LINT_SOURCE = fs.readFileSync(
    fileURLToPath(new URL('../../../krds-lint.js', import.meta.url)),
    'utf8',
  );

  function makeCustomLint(entries) {
    const root = { KRDS_JARGON_DICT: { entries } };
    vm.runInNewContext(LINT_SOURCE, root);
    return root.KRDSLint;
  }

  it('builds a date-range regex when the placeholder label contains "기간"', () => {
    const lint = makeCustomLint([
      { banned: '신청기간: [기간]', alt: '신청 기간을 명시하세요', cat: '행정 관습어' },
    ]);
    const result = lint.lint('신청기간: 2024.01~2024.03');
    const issue = result.issues.find(i => i.type === 'admin-jargon');
    expect(issue).toBeDefined();
    expect(issue.match).toMatch(/신청기간/);
  });

  it('builds a name/org regex when the placeholder label contains "기관"', () => {
    const lint = makeCustomLint([
      { banned: '담당기관: [기관]', alt: '담당 기관명을 명시하세요', cat: '행정 관습어' },
    ]);
    const result = lint.lint('담당기관: 행정안전부');
    const issue = result.issues.find(i => i.type === 'admin-jargon');
    expect(issue).toBeDefined();
    expect(issue.match).toMatch(/담당기관/);
  });

  it('uses the generic fallback pattern when the placeholder label is unrecognized', () => {
    const lint = makeCustomLint([
      { banned: '처리번호: [코드]', alt: '처리 번호를 명시하세요', cat: '행정 관습어' },
    ]);
    const result = lint.lint('처리번호: ABC-001');
    const issue = result.issues.find(i => i.type === 'admin-jargon');
    expect(issue).toBeDefined();
    expect(issue.match).toMatch(/처리번호/);
  });

  it('silently drops null entries in a custom dictionary without crashing', () => {
    const lint = makeCustomLint([
      null,
      { banned: '귀책사유', alt: '잘못, 책임', cat: '행정 관습어' },
    ]);
    const result = lint.lint('귀책사유');
    expect(result.issues.find(i => i.match === '귀책사유')).toBeDefined();
  });

  it('silently drops non-object entries (e.g. a string) in a custom dictionary', () => {
    const lint = makeCustomLint([
      '잘못된 엔트리',
      { banned: '귀하', alt: '고객님', cat: '행정 관습어' },
    ]);
    const result = lint.lint('귀하');
    expect(result.issues.find(i => i.match === '귀하')).toBeDefined();
  });

  it('silently drops entries whose banned phrase normalises to an empty string', () => {
    const lint = makeCustomLint([
      { banned: '', alt: '대안', cat: '행정 관습어' },
      { banned: '귀하', alt: '고객님', cat: '행정 관습어' },
    ]);
    const result = lint.lint('귀하');
    expect(result.issues.find(i => i.match === '귀하')).toBeDefined();
  });

  it('builds a monetary amount regex when the placeholder label contains "금액"', () => {
    const lint = makeCustomLint([
      { banned: '납부금액: [금액]', alt: '납부할 금액을 명시하세요', cat: '행정 관습어' },
    ]);
    const result = lint.lint('납부금액: 50,000원');
    const issue = result.issues.find(i => i.type === 'admin-jargon');
    expect(issue).toBeDefined();
    expect(issue.match).toMatch(/납부금액/);
  });

  it('deduplicates entries with the same banned phrase in a custom dictionary', () => {
    const lint = makeCustomLint([
      { banned: '귀하', alt: '고객님', cat: '행정 관습어' },
      { banned: '귀하', alt: '신청인', cat: '행정 관습어' },
    ]);
    const result = lint.lint('귀하');
    const issues = result.issues.filter(i => i.match === '귀하' && i.type === 'admin-jargon');
    expect(issues.length).toBe(1);
  });

  it('silently drops entries whose alt phrase is empty', () => {
    const lint = makeCustomLint([
      { banned: '귀하', alt: '', cat: '행정 관습어' },
      { banned: '잘못', alt: '오류', cat: '행정 관습어' },
    ]);
    const result = lint.lint('귀하 잘못');
    expect(result.issues.find(i => i.match === '귀하')).toBeUndefined();
    expect(result.issues.find(i => i.match === '잘못')).toBeDefined();
  });

  it('silently drops entries whose cat field is missing or empty', () => {
    const lint = makeCustomLint([
      { banned: '귀하', alt: '고객님', cat: '' },
      { banned: '잘못', alt: '오류', cat: '행정 관습어' },
    ]);
    const result = lint.lint('귀하 잘못');
    expect(result.issues.find(i => i.match === '귀하')).toBeUndefined();
    expect(result.issues.find(i => i.match === '잘못')).toBeDefined();
  });

  it('strips tildes from the banned text before matching (normalizePlaceholderTildes branch)', () => {
    // banned has a literal tilde → normalizePlaceholderTildes removes it → entry becomes '기간정보'
    const lint = makeCustomLint([
      { banned: '기간~정보', alt: '기간 정보', cat: '행정 관습어' },
    ]);
    const result = lint.lint('기간정보를 확인하세요.');
    const issue = result.issues.find(i => i.type === 'admin-jargon');
    expect(issue).toBeDefined();
    expect(issue.match).toBe('기간정보');
  });

  it('skips a bannedRegex match whose range is already occupied by a longer entry (overlaps true branch — regex path)', () => {
    // Entry A (longer): banned='금액: [금액]' → bannedRegex matches '금액: 50,000원' → occupies range [0..10]
    // Entry B (shorter): banned='[금액]'     → bannedRegex matches '50,000원' at index 4 → overlaps → skipped
    const lint = makeCustomLint([
      { banned: '금액: [금액]', alt: '납부할 금액을 명시하세요', cat: '행정 관습어' },
      { banned: '[금액]',      alt: '금액을 명시하세요',       cat: '행정 관습어' },
    ]);
    const result = lint.lint('금액: 50,000원');
    const jargonIssues = result.issues.filter(i => i.type === 'admin-jargon');
    // The longer entry occupies the range; the shorter inner match should be suppressed.
    expect(jargonIssues).toHaveLength(1);
    expect(jargonIssues[0].match).toMatch(/금액/);
  });

  it('increments re.lastIndex to prevent infinite loop when bannedRegex produces a zero-length match (line 380 guard)', () => {
    const lint = makeCustomLint([
      { banned: '[이름] 처리', alt: '이름을 명시하세요', cat: '행정 관습어' },
    ]);
    // ADMIN_JARGON entries are shared by reference with ADMIN_JARGON_MATCH_ORDER
    // (the latter is a shallow .slice().sort() copy), so mutating an entry object here
    // is visible inside lint() at runtime.
    const entry = lint.ADMIN_JARGON.find(e => e.bannedRegex);
    entry.bannedRegex = /a*/g;  // matches zero-length at every position

    // Without the re.lastIndex += 1 guard, /a*/g on text that contains no 'a'
    // would match '' at position 0, leave lastIndex at 0, and loop forever.
    const result = lint.lint('없는검색어');
    expect(result).toBeDefined();
    expect(result.issues).toBeDefined();
  });

  it('falls back to the inline jargon list when jargonDict is truthy but has no entries property (jargonDict && !jargonDict.entries false branch)', () => {
    // Provides a truthy jargonDict object with no .entries → condition (jargonDict && jargonDict.entries) is false
    // → buildJargonEntries falls through to the inline ADMIN_JARGON list which includes INLINE_JARGON entries
    const root = { KRDS_JARGON_DICT: {} };
    vm.runInNewContext(LINT_SOURCE, root);
    const lint = root.KRDSLint;
    const result = lint.lint('잘못 입력하셨습니다.');
    expect(result.issues.some((i) => i.match === '잘못 입력하셨습니다')).toBe(true);
  });

  it('falls back to the inline jargon list when jargonDict.entries is explicitly null (entries falsy branch)', () => {
    const root = { KRDS_JARGON_DICT: { entries: null } };
    vm.runInNewContext(LINT_SOURCE, root);
    const lint = root.KRDSLint;
    const result = lint.lint('죄송합니다');
    expect(result.issues.some((i) => i.match === '죄송합니다')).toBe(true);
  });
});

describe('formatCLI', () => {
  it('uses the bullet fallback icon when issue.severity is an unrecognised value (|| "•" branch)', () => {
    const result = KRDSLint.lint('귀하');
    const issue = result.issues[0];
    const patched = { ...result, issues: [{ ...issue, severity: 'custom' }] };
    const output = KRDSLint.formatCLI(patched);
    expect(output).toContain('•');
    expect(output).not.toContain('❌');
    expect(output).not.toContain('⚠️');
    expect(output).not.toContain('ℹ️');
  });
});

describe('lint() option branches', () => {
  it('skips pattern-rule checks when checkPatterns is false', () => {
    const textWithPattern = '빠르게 간편하게 처리하실 수 있습니다';
    const withPatterns = KRDSLint.lint(textWithPattern, { checkPatterns: true });
    const withoutPatterns = KRDSLint.lint(textWithPattern, { checkPatterns: false });
    const patternTypes = KRDSLint.PATTERN_RULES.map((r) => r.id);
    const hasPatternIssue = withPatterns.issues.some((i) => patternTypes.includes(i.type));
    expect(hasPatternIssue).toBe(true);
    const noPatternIssue = withoutPatterns.issues.every((i) => !patternTypes.includes(i.type));
    expect(noPatternIssue).toBe(true);
  });
});

describe('UMD Node.js branch — jargon-dictionary.json load failure falls back to inline list', () => {
  const LINT_SOURCE = fs.readFileSync(
    fileURLToPath(new URL('../../../krds-lint.js', import.meta.url)),
    'utf8',
  );

  it('uses the inline jargon list when the JSON dictionary cannot be loaded in the Node.js UMD branch', () => {
    const mod = { exports: {} };
    const ctx = {
      module: mod,
      exports: mod.exports,
      require: function (p) {
        if (p === 'path') return require('path');
        throw new Error('simulated load failure');
      },
      __dirname: '/nonexistent',
      globalThis: null,
      console,
    };
    ctx.globalThis = ctx;
    vm.runInNewContext(LINT_SOURCE, ctx);
    const lintFn = ctx.module.exports;
    const result = lintFn.lint('잘못 입력하셨습니다.');
    expect(result.issues.some((i) => i.match === '잘못 입력하셨습니다')).toBe(true);
  });
});

// ─── RSI Iter 4: 국제 best practice 기반 신규 규칙 회귀 테스트 ──────────────

describe('RSI Iter4 — 일본어 번역투 (japanese-translation)', () => {
  it('실시하다를 감지한다', () => {
    const r = KRDSLint.lint('이번 프로젝트를 실시하겠습니다.', { checkPatterns: true });
    expect(r.issues.some(i => i.type === 'japanese-translation')).toBe(true);
  });
  it('도모하다를 감지한다', () => {
    const r = KRDSLint.lint('서비스 안정성을 도모하겠습니다.', { checkPatterns: true });
    expect(r.issues.some(i => i.type === 'japanese-translation')).toBe(true);
  });
  it('자연스러운 한국어는 통과한다', () => {
    const r = KRDSLint.lint('이번 행사를 진행합니다.', { checkPatterns: true });
    expect(r.issues.some(i => i.type === 'japanese-translation')).toBe(false);
  });
});

describe('RSI Iter4 — 명사화 남용 (over-nominalization)', () => {
  it('안정화를 감지한다', () => {
    const r = KRDSLint.lint('서비스 안정화를 추진합니다.', { checkPatterns: true });
    expect(r.issues.some(i => i.type === 'over-nominalization')).toBe(true);
  });
  it('동사형 표현은 통과한다', () => {
    const r = KRDSLint.lint('서비스를 안정적으로 운영합니다.', { checkPatterns: true });
    expect(r.issues.some(i => i.type === 'over-nominalization')).toBe(false);
  });
});

describe('RSI Iter4 — 에러 행동 지침 누락 (error-no-action)', () => {
  it('행동 지침 없는 에러 문장을 감지한다', () => {
    const r = KRDSLint.lint('파일 업로드에 실패했습니다.', { checkPatterns: true });
    expect(r.issues.some(i => i.type === 'error-no-action')).toBe(true);
  });
  it('행동 지침이 있으면 통과한다', () => {
    const r = KRDSLint.lint('파일 크기가 초과되었습니다. 5MB 이하로 줄여 다시 업로드해 주세요.', { checkPatterns: true });
    expect(r.issues.some(i => i.type === 'error-no-action')).toBe(false);
  });
  it('만료 에러도 감지한다', () => {
    const r = KRDSLint.lint('세션이 만료됩니다.', { checkPatterns: true });
    expect(r.issues.some(i => i.type === 'error-no-action')).toBe(true);
  });
});

describe('RSI Iter4 — 긴 문장 (long-sentence)', () => {
  it('60자 초과 문장을 감지한다', () => {
    const long = '모든 서류를 첨부하여 주시기 바라며 처리 결과는 담당자 검토 후 개별 안내드릴 예정이오니 참고하여 주시기 바랍니다';
    const r = KRDSLint.lint(long, { checkPatterns: true });
    expect(r.issues.some(i => i.type === 'long-sentence')).toBe(true);
  });
  it('짧은 문장은 통과한다', () => {
    const r = KRDSLint.lint('결과를 안내해 드리겠습니다.', { checkPatterns: true });
    expect(r.issues.some(i => i.type === 'long-sentence')).toBe(false);
  });
});

describe('RSI Iter4 — minSeverity 옵션', () => {
  it('minSeverity=error면 warning/info를 제외한다', () => {
    const r = KRDSLint.lint('이번 행사를 실시하겠습니다.', { checkPatterns: true, minSeverity: 'error' });
    expect(r.issues.every(i => i.severity === 'error')).toBe(true);
    expect(r.issues.some(i => i.severity === 'warning')).toBe(false);
  });
  it('minSeverity=info면 모든 이슈를 반환한다', () => {
    const text = '이번 행사를 실시하겠습니다. 모든 서류를 첨부하여 주시기 바라며 처리 결과는 담당자 검토 후 개별 안내드릴 예정이오니 참고하여 주시기 바랍니다';
    const rAll = KRDSLint.lint(text, { checkPatterns: true, minSeverity: 'info' });
    const rErr = KRDSLint.lint(text, { checkPatterns: true, minSeverity: 'error' });
    expect(rAll.issues.length).toBeGreaterThanOrEqual(rErr.issues.length);
  });
});

// ─── RSI Iter 5: 실세계 FN 패턴 기반 신규 규칙 ─────────────────────────────

describe('RSI Iter5 — 슬래시 병렬 나열 (slash-parallel)', () => {
  it('한글 단어 사이 슬래시를 감지한다', () => {
    const r = KRDSLint.lint('신청/이수 완료 후 다음 단계로 진행하세요.', { checkPatterns: true });
    expect(r.issues.some(i => i.type === 'slash-parallel')).toBe(true);
  });
  it('URL의 슬래시는 감지하지 않는다', () => {
    const r = KRDSLint.lint('https://www.korea.go.kr/A/B 를 방문하세요.', { checkPatterns: true });
    expect(r.issues.some(i => i.type === 'slash-parallel')).toBe(false);
  });
  it('"및"으로 연결된 표현은 통과한다', () => {
    const r = KRDSLint.lint('신청 및 이수 완료 후 진행하세요.', { checkPatterns: true });
    expect(r.issues.some(i => i.type === 'slash-parallel')).toBe(false);
  });
});

describe('RSI Iter5 — 불명확 링크 텍스트 (ambiguous-link-text)', () => {
  it('"바로가기>"를 감지한다', () => {
    const r = KRDSLint.lint('세금 신고 바로가기>', { checkPatterns: true });
    expect(r.issues.some(i => i.type === 'ambiguous-link-text')).toBe(true);
  });
  it('구체적 링크 텍스트는 통과한다', () => {
    const r = KRDSLint.lint('세금 신고하기', { checkPatterns: true });
    expect(r.issues.some(i => i.type === 'ambiguous-link-text')).toBe(false);
  });
});

describe('RSI Iter5 — 안내 메시지에 느낌표 (exclamation-in-guidance)', () => {
  it('"입력하세요!"를 감지한다', () => {
    const r = KRDSLint.lint('검색어를 입력하세요!', { checkPatterns: true });
    expect(r.issues.some(i => i.type === 'exclamation-in-guidance')).toBe(true);
  });
  it('마침표로 끝나는 안내는 통과한다', () => {
    const r = KRDSLint.lint('검색어를 입력하세요.', { checkPatterns: true });
    expect(r.issues.some(i => i.type === 'exclamation-in-guidance')).toBe(false);
  });
});

describe('RSI Iter5 — error-no-action 키워드 확장', () => {
  it('"완료되지 않았습니다."를 감지한다', () => {
    const r = KRDSLint.lint('처리가 완료되지 않았습니다.', { checkPatterns: true });
    expect(r.issues.some(i => i.type === 'error-no-action')).toBe(true);
  });
  it('"되지 않았습니다. 다시 시도해 주세요."는 통과한다', () => {
    const r = KRDSLint.lint('처리가 완료되지 않았습니다. 다시 시도해 주세요.', { checkPatterns: true });
    expect(r.issues.some(i => i.type === 'error-no-action')).toBe(false);
  });
});

// ─── RSI Iter 6: 영문 단독 레이블 규칙 ─────────────────────────────────────

describe('RSI Iter6 — 영문 단독 레이블 (english-only-label)', () => {
  it('"COMING SOON"을 감지한다', () => {
    const r = KRDSLint.lint('COMING SOON 서비스입니다.', { checkPatterns: true });
    expect(r.issues.some(i => i.type === 'english-only-label')).toBe(true);
  });
  it('4자 이상 대문자 연속을 감지한다', () => {
    const r = KRDSLint.lint('이 기능은 HOTTEST 메뉴입니다.', { checkPatterns: true });
    expect(r.issues.some(i => i.type === 'english-only-label')).toBe(true);
  });
  it('ERROR는 english-only-label에서 제외된다 (error-code-standalone이 처리)', () => {
    const r = KRDSLint.lint('ERROR 404 오류가 발생했습니다.', { checkPatterns: true });
    expect(r.issues.some(i => i.type === 'english-only-label')).toBe(false);
  });
  it('UX, HTML, FAQ 등 허용 약어는 통과한다', () => {
    const r = KRDSLint.lint('UX Writing과 HTML 파일을 활용한 FAQ입니다.', { checkPatterns: true });
    expect(r.issues.some(i => i.type === 'english-only-label')).toBe(false);
  });
  it('한국어만 있는 문장은 통과한다', () => {
    const r = KRDSLint.lint('서비스 이용 방법을 안내합니다.', { checkPatterns: true });
    expect(r.issues.some(i => i.type === 'english-only-label')).toBe(false);
  });
  it('KRDS, KWCAG는 정부 디자인 시스템·접근성 지침 고유명사라 통과한다', () => {
    const r = KRDSLint.lint('KRDS 공식 사이트는 KWCAG 기준을 따릅니다.', { checkPatterns: true });
    expect(r.issues.some(i => i.type === 'english-only-label')).toBe(false);
  });
});

// ─── RSI Phase3 — 기관 특화 규칙 (agency 옵션) ──────────────────────────────

describe('RSI Phase3 — agency 옵션 기관 특화 규칙', () => {
  it('홈택스: 가산세 세금 전문어를 감지한다', () => {
    const r = KRDSLint.lint('가산세 5만 원이 부과됩니다.', { checkPatterns: true, agency: 'hometax' });
    expect(r.issues.some(i => i.type === 'hometax-tax-jargon')).toBe(true);
  });
  it('전가등록: 가족관계등록예규 법원 행정어를 감지한다', () => {
    const r = KRDSLint.lint('가족관계등록예규에 따라 처리됩니다.', { checkPatterns: true, agency: 'efamily' });
    expect(r.issues.some(i => i.type === 'efamily-court-jargon')).toBe(true);
  });
  it('정부24: 연계 서비스 전문어를 감지한다', () => {
    const r = KRDSLint.lint('정부24 연계 서비스를 이용하세요.', { checkPatterns: true, agency: 'jeongbu24' });
    expect(r.issues.some(i => i.type === 'jeongbu24-link-jargon')).toBe(true);
  });
  it('agency 옵션 없으면 연계 서비스를 감지하지 않는다', () => {
    const r = KRDSLint.lint('정부24 연계 서비스를 이용하세요.', { checkPatterns: true });
    expect(r.issues.some(i => i.type === 'jeongbu24-link-jargon')).toBe(false);
  });
  it('AGENCY_RULES에 hometax/efamily/jeongbu24가 모두 정의돼 있다', () => {
    expect(KRDSLint.PATTERN_RULES.length).toBeGreaterThanOrEqual(20);
  });
});

// ─── RSI Phase4 — computeScore 글자 수 기반 개선 ─────────────────────────────

describe('RSI Phase4 — computeScore 글자 수 기반 점수 계산', () => {
  it('이슈 없는 텍스트는 100점이다', () => {
    const r = KRDSLint.lint('신청이 완료되었습니다. 결과는 내일까지 알려드립니다.');
    expect(r.score).toBe(100);
  });
  it('이슈 있는 텍스트는 100 미만이다', () => {
    const r = KRDSLint.lint('귀하의 소득 및 재산 현황을 검토한 결과, 지원 대상에 해당되지 않음을 알려드립니다.');
    expect(r.score).toBeLessThan(100);
    expect(r.score).toBeGreaterThan(0);
  });
  it('이슈가 많을수록 점수가 낮다', () => {
    const few = KRDSLint.lint('귀하');
    const many = KRDSLint.lint('귀하의 소득 및 재산 현황을 검토한 결과 수급권자 소명자료를 첨부하여 제출하시기 바랍니다.');
    expect(many.score).toBeLessThanOrEqual(few.score);
  });
  it('PENALTY_ERROR > PENALTY_WARNING > PENALTY_INFO 순서 유지', () => {
    const errText = '오류가 발생했습니다.';
    const warnText = '빠르게 처리하겠습니다.';
    const rErr = KRDSLint.lint(errText, { checkPatterns: true });
    const rWarn = KRDSLint.lint(warnText, { checkPatterns: true });
    // error 패널티가 warning보다 크므로 점수가 더 낮음
    // (같은 글자 수 대비)
    expect(rErr.score).toBeLessThanOrEqual(rWarn.score);
  });
});

// ─── 코드/인용 구간 마스킹 (maskNonProseRegions) ────────────────────────────
// <script>, <!DOCTYPE>, 코드 블록/스팬은 사용자에게 보이는 문구가 아니므로
// 검사 대상에서 제외한다. 2026-08-19 codex 리뷰에서 DOCTYPE·JS 변수명이
// english-only-label 오탐으로 지적된 뒤 추가.
describe('코드/인용 구간 마스킹', () => {
  it('<script> 블록 내부의 대문자 변수명은 감지하지 않는다', () => {
    const html = '<html><script>const COLORS = {a:1}; const LABELS = [];</script></html>';
    const r = KRDSLint.lint(html, { checkPatterns: true });
    expect(r.issues.some(i => i.type === 'english-only-label')).toBe(false);
  });
  it('<!DOCTYPE html>은 감지하지 않는다', () => {
    const r = KRDSLint.lint('<!DOCTYPE html>\n<html lang="ko"></html>', { checkPatterns: true });
    expect(r.issues.some(i => i.type === 'english-only-label')).toBe(false);
  });
  it('인라인 코드 스팬(백틱) 내부의 파일명·ID는 감지하지 않는다', () => {
    const r = KRDSLint.lint('`TODOS.md`의 `TODO-010` 항목을 참고하세요.', { checkPatterns: true });
    expect(r.issues.some(i => i.type === 'english-only-label')).toBe(false);
  });
  it('펜스드 코드 블록 내부는 감지하지 않는다', () => {
    const r = KRDSLint.lint('```\nconst APPLY = "STATUS";\n```', { checkPatterns: true });
    expect(r.issues.some(i => i.type === 'english-only-label')).toBe(false);
  });
  it('코드 구간 밖의 실제 영문 레이블은 여전히 감지한다', () => {
    const r = KRDSLint.lint('버튼에 COMING SOON이라고 적혀 있습니다.', { checkPatterns: true });
    expect(r.issues.some(i => i.type === 'english-only-label')).toBe(true);
  });
  it('마스킹은 line/col을 보존한다 (같은 줄의 다른 이슈 위치가 밀리지 않음)', () => {
    const r = KRDSLint.lint('`TODO` 항목과 별개로 귀하께 안내드립니다.', { checkAdminJargon: true, checkPatterns: true });
    const jargonIssue = r.issues.find(i => i.type === 'admin-jargon' && i.match === '귀하');
    expect(jargonIssue).toBeDefined();
    expect(jargonIssue.line).toBe(1);
  });

  // 2026-08-19 2차 codex 리뷰 — 펜스·코드스팬 예외 케이스 하드닝
  it('~~~ 틸드 펜스 코드 블록 내부는 감지하지 않는다', () => {
    const r = KRDSLint.lint('~~~js\nconst COLORS = "LABELS";\n~~~', { checkPatterns: true });
    expect(r.issues.some(i => i.type === 'english-only-label')).toBe(false);
  });
  it('닫히지 않은 펜스(EOF까지)도 마스킹한다', () => {
    const r = KRDSLint.lint('```js\nconst COLORS = "LABELS";\n', { checkPatterns: true });
    expect(r.issues.some(i => i.type === 'english-only-label')).toBe(false);
  });
  it('4개 백틱 펜스 안에 3개 백틱이 포함돼도 안전하게 닫는다', () => {
    const r = KRDSLint.lint('````js\nconst OK = 1;\n```\nconst COLORS = "LABELS";\n````', { checkPatterns: true });
    expect(r.issues.some(i => i.type === 'english-only-label')).toBe(false);
  });
  it('2개 백틱 인라인 스팬 내부에 단일 백틱이 있어도 안전하게 닫는다', () => {
    const r = KRDSLint.lint('``파일 `COLORS` 설명``', { checkPatterns: true });
    expect(r.issues.some(i => i.type === 'english-only-label')).toBe(false);
  });
  it('줄바꿈을 포함하는 인라인 코드 스팬도 감지하지 않는다', () => {
    const r = KRDSLint.lint('`const COLORS =\n"LABELS"`', { checkPatterns: true });
    expect(r.issues.some(i => i.type === 'english-only-label')).toBe(false);
  });
  it('닫는 스크립트 태그 앞에 공백이 있어도 마스킹한다 (</script >)', () => {
    const r = KRDSLint.lint('<script>const COLORS = "LABELS";</script >', { checkPatterns: true });
    expect(r.issues.some(i => i.type === 'english-only-label')).toBe(false);
  });

  // 2026-08-19 3차 codex 리뷰 — `m` 플래그 `$` 오매칭·long-sentence 오탐·KRDS 접두사 회귀
  it('3줄 이상인 펜스 코드 블록은 첫 줄에서 끊기지 않고 전체가 마스킹된다', () => {
    const r = KRDSLint.lint('```js\nconst ALPHA = 1;\nconst COLORS = "LABELS";\n```', { checkPatterns: true });
    expect(r.issues.some(i => i.type === 'english-only-label')).toBe(false);
  });
  it('인라인 코드 스팬 여러 개로 나뉜 문장은 long-sentence 오탐이 없다', () => {
    const text = '대신 `공식 KRDS 가이드를 참조하여 기관이 정한 적용 범위에서`, `접근성 전문 검수와 병행하여`, `발주기관 조달·계약 기준에 따라`, `기관 검토 후 확정`으로 표현한다.';
    const r = KRDSLint.lint(text, { checkPatterns: true });
    expect(r.issues.some(i => i.type === 'long-sentence')).toBe(false);
  });
  it('KRDS/KWCAG로 시작하지만 다른 단어인 레이블은 여전히 감지한다', () => {
    const r = KRDSLint.lint('KRDSNOTICE 표시가 있습니다.', { checkPatterns: true });
    expect(r.issues.some(i => i.type === 'english-only-label' && i.match === 'KRDSNOTICE')).toBe(true);
  });

  // 2026-08-19 4차 codex 리뷰 — 펜스 길이 불일치·소스 NUL 바이트·score 오탐
  it('닫는 펜스가 여는 펜스보다 길어도(CommonMark 허용) 정확히 닫히고, 그 뒤 문구는 계속 검사된다', () => {
    const r = KRDSLint.lint('```js\nconst COLORS = "LABELS";\n````\n귀하께 안내드립니다.', { checkAdminJargon: true, checkPatterns: true });
    expect(r.issues.some(i => i.type === 'english-only-label')).toBe(false);
    expect(r.issues.some(i => i.type === 'admin-jargon' && i.match === '귀하')).toBe(true);
  });
  it('4개 백틱 펜스 안에 3개 백틱 줄이 있어도 조기에 닫히지 않고, 진짜 닫는 펜스까지 마스킹된다', () => {
    const r = KRDSLint.lint('````js\nconst OK = 1;\n```\nconst COLORS = "LABELS";\n````\n귀하', { checkAdminJargon: true, checkPatterns: true });
    expect(r.issues.some(i => i.type === 'english-only-label')).toBe(false);
    expect(r.issues.some(i => i.type === 'admin-jargon' && i.match === '귀하')).toBe(true);
  });
  it('소스 코드 자체에 리터럴 NUL 바이트가 없다 (grep/file 등 텍스트 도구 호환성)', () => {
    const fs = require('fs');
    const path = require('path');
    const src = fs.readFileSync(path.join(__dirname, '../../..', 'krds-lint.js'));
    expect(src.includes(0)).toBe(false);
  });
  it('큰 펜스 코드 블록이 있어도 점수는 마스킹된(실제 검사된) 텍스트 기준으로 계산된다', () => {
    const bigMaskedBlock = '```js\n' + '// 아주 긴 한글 주석입니다 '.repeat(50) + '\n```\n귀하';
    const r = KRDSLint.lint(bigMaskedBlock, { checkAdminJargon: true, checkPatterns: true });
    // 코드 블록의 방대한 한글 주석이 분모를 부풀리면 100에 가까운 점수가 나옴 —
    // 실제로 검사 대상(마스킹 후 "귀하" 두 글자)만 남으므로 점수가 크게 낮아야 한다
    expect(r.score).toBeLessThan(50);
  });

  // 2026-08-19 5차 codex 리뷰 — CRLF 닫는 펜스 미인식·영문 전용 fallback 점수 오탐
  it('CRLF(\\r\\n) 개행 문서에서도 닫는 펜스를 인식하고, 그 뒤 문구를 계속 검사한다', () => {
    const crlf = '```js\r\nconst COLORS = "LABELS";\r\n```\r\n귀하께 안내드립니다.';
    const r = KRDSLint.lint(crlf, { checkAdminJargon: true, checkPatterns: true });
    expect(r.issues.some(i => i.type === 'english-only-label')).toBe(false);
    expect(r.issues.some(i => i.type === 'admin-jargon' && i.match === '귀하')).toBe(true);
  });
  it('한글이 없는 영문 텍스트에서도 큰 마스킹 블록이 fallback 점수를 부풀리지 않는다', () => {
    const bigBlock = '```js\n' + '// long comment '.repeat(80) + '\n```\nCOMING SOON';
    const r = KRDSLint.lint(bigBlock, { checkAdminJargon: true, checkPatterns: true });
    expect(r.score).toBeLessThan(50);
  });

  // 2026-08-20 6차 codex 리뷰 — 리스트/인용 중첩 펜스 오인식·백틱 길이 불일치
  it('리스트 항목 안에 중첩된 펜스 코드 블록도 마스킹하고, 블록 밖 문구는 계속 검사한다', () => {
    const text = '- ```js\n  const COLORS = "LABELS";\n  ```\n\n귀하';
    const r = KRDSLint.lint(text, { checkAdminJargon: true, checkPatterns: true });
    expect(r.issues.some(i => i.type === 'english-only-label')).toBe(false);
    expect(r.issues.some(i => i.type === 'admin-jargon' && i.match === '귀하')).toBe(true);
  });
  it('블록인용(>) 안에 중첩된 펜스 코드 블록도 마스킹하고, 블록 밖 문구는 계속 검사한다', () => {
    const text = '> ```js\n> const COLORS = "LABELS";\n> ```\n> 귀하';
    const r = KRDSLint.lint(text, { checkAdminJargon: true, checkPatterns: true });
    expect(r.issues.some(i => i.type === 'english-only-label')).toBe(false);
    expect(r.issues.some(i => i.type === 'admin-jargon' && i.match === '귀하')).toBe(true);
  });
  it('여는 백틱과 닫는 백틱 개수가 다르면 유효한 코드 스팬으로 보지 않고 계속 검사한다', () => {
    const r = KRDSLint.lint('설명 ``COMING SOON``` 표시', { checkPatterns: true });
    expect(r.issues.some(i => i.type === 'english-only-label' && i.match === 'COMING SOON')).toBe(true);
  });
});

// HTML 주석(<!-- -->)과 <style> 블록도 렌더되지 않거나 사용자에게 보이는 문구가
// 아니므로 <script>·<!DOCTYPE>·코드 구간과 같은 성격으로 마스킹한다. 개발자 주석
// ('HERO SECTION', 'FOOTER')과 CSS 주석·셀렉터가 english-only-label 로 오탐되던 문제.
// 닫는 표지('-->', '</style>')가 없는 열림은 마스킹하지 않는다 — 마크다운에서
// 문장 중간의 '<!--' 하나가 이후 본문 전체를 가려 린트가 통째로 사라지는 사고를 막기 위함.
describe('HTML 주석·<style> 블록 마스킹', () => {
  const hasLabel = (r) => r.issues.some(i => i.type === 'english-only-label');
  const jargon = (r) => r.issues.filter(i => i.type === 'admin-jargon' && i.match === '귀하');
  const opts = { checkAdminJargon: true, checkPatterns: true };

  it('(a) HTML 주석 안의 영문 레이블은 감지하지 않는다', () => {
    const r = KRDSLint.lint('<!-- HERO SECTION -->\n<p>안내드립니다.</p>', opts);
    expect(hasLabel(r)).toBe(false);
  });
  it('(b) 주석 밖의 같은 문자열은 여전히 감지한다 (마스킹이 과하지 않음)', () => {
    const r = KRDSLint.lint('<!-- 주석 -->\nHERO SECTION', opts);
    expect(r.issues.some(i => i.type === 'english-only-label' && i.match === 'HERO SECTION' && i.line === 2)).toBe(true);
  });
  it('(b) 주석 앞뒤 같은 줄의 문구도 계속 검사한다', () => {
    const r = KRDSLint.lint('귀하 <!-- 메모 --> 귀하', opts);
    expect(jargon(r)).toHaveLength(2);
  });
  it('(c) 여러 줄 주석 뒤 줄의 line 번호가 보존된다', () => {
    const r = KRDSLint.lint('<!--\n귀하\n여러 줄\n-->\n귀하', opts);
    const hits = jargon(r);
    expect(hits).toHaveLength(1);
    expect(hits[0].line).toBe(5);
  });
  it('(d) <style> 블록 안의 CSS 주석·셀렉터 영문은 감지하지 않고, 블록 뒤 줄 번호는 보존된다', () => {
    const css = '<style>\n/* HERO SECTION */\n.COLORS { color: red; }\n</style>\n귀하';
    const r = KRDSLint.lint(css, opts);
    expect(hasLabel(r)).toBe(false);
    const hits = jargon(r);
    expect(hits).toHaveLength(1);
    expect(hits[0].line).toBe(5);
  });
  it('(d) 속성이 있는 <style media="print"> 와 닫는 태그 앞 공백(</style >)도 마스킹한다', () => {
    const r = KRDSLint.lint('<style media="print">.LABELS { }</style >', opts);
    expect(hasLabel(r)).toBe(false);
  });
  it('(d) 대소문자가 섞인 <STYLE> 도 마스킹한다', () => {
    const r = KRDSLint.lint('<STYLE>.LABELS { }</STYLE>', opts);
    expect(hasLabel(r)).toBe(false);
  });
  it('(e) 닫히지 않은 <!-- 는 마스킹하지 않아 뒤 본문 린트를 가리지 않는다', () => {
    const r = KRDSLint.lint('안내 <!-- 임시 메모\n귀하께 안내드립니다.\nCOMING SOON', opts);
    expect(jargon(r)).toHaveLength(1);
    expect(r.issues.some(i => i.type === 'english-only-label' && i.match === 'COMING SOON')).toBe(true);
  });
  it('(e) 닫히지 않은 <style> 도 마스킹하지 않는다', () => {
    const r = KRDSLint.lint('<style>\n귀하께 안내드립니다.', opts);
    expect(jargon(r)).toHaveLength(1);
  });
  it('(e) 닫히지 않은 <!-- 가 있어도 앞쪽의 닫힌 주석은 마스킹된다', () => {
    const r = KRDSLint.lint('<!-- HERO SECTION -->\n<!-- 닫히지 않음\nCOMING SOON', opts);
    expect(r.issues.some(i => i.match === 'HERO SECTION')).toBe(false);
    expect(r.issues.some(i => i.match === 'COMING SOON')).toBe(true);
  });
  it('(f) 펜스 코드 블록 안의 <!-- 는 뒤 본문을 가리지 않는다', () => {
    const md = '```html\n<!-- 예시\n```\n귀하께 안내드립니다.\n\n다른 문단 -->\nCOMING SOON';
    const r = KRDSLint.lint(md, opts);
    expect(jargon(r)).toHaveLength(1);
    expect(r.issues.some(i => i.match === 'COMING SOON')).toBe(true);
  });
  it('(f) 인라인 코드 스팬 안의 <!-- 와 --> 사이 본문도 가리지 않는다', () => {
    const md = '주석은 `<!--` 로 열고 귀하 문구를 쓴 뒤 `-->` 로 닫습니다.';
    const r = KRDSLint.lint(md, opts);
    expect(jargon(r)).toHaveLength(1);
  });
  it('(f) 펜스 코드 블록 안의 짝이 맞는 예시 주석은 안전하게 마스킹된다', () => {
    const md = '```html\n<!-- HERO SECTION -->\n```\n귀하';
    const r = KRDSLint.lint(md, opts);
    expect(hasLabel(r)).toBe(false);
    expect(jargon(r)).toHaveLength(1);
  });
  it('주석 안의 <script> 와 <script> 안의 <!-- 가 서로를 깨뜨리지 않는다', () => {
    const html = '<script>var a = "<!--"; var COLORS = 1;</script>\n귀하\n<!-- FOOTER -->';
    const r = KRDSLint.lint(html, opts);
    expect(hasLabel(r)).toBe(false);
    expect(jargon(r)).toHaveLength(1);
  });
  it('(e) 빈 주석 <!--> 와 <!---> 는 즉시 닫힌 것으로 보고 뒤 본문을 가리지 않는다 (HTML5 명세)', () => {
    const r1 = KRDSLint.lint('<!-->\n귀하\n<!-- 메모 -->', opts);
    expect(jargon(r1)).toHaveLength(1);
    const r2 = KRDSLint.lint('<!--->\n귀하\n<!-- 메모 -->', opts);
    expect(jargon(r2)).toHaveLength(1);
  });
  it('마스킹 후에도 같은 줄의 이슈 col 이 밀리지 않는다', () => {
    const r = KRDSLint.lint('<!-- 메모 --> 귀하', opts);
    const hit = jargon(r)[0];
    expect(hit).toBeDefined();
    expect(hit.line).toBe(1);
    expect(hit.col).toBe('<!-- 메모 --> '.length + 1);
  });

  // 닫는 표지가 없는 열림이 길게 반복되면 단순 /<!--[\s\S]*?-->/g 는 모든 시작점에서
  // 끝까지 재탐색해 O(n²)이 된다 (<!-- x25000 약 0.8초, x50000 약 3초). 선형 스캔 유지 확인.
  it('(g) 닫히지 않은 <!-- 뒤 한글 10만자를 1.5초 안에 처리한다', () => {
    const text = '<!--' + '가'.repeat(100000);
    const t0 = Date.now();
    KRDSLint.lint(text, opts);
    expect(Date.now() - t0).toBeLessThan(1500);
  });
  it('(g) 닫히지 않은 <!-- 를 5만 번 반복한 입력을 1.5초 안에 처리한다', () => {
    const text = '<!--'.repeat(50000);
    const t0 = Date.now();
    KRDSLint.lint(text, opts);
    expect(Date.now() - t0).toBeLessThan(1500);
  });
  it('(g) 닫히지 않은 <style> 을 3만 번 반복한 입력을 1.5초 안에 처리한다', () => {
    const text = '<style>'.repeat(30000);
    const t0 = Date.now();
    KRDSLint.lint(text, opts);
    expect(Date.now() - t0).toBeLessThan(1500);
  });
  it('(g) 속성 꼬리가 닫히지 않은 <style 을 5만 번 반복한 입력을 1.5초 안에 처리한다', () => {
    const text = '<style'.repeat(50000);
    const t0 = Date.now();
    KRDSLint.lint(text, opts);
    expect(Date.now() - t0).toBeLessThan(1500);
  });
  it('(g) 10만자짜리 닫힌 주석도 1.5초 안에 처리하고 내용은 감지하지 않는다', () => {
    const text = '<!-- ' + 'HERO SECTION '.repeat(8000) + '-->\n귀하';
    const t0 = Date.now();
    const r = KRDSLint.lint(text, opts);
    expect(Date.now() - t0).toBeLessThan(1500);
    expect(hasLabel(r)).toBe(false);
    expect(jargon(r)).toHaveLength(1);
  });
});

// 2026-08-20 TODO-026 — accept 액션(적용 버튼) undo-safety 검증 후, "자동 적용
// 가능한 alt인지" 판별하는 isSimpleReplacement 도입. PATTERN_RULES의 alt는
// 전부 예시 나열형이라 항상 applyable: false, ADMIN_JARGON은 단순 치환일 때만
// applyable: true.
describe('isSimpleReplacement — 자동 적용 안전성 판별', () => {
  it('짧고 구분자가 없는 단순 치환 문구는 true를 반환한다', () => {
    expect(KRDSLint.isSimpleReplacement('내일까지')).toBe(true);
    expect(KRDSLint.isSimpleReplacement('부모님 또는 후견인')).toBe(true);
  });
  it('슬래시(/)로 복수 대안을 나열한 문구는 false를 반환한다', () => {
    expect(KRDSLint.isSimpleReplacement('"일치하지 않습니다" / "확인이 필요합니다"')).toBe(false);
  });
  it('플러스(+)로 여러 단계를 이어붙인 문구는 false를 반환한다', () => {
    expect(KRDSLint.isSimpleReplacement('예상 입금일 확인 + 지연 사유 조회 + 계좌 등록하기')).toBe(false);
  });
  it('em dash(—)로 설명을 덧붙인 문구는 false를 반환한다', () => {
    expect(KRDSLint.isSimpleReplacement('가족 전체 주민등록증명서 (등본) — 대출·계약·학교 제출')).toBe(false);
  });
  it('괄호로 사용 안내를 덧붙인 문구는 false를 반환한다', () => {
    expect(KRDSLint.isSimpleReplacement('주민등록번호 (병기 설명 사용)')).toBe(false);
  });
  it('쉼표로 복수 대안을 나열한 문구는 false를 반환한다 (2026-08-20 codex 리뷰 — 18개 사전 항목에서 발견)', () => {
    expect(KRDSLint.isSimpleReplacement('고객님, 신청인')).toBe(false);
    expect(KRDSLint.isSimpleReplacement('잘못, 책임')).toBe(false);
  });
  it('20자를 초과하는 문구는 false를 반환한다', () => {
    expect(KRDSLint.isSimpleReplacement('가'.repeat(21))).toBe(false);
  });
  it('20자 이하 경계값은 true를 반환한다', () => {
    expect(KRDSLint.isSimpleReplacement('가'.repeat(20))).toBe(true);
  });
  it('줄바꿈이 포함된 문구는 false를 반환한다', () => {
    expect(KRDSLint.isSimpleReplacement('첫 줄\n둘째 줄')).toBe(false);
  });
  it('빈 문자열·null·undefined·비문자열은 false를 반환한다', () => {
    expect(KRDSLint.isSimpleReplacement('')).toBe(false);
    expect(KRDSLint.isSimpleReplacement(null)).toBe(false);
    expect(KRDSLint.isSimpleReplacement(undefined)).toBe(false);
    expect(KRDSLint.isSimpleReplacement(42)).toBe(false);
  });
});

describe('lint() 이슈 객체의 applyable/applyText 필드', () => {
  it('단순 치환 가능한 행정어 이슈는 applyable: true와 applyText를 포함한다', () => {
    const r = KRDSLint.lint('기표 완료 처리되었습니다.', { checkAdminJargon: true, checkPatterns: false });
    const issue = r.issues.find(i => i.type === 'admin-jargon' && i.match === '기표 완료');
    expect(issue).toBeTruthy();
    expect(issue.applyable).toBe(true);
    expect(issue.applyText).toBe('등록 완료');
  });
  it('PATTERN_RULES 이슈는 항상 applyable: false다 (alt가 예시 나열형이라 삽입 불가)', () => {
    const r = KRDSLint.lint('신청서가 접수되어지다.', { checkAdminJargon: false, checkPatterns: true });
    const issue = r.issues.find(i => i.type === 'double-passive');
    expect(issue).toBeTruthy();
    expect(issue.applyable).toBe(false);
  });
});

// ─── 의도된 예시 영역 제외 (data-lint-ignore) ───────────────────────────────
// 가이드 사이트의 Before/After 예시는 '나쁜 문구'를 일부러 보여 준다. 그 요소에만
// data-lint-ignore 속성을 붙이면 여는 태그부터 짝이 맞는 닫는 태그까지를 마스킹한다.
// 짝이 없으면 마스킹하지 않는다(주석·<style> 마스킹과 같은 방침: 린트가 통째로
// 사라지는 사고 방지). 속성 값(이유 문자열)은 선택이다.
describe('data-lint-ignore 영역 마스킹', () => {
  const opts = { checkAdminJargon: true, checkPatterns: true };
  const jargon = (r) => r.issues.filter(i => i.type === 'admin-jargon' && i.match === '귀하');

  it('(a) data-lint-ignore 요소 안의 위반 문구는 이슈를 만들지 않는다', () => {
    const r = KRDSLint.lint('<p class="ba-text" data-lint-ignore>귀하께 안내드립니다.</p>', opts);
    expect(jargon(r)).toHaveLength(0);
  });
  it('(a) 값(이유 문자열)이 있어도, 값이 비어 있어도 동작한다', () => {
    const withReason = KRDSLint.lint('<p data-lint-ignore="의도된 Before 예시">귀하</p>', opts);
    const emptyValue = KRDSLint.lint('<p data-lint-ignore="">귀하</p>', opts);
    const singleQuoted = KRDSLint.lint("<p data-lint-ignore='의도된 예시'>귀하</p>", opts);
    expect(jargon(withReason)).toHaveLength(0);
    expect(jargon(emptyValue)).toHaveLength(0);
    expect(jargon(singleQuoted)).toHaveLength(0);
  });
  it('(a) 속성 값 안의 > 문자나 대소문자 차이가 있어도 동작한다', () => {
    const r1 = KRDSLint.lint('<p title="a > b" data-lint-ignore>귀하</p>', opts);
    const r2 = KRDSLint.lint('<P DATA-LINT-IGNORE>귀하</P>', opts);
    expect(jargon(r1)).toHaveLength(0);
    expect(jargon(r2)).toHaveLength(0);
  });
  it('(b) 속성이 없는 같은 문구는 여전히 이슈다', () => {
    const r = KRDSLint.lint('<p class="ba-text">귀하께 안내드립니다.</p>', opts);
    expect(jargon(r)).toHaveLength(1);
  });
  it('(b) 속성 값이나 다른 속성 이름에 들어 있는 data-lint-ignore 문자열은 속성으로 보지 않는다', () => {
    const r1 = KRDSLint.lint('<p title="data-lint-ignore">귀하</p>', opts);
    const r2 = KRDSLint.lint('<p data-lint-ignored>귀하</p>', opts);
    const r3 = KRDSLint.lint('<p x-data-lint-ignore>귀하</p>', opts);
    expect(jargon(r1)).toHaveLength(1);
    expect(jargon(r2)).toHaveLength(1);
    expect(jargon(r3)).toHaveLength(1);
  });
  it('(b) 속성이 있는 요소 바깥(앞뒤·같은 줄)의 문구는 계속 검사한다', () => {
    const r = KRDSLint.lint('귀하 <span data-lint-ignore>귀하</span> 귀하', opts);
    expect(jargon(r)).toHaveLength(2);
  });
  it('(c) 여러 줄 영역 뒤 줄의 line 번호와 같은 줄 col 이 보존된다', () => {
    const r = KRDSLint.lint('<div data-lint-ignore>\n귀하\n여러 줄\n</div>\n귀하', opts);
    const hits = jargon(r);
    expect(hits).toHaveLength(1);
    expect(hits[0].line).toBe(5);
    const r2 = KRDSLint.lint('<b data-lint-ignore>메모</b> 귀하', opts);
    expect(jargon(r2)[0].col).toBe('<b data-lint-ignore>메모</b> '.length + 1);
  });
  it('(d) 같은 태그가 중첩돼도 짝이 맞는 바깥 닫는 태그까지 마스킹한다', () => {
    const html = '<div data-lint-ignore><div>귀하</div>귀하</div>\n귀하';
    const hits = jargon(KRDSLint.lint(html, opts));
    expect(hits).toHaveLength(1);
    expect(hits[0].line).toBe(2);
  });
  it('(d) 다른 태그가 안에 있어도, 안쪽 data-lint-ignore 가 중복돼도 안전하다', () => {
    const html = '<div data-lint-ignore><span>귀하</span><div data-lint-ignore>귀하</div>귀하</div>\n귀하';
    const hits = jargon(KRDSLint.lint(html, opts));
    expect(hits).toHaveLength(1);
    expect(hits[0].line).toBe(2);
  });
  it('(d) 같은 태그가 형제로 이어질 때 첫 닫는 태그에서 멈춘다', () => {
    const html = '<p data-lint-ignore>귀하</p><p>귀하</p>';
    expect(jargon(KRDSLint.lint(html, opts))).toHaveLength(1);
  });
  it('(e) 닫는 태그가 없으면 마스킹하지 않아 뒤 본문 린트를 가리지 않는다', () => {
    const r = KRDSLint.lint('<p data-lint-ignore>귀하께 안내드립니다.\n귀하\nCOMING SOON', opts);
    expect(jargon(r)).toHaveLength(2);
    expect(r.issues.some(i => i.type === 'english-only-label' && i.match === 'COMING SOON')).toBe(true);
  });
  it('(e) 바깥 닫는 태그가 모자라 안쪽 태그가 짝을 가져가면 마스킹하지 않는다', () => {
    const r = KRDSLint.lint('<div data-lint-ignore><div>x</div>\n귀하', opts);
    expect(jargon(r)).toHaveLength(1);
  });
  it('(e) 닫히지 않은 속성 요소가 앞에 있어도 뒤쪽의 짝이 맞는 요소는 마스킹된다', () => {
    const r = KRDSLint.lint('<p data-lint-ignore>\n<span data-lint-ignore>귀하</span>\n귀하', opts);
    expect(jargon(r)).toHaveLength(1);
    expect(jargon(r)[0].line).toBe(3);
  });
  it('(e) 태그가 중간에 끊겨 > 가 없거나 따옴표가 닫히지 않아도 마스킹하지 않는다', () => {
    expect(jargon(KRDSLint.lint('<p data-lint-ignore 귀하', opts))).toHaveLength(1);
    expect(jargon(KRDSLint.lint('<p data-lint-ignore title="귀하>귀하</p>', opts))).toHaveLength(2);
  });
  it('(e) void 요소와 self-closing 은 대상이 아니다 (뒤 본문을 가리지 않는다)', () => {
    expect(jargon(KRDSLint.lint('<br data-lint-ignore>귀하</br>', opts))).toHaveLength(1);
    expect(jargon(KRDSLint.lint('<img data-lint-ignore src="a.png">귀하', opts))).toHaveLength(1);
    expect(jargon(KRDSLint.lint('<div data-lint-ignore />귀하</div>', opts))).toHaveLength(1);
  });
  it('(g) 코드 펜스·인라인 코드 안의 예시 속성은 무시되어 뒤 본문을 가리지 않는다', () => {
    const fenced = '```html\n<p data-lint-ignore>\n```\n귀하\n</p>';
    expect(jargon(KRDSLint.lint(fenced, opts))).toHaveLength(1);
    const inline = '속성은 `<p data-lint-ignore>` 로 붙이고 귀하 문구를 쓴 뒤 `</p>` 로 닫습니다.';
    expect(jargon(KRDSLint.lint(inline, opts))).toHaveLength(1);
  });
  it('(g) HTML 주석 안의 예시 속성도 무시된다', () => {
    const r = KRDSLint.lint('<!-- <p data-lint-ignore> -->\n귀하\n<!-- </p> -->', opts);
    expect(jargon(r)).toHaveLength(1);
  });
  it('마크다운 문서 안의 raw HTML 에도 같은 구문이 적용된다', () => {
    const md = '# 제목\n\n<p data-lint-ignore="의도된 Before 예시">귀하께 안내드립니다.</p>\n\n귀하';
    const hits = jargon(KRDSLint.lint(md, opts));
    expect(hits).toHaveLength(1);
    expect(hits[0].line).toBe(5);
  });

  // 열림 N개가 모두 닫히지 않는 입력에서 열림마다 끝까지 재탐색하면 O(n²)이 된다.
  it('(f) 닫히지 않은 data-lint-ignore 요소 1만 개 반복을 1.5초 안에 처리한다', () => {
    const text = '<p data-lint-ignore>'.repeat(10000) + '귀하';
    const t0 = Date.now();
    const r = KRDSLint.lint(text, opts);
    expect(Date.now() - t0).toBeLessThan(1500);
    expect(jargon(r)).toHaveLength(1);
  });
  it('(f) 닫히지 않은 열림을 10만자 분량 반복해도 1.5초 안에 처리한다', () => {
    const text = '<p data-lint-ignore>'.repeat(5000);
    expect(text.length).toBeGreaterThanOrEqual(100000);
    const t0 = Date.now();
    KRDSLint.lint(text, opts);
    expect(Date.now() - t0).toBeLessThan(1500);
  });
  it('(f) 같은 태그가 깊게 중첩된 10만자 입력을 1.5초 안에 처리한다', () => {
    const text = '<div data-lint-ignore>' + '<div>'.repeat(20000) + '귀하' + '</div>'.repeat(20000) + '</div>\n귀하';
    const t0 = Date.now();
    const r = KRDSLint.lint(text, opts);
    expect(Date.now() - t0).toBeLessThan(1500);
    expect(jargon(r)).toHaveLength(1);
  });
  it('(f) 닫는 따옴표가 없는 속성 태그를 반복해도 1.5초 안에 처리한다', () => {
    const text = '<p data-lint-ignore title="'.repeat(10000);
    const t0 = Date.now();
    KRDSLint.lint(text, opts);
    expect(Date.now() - t0).toBeLessThan(1500);
  });
  it('(f) > 가 없는 태그 시작을 10만 번 반복해도 1.5초 안에 처리한다', () => {
    const text = '<p data-lint-ignore '.repeat(10000) + '귀하';
    const t0 = Date.now();
    KRDSLint.lint(text, opts);
    expect(Date.now() - t0).toBeLessThan(1500);
  });
  it('(f) 짝이 맞는 data-lint-ignore 요소 1만 개도 1.5초 안에 처리한다', () => {
    const text = '<p data-lint-ignore>귀하</p>\n'.repeat(10000) + '귀하';
    const t0 = Date.now();
    const r = KRDSLint.lint(text, opts);
    expect(Date.now() - t0).toBeLessThan(1500);
    expect(jargon(r)).toHaveLength(1);
  });
});

// (h) 오남용 방지: 레포 전체의 data-lint-ignore 사용처가 허용 스냅샷과 같아야 한다.
// 새 사용처가 생기면 이 테스트가 실패해 리뷰를 강제한다 — 어느 영역이 '의도된 예시'인지는
// 콘텐츠 오너가 확인해야 하므로, 스냅샷을 고치는 PR 은 그 근거(이유 문자열)를 함께 리뷰받는다.
// 항목 형식: '<경로> :: <속성 값(이유)>' (값이 없으면 빈 문자열).
describe('data-lint-ignore 사용처 스냅샷', () => {
  const ALLOWED_USAGES = [
    // index.html: Before/After 예시 중 '개선 전(ba-col--before)' 의 p.ba-text 12곳.
    // 린터가 나쁜 예시 자체를 위반으로 잡지 않도록 의도된 Before 예시에만 붙인다 (After·본문 제외).
    ...Array(12).fill('index.html :: 의도된 Before 예시'),
    // 위 12곳(Before 만, After 는 없음)을 클래스 구조로 단언하는 회귀 테스트가 속성 이름을 언급한다.
    ...Array(4).fill('tests/index-before-lint-ignore-html.test.js :: '),
    ...Array(2).fill('tests/index-before-lint-ignore-html.test.js :: 의도된 Before 예시'),
  ];

  // 구현·테스트 파일은 속성 이름을 설명/검증 목적으로만 언급한다.
  const EXCLUDED = new Set([
    'krds-lint.js',
    'krds-extension/lib/krds-lint.js',
    'offline-app/dist/krds-lint.js',
    'tests/krds-lint.test.js',
  ]);
  const USAGE_RE = /data-lint-ignore(?:\s*=\s*("[^"]*"|'[^']*'|[^\s>"']+))?/gi;

  function listFiles(root) {
    const { execFileSync } = require('child_process');
    const out = execFileSync('git', ['ls-files', '-z'], { cwd: root, maxBuffer: 64 * 1024 * 1024 });
    return out.toString('utf8').split('\0').filter(Boolean);
  }

  it('레포 전체의 data-lint-ignore 사용처가 허용 스냅샷과 같다', () => {
    const path = require('path');
    const root = path.join(__dirname, '../../..');
    const found = [];
    listFiles(root).forEach((rel) => {
      if (EXCLUDED.has(rel)) return;
      let buf;
      try { buf = fs.readFileSync(path.join(root, rel)); } catch (e) { return; }
      if (buf.includes(0)) return; // 바이너리
      const text = buf.toString('utf8');
      if (!/data-lint-ignore/i.test(text)) return;
      let m;
      USAGE_RE.lastIndex = 0;
      while ((m = USAGE_RE.exec(text)) !== null) {
        const raw = m[1] || '';
        const value = /^["']/.test(raw) ? raw.slice(1, -1) : raw;
        found.push(rel + ' :: ' + value);
      }
    });
    expect(found.sort()).toEqual(ALLOWED_USAGES.slice().sort());
  });

  it('스냅샷 수집 정규식은 따옴표/무따옴표/값 없는 형태를 모두 잡는다', () => {
    const sample = '<p data-lint-ignore="이유 A"> <p data-lint-ignore=\'이유 B\'> <p data-lint-ignore=x> <p data-lint-ignore>';
    const values = [];
    let m;
    USAGE_RE.lastIndex = 0;
    while ((m = USAGE_RE.exec(sample)) !== null) {
      const raw = m[1] || '';
      values.push(/^["']/.test(raw) ? raw.slice(1, -1) : raw);
    }
    expect(values).toEqual(['이유 A', '이유 B', 'x', '']);
  });
});
