
if [ "$GITHUB_EVENT_NAME" = "pull_request" ]; then
  # PR 이벤트: base..head 사이 변경된 파일만 검사
  git diff --name-only origin/$GITHUB_BASE_REF...HEAD \
    | grep -E '\.(md|txt|html)$' \
    | grep -v 'node_modules' \
    > "$LINT_FILE_LIST" || true
else
  # workflow_dispatch: 수동 지정 또는 전체 검사
  if [ -n "$TARGET_FILE" ]; then
    echo "$TARGET_FILE" > "$LINT_FILE_LIST"
  else
    find . -name '*.md' -o -name '*.txt' -o -name '*.html' \
      | grep -v 'node_modules' | grep -v '\.git' \
      > "$LINT_FILE_LIST"
  fi
fi

# 린트 제외: 기술 용어·표·코드 위주의 설계 문서라 UX 문구 린터 대상이 아님.
# 와일드카드·디렉터리 제외 없이 명시적 파일 경로(전체 일치)만 거른다.
# PR 경로·workflow_dispatch(전체/target_file) 경로 모두 여기서 걸러진다.
sed 's#^\./##' "$LINT_FILE_LIST" \
  | grep -vxF -e 'TRD.md' -e 'DESIGN.md' -e 'design-guide.md' \
  > "$LINT_FILE_FILTERED" || true
mv "$LINT_FILE_FILTERED" "$LINT_FILE_LIST"

echo "변경된 검사 대상 파일:"
cat "$LINT_FILE_LIST" || echo "(없음)"
FILE_COUNT=$(wc -l < "$LINT_FILE_LIST" | tr -d ' ')
echo "file_count=$FILE_COUNT" >> $GITHUB_OUTPUT
