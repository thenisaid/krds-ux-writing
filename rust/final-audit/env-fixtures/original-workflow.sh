
{
  echo "## KRDS UX 라이팅 린팅 결과"
  echo ""
  echo "| 항목 | 결과 |"
  echo "|------|------|"
  echo "| 판정 모드 | ${LINT_MODE:-(미실행)} |"
  echo "| 검사 파일 수 | $OUT_changed_files_file_count개 |"
  echo "| 신규 오류 (게이트 기준) | $OUT_lint_new_errors건 |"
  echo "| 기존 오류 (참고) | $OUT_lint_existing_errors건 |"
  echo "| 경고 | $OUT_lint_total_warnings건 |"
  echo "| 비교 불가(FAIL) 파일 | $OUT_lint_fail_count개 |"
  echo ""
  if [ -n "$LINT_REPORT" ]; then
    echo "$LINT_REPORT"
    echo ""
  fi
  echo "📖 [KRDS UX 라이팅 린터](https://thenisaid.github.io/krds-ux-writing/lint.html)"
} >> $GITHUB_STEP_SUMMARY
