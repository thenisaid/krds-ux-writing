import sys, re
target = "principles.md"
content = open(target).read()
errors = 0
lines = content.splitlines()
for i in range(len(lines) - 1):
    if lines[i].strip() == "---" and lines[i+1].strip() == "---":
        print(f"❌ [이중구분선] {i+1}번째 줄"); errors += 1
headers = {}
for i, line in enumerate(lines):
    m = re.match(r'^(#{1,4})\s+(.+)', line)
    if m:
        key = (m.group(1), m.group(2).strip())
        if key in headers:
            print(f"❌ [중복헤더] '{m.group(2).strip()}' — {headers[key]+1}줄 + {i+1}줄"); errors += 1
        else: headers[key] = i
in_table = False; header_cols = 0
for i, line in enumerate(lines):
    s = line.strip()
    if s.startswith("|") and s.endswith("|"):
        parts = s.split("|"); cols = len(parts) - 2
        if not in_table: in_table = True; header_cols = cols
        elif all(c.strip().replace("-","").replace(":","") == "" for c in parts[1:-1]): pass
        elif cols != header_cols:
            print(f"❌ [테이블불일치] {i+1}줄: 헤더({header_cols}열) vs 데이터({cols}열)"); errors += 1
    else: in_table = False; header_cols = 0
if errors == 0: print(f"✅ principles.md OK"); sys.exit(0)
else: print(f"❌ {errors}개 오류"); sys.exit(1)
