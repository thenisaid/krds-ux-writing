//! CSV collection, keyword review and approved dictionary updates.
use crate::{ScriptState, get, js_text, js_trim, trim_units, truthy};
use base64::Engine;
use domain_core::port::values::{JsonNode, string_units, value_string};
use serde_json::{Value, json};
use std::collections::HashSet;

pub const DATASET_PAGE: &str = "https://www.data.go.kr/data/15130006/fileData.do";
const DOWNLOAD_URL: &str = "https://www.data.go.kr/cmm/cmm/fileDownload.do?atchFileId=FILE_000000003033340&fileDetailSn=1&insertDataPrcus=N";
const CSV: &str = "research/raw/mcst-easy-terms.csv";
const DICTIONARY: &str = "jargon-dictionary.json";
const CANDIDATES: &str = "research/mcst-terms-candidates.json";
const REVIEW: &str = "research/mcst-terms-review.md";
const KEYWORDS: &[&str] = &[
    "정부24",
    "홈택스",
    "국세청",
    "위택스",
    "복지로",
    "고용24",
    "국민건강보험",
    "국민연금",
    "법원",
    "국민신문고",
    "전자가족관계등록시스템",
    "건강보험",
    "고용보험",
    "지방세",
    "세무서",
    "주민센터",
    "등기소",
    "세금",
    "소득세",
    "부가세",
    "부가가치세",
    "원천징수",
    "연말정산",
    "종합소득세",
    "양도소득세",
    "증여세",
    "상속세",
    "가산세",
    "체납",
    "환급",
    "납부",
    "분납",
    "과세",
    "면세",
    "세율",
    "경정청구",
    "중간예납",
    "복지",
    "급여",
    "수당",
    "지원금",
    "바우처",
    "보조금",
    "기초생활",
    "중위소득",
    "장애",
    "노인",
    "아동",
    "육아",
    "출산",
    "보험료",
    "실업급여",
    "재취업",
    "연금",
    "요양",
    "소송",
    "판결",
    "등기",
    "후견",
    "이혼",
    "상속",
    "국적",
    "개명",
    "친권",
    "집행",
    "증명서",
    "가족관계",
    "신청",
    "신고",
    "접수",
    "발급",
    "민원",
    "자격",
    "등록",
    "인증서",
    "전자문서",
    "개인정보",
    "주민등록",
    "병역",
    "여권",
    "비자",
    "사업자등록",
    "대출",
    "계좌",
];

pub fn parse_line(input: &Value) -> Result<Value, String> {
    if input.is_null() || domain_core::js::is_undefined(input) {
        return Err("TypeError: Cannot read properties of null (reading 'length')".into());
    }
    let units = if domain_core::js::string_units(input).is_some() {
        string_units(input)?
    } else if let Some(items) = input.as_array() {
        items
            .iter()
            .flat_map(|v| string_units(v).unwrap_or_default())
            .collect()
    } else {
        Vec::new()
    };
    let mut cells = Vec::new();
    let mut current = Vec::new();
    let mut quoted = false;
    let mut i = 0;
    while i < units.len() {
        let c = units[i];
        if quoted {
            if c == 34 {
                if units.get(i + 1) == Some(&34) {
                    current.push(34);
                    i += 1;
                } else {
                    quoted = false;
                }
            } else {
                current.push(c);
            }
        } else if c == 34 {
            quoted = true;
        } else if c == 44 {
            cells.push(value_string(&current));
            current.clear();
        } else {
            current.push(c);
        }
        i += 1;
    }
    cells.push(value_string(&current));
    Ok(Value::Array(cells))
}
pub fn parse_csv(input: &Value) -> Result<Value, String> {
    let text = domain_core::js::string_units(input)
        .ok_or_else(|| "TypeError: text.split is not a function".to_owned())?;
    let lines = text
        .split(|u| *u == 10)
        .map(|line| line.strip_suffix(&[13]).unwrap_or(line))
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>();
    let mut rows = Vec::new();
    let mut header = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let cells = parse_line(&value_string(line))?;
        let cells = cells.as_array().cloned().unwrap_or_default();
        if i == 0 {
            header = cells;
            continue;
        }
        let mut fields: Vec<(Vec<u16>, JsonNode)> = Vec::new();
        for (index, name) in header.iter().enumerate() {
            let name = string_units(name)?;
            let name = trim_units(&name).to_vec();
            if name == "__proto__".encode_utf16().collect::<Vec<_>>() {
                continue;
            }
            let value = cells.get(index).cloned().unwrap_or_else(|| json!(""));
            let value = string_units(&value)?;
            let value = JsonNode::String(trim_units(&value).to_vec());
            if let Some((_, old)) = fields.iter_mut().find(|(old, _)| old == &name) {
                *old = value;
            } else {
                fields.push((name, value));
            }
        }
        rows.push(JsonNode::Object(fields).into_value()?);
    }
    Ok(Value::Array(rows))
}
fn read_json(state: &ScriptState, name: &str) -> Result<Value, String> {
    let text = state.read_text(name)?;
    crate::json::parse(&json!(text))
        .map_err(|error| format!("SyntaxError: {}", String::from_utf16_lossy(&error)))
}
fn existing(state: &ScriptState) -> Result<HashSet<String>, String> {
    let data = read_json(state, DICTIONARY)?;
    let entries = get(&data, "entries");
    let entries = entries
        .as_array()
        .ok_or_else(|| "TypeError: data.entries is not iterable".to_owned())?;
    Ok(entries
        .iter()
        .filter_map(|entry| {
            let term = get(entry, "banned");
            truthy(&term).then(|| js_trim(&js_text(&term)))
        })
        .collect())
}
fn commas(number: usize) -> String {
    let text = number.to_string();
    text.chars()
        .enumerate()
        .map(|(i, c)| {
            if i > 0 && (text.len() - i).is_multiple_of(3) {
                format!(",{c}")
            } else {
                c.to_string()
            }
        })
        .collect()
}
pub fn fetch(args: &[String], state: &mut ScriptState) -> Result<(String, String, i32), String> {
    let mut stdout = String::new();
    let result = (|| -> Result<(), String> {
        let bytes = if !args.iter().any(|a| a == "--refresh") && state.exists(CSV) {
            stdout += &format!("캐시 사용: {CSV} (--refresh로 강제 재다운로드)\n");
            state.read_bytes(CSV)?
        } else {
            stdout += &format!("국립국어원 데이터 다운로드 중... ({DATASET_PAGE})\n");
            let mut url = DOWNLOAD_URL.to_owned();
            let mut redirects = 3;
            let bytes = loop {
                state.effects.push(json!({"method":"GET","url":url,"headers":{"User-Agent":"Mozilla/5.0 (krds-ux-writing fetch-mcst-terms.js)"}}));
                let error = get(&state.download, "error");
                if truthy(&error) {
                    return Err(format!("Error: {}", js_text(&error)));
                }
                let status = state
                    .download
                    .get("status")
                    .and_then(Value::as_u64)
                    .filter(|n| *n != 0)
                    .unwrap_or(200);
                let location = get(&state.download, "location");
                if (300..400).contains(&status) && truthy(&location) {
                    if redirects == 0 {
                        return Err("Error: 리다이렉트가 너무 많습니다".into());
                    }
                    redirects -= 1;
                    url = js_text(&location);
                    continue;
                }
                if status != 200 {
                    return Err(format!(
                        "Error: 다운로드 실패: HTTP {status} ({DATASET_PAGE} 에서 다운로드 URL이 바뀌었을 수 있습니다)"
                    ));
                }
                let stream_error = get(&state.download, "streamError");
                if truthy(&stream_error) {
                    return Err(format!("Error: {}", js_text(&stream_error)));
                }
                let bytes = if let Some(bytes) =
                    state.download.get("bodyBytes").and_then(Value::as_str)
                {
                    base64::engine::general_purpose::STANDARD
                        .decode(bytes)
                        .map_err(|e| e.to_string())?
                } else if let Some(chunks) = state.download.get("chunks").and_then(Value::as_array)
                {
                    chunks
                        .iter()
                        .flat_map(|chunk| js_text(chunk).into_bytes())
                        .collect()
                } else {
                    state
                        .download
                        .get("body")
                        .map(js_text)
                        .unwrap_or_default()
                        .into_bytes()
                };
                break bytes;
            };
            let saved = state.mkdir_parent(CSV).and_then(|_| {
                state.write(
                    CSV,
                    json!({"$bytes":base64::engine::general_purpose::STANDARD.encode(&bytes)}),
                )
            });
            if let Err(error) = saved {
                state.callback_failure = state.live_filesystem;
                return Err(error);
            }
            stdout += &format!("다운로드 완료: {} bytes → {CSV}\n", commas(bytes.len()));
            bytes
        };
        let text = String::from_utf8_lossy(&bytes);
        let rows = parse_csv(&json!(text.strip_prefix('\u{feff}').unwrap_or(&text)))?;
        let rows = rows.as_array().cloned().unwrap_or_default();
        stdout += &format!("총 {}개 용어 파싱 완료\n", rows.len());
        let existing = existing(state)?;
        let mut seen = HashSet::new();
        let mut candidates = Vec::new();
        let mut covered = 0;
        for row in &rows {
            let term = get(row, "단어_용어");
            let spelling = get(row, "이표기_오표기");
            let alt = get(row, "대안어(안)");
            if !truthy(&term) || !truthy(&alt) {
                continue;
            }
            let key = js_text(&term);
            if !seen.insert(key.clone()) {
                continue;
            }
            if existing.contains(&key)
                || (truthy(&spelling) && existing.contains(&js_text(&spelling)))
            {
                covered += 1;
            } else {
                candidates.push(json!({"banned":term,"altSpelling":if truthy(&spelling){spelling}else{Value::Null},"alt":alt,"context":"공통"}));
            }
        }
        stdout += &format!(
            "이미 등재됨: {covered}개 / 신규 후보: {}개\n",
            candidates.len()
        );
        state.write_json(CANDIDATES,&json!({"source":"문화체육관광부 국립국어원_쉽고 바른 공공언어 쓰기 평가용 용어 목록","sourceUrl":DATASET_PAGE,"fetchedAt":state.date,"totalTerms":rows.len(),"alreadyCovered":covered,"newCandidates":candidates.len(),"candidates":candidates}))?;
        let mut lines=vec!["# 국립국어원 공공언어 용어 목록 — 신규 후보 (자동 수집)".into(),"".into(),format!("- 출처: [문화체육관광부 국립국어원_쉽고 바른 공공언어 쓰기 평가용 용어 목록]({DATASET_PAGE})"),format!("- 수집일: {}",state.date),format!("- 원본 {}개 중 기존 jargon-dictionary.json 미등재 {}개 (등재됨 {covered}개)",rows.len(),candidates.len()),"".into(),"> ⚠️ 자동 대조 결과이며 그대로 반영하면 안 됩니다. \"맥락\" 열은 기본값(공통)입니다.".into(),"> principles.md § 2.1에 옮기기 전에 다음을 사람이 확인하세요:".into(),"> 1) 공공기관 행정 서비스 맥락에서 실제로 쓰이는 용어인지 (이 목록은 일반 외래어 순화어라 무관한 항목이 섞여 있음)".into(),"> 2) \"맥락\" 열을 실제 서비스/기관명으로 구체화".into(),"> 3) 반영 후 `node scripts/extract-jargon.js` 재실행 필요".into(),"".into(),"| 쓰지 마세요 | 대신 쓰세요 | 맥락 |".into(),"|------------|------------|------|".into()];
        for c in &candidates {
            lines.push(format!(
                "| {} | {} | {} |",
                js_text(&get(c, "banned")),
                js_trim(&js_text(&get(c, "alt")).replace('\n', " ")),
                js_text(&get(c, "context"))
            ));
        }
        lines.push("".into());
        state.write("research/mcst-terms-candidates.md", json!(lines.join("\n")))?;
        stdout += &format!("출력: research/mcst-terms-candidates.md\n출력: {CANDIDATES}\n");
        Ok(())
    })();
    Ok(match result {
        Ok(()) => (stdout, String::new(), 0),
        Err(error) if state.callback_failure => (
            stdout,
            crate::diagnostics::download_callback(&state.root, &error, &state.download),
            1,
        ),
        Err(error) => (
            stdout,
            format!(
                "오류: {}\n",
                error
                    .strip_prefix("Error: ")
                    .or_else(|| error.strip_prefix("SyntaxError: "))
                    .unwrap_or(&error)
            ),
            1,
        ),
    })
}
pub fn score(state: &mut ScriptState) -> Result<(String, String, i32), String> {
    if !state.exists(CANDIDATES) {
        return Ok((
            String::new(),
            format!(
                "{CANDIDATES} 이 없습니다. 먼저 node scripts/fetch-mcst-terms.js 를 실행하세요.\n"
            ),
            1,
        ));
    }
    let data = read_json(state, CANDIDATES)?;
    let candidates = get(&data, "candidates");
    let candidates = candidates
        .as_array()
        .ok_or_else(|| "TypeError: candidates.map is not a function".to_owned())?;
    let mut scored = Vec::new();
    for c in candidates {
        let haystack = format!("{} {}", js_text(&get(c, "banned")), js_text(&get(c, "alt")));
        let matched = KEYWORDS
            .iter()
            .filter(|keyword| {
                haystack
                    .match_indices(**keyword)
                    .any(|(index, _)| match **keyword {
                        "비자" => !haystack[..index].ends_with('소'),
                        "신고" => !haystack[index + keyword.len()..].starts_with('전'),
                        _ => true,
                    })
            })
            .map(|keyword| json!(keyword))
            .collect::<Vec<_>>();
        let mut out = c.as_object().cloned().unwrap_or_default();
        out.insert("matchedKeywords".into(), json!(matched));
        out.insert(
            "tier".into(),
            json!(if matched.is_empty() {
                "generic"
            } else {
                "relevant"
            }),
        );
        scored.push(Value::Object(out));
    }
    let relevant = scored
        .iter()
        .filter(|c| c["tier"] == "relevant")
        .collect::<Vec<_>>();
    let generic = scored
        .iter()
        .filter(|c| c["tier"] == "generic")
        .collect::<Vec<_>>();
    let stdout = format!(
        "전체 {}개 중 관련성 매치: {}개 / 일반 어휘(제외): {}개\n출력: research/mcst-terms-scored.json\n출력: {REVIEW}\n",
        scored.len(),
        relevant.len(),
        generic.len()
    );
    state.write_json("research/mcst-terms-scored.json",&json!({"sourceUrl":get(&data,"sourceUrl"),"fetchedAt":get(&data,"fetchedAt"),"scoredAt":state.date,"total":scored.len(),"relevant":relevant.len(),"generic":generic.len(),"candidates":scored}))?;
    let mut lines=vec!["# MCST 후보 용어 — 관련성 검토 체크리스트".into(),"".into(),format!("- 원본: [research/mcst-terms-candidates.json](./mcst-terms-candidates.json) ({})",js_text(&get(&data,"sourceUrl"))),format!("- 스코어링: {} — principles.md § 2.1 기관명·행정 도메인 키워드 대조",state.date),format!("- 관련성 매치 {}개 / 일반 어휘 제외 {}개",relevant.len(),generic.len()),"".into(),"## 사용법".into(),"".into(),"1. 아래 체크리스트에서 principles.md에 실을 가치가 있는 항목만 `[ ]` → `[x]`로 체크하세요.".into(),"2. 필요하면 `|` 뒤의 \"맥락\" 텍스트를 실제 서비스/기관명으로 고쳐 쓰세요 (기본값: 공통).".into(),"3. 다 골랐으면 `node scripts/apply-mcst-approved.js` 실행 — 체크된 항목만 principles.md § 2.1".into(),"   \"카테고리 3. 외래어·전문 용어\" 표에 자동 삽입되고, 이 파일의 해당 줄은 반영 완료로 표시됩니다.".into(),"4. 반영 후 `node scripts/extract-jargon.js`를 실행해 jargon-dictionary.json을 재생성하세요.".into(),"".into(),format!("## 검토 대상 — 관련성 매치 ({}개)",relevant.len()),"".into()];
    for c in relevant {
        let keywords = get(c, "matchedKeywords");
        let keywords = keywords
            .as_array()
            .into_iter()
            .flatten()
            .map(js_text)
            .collect::<Vec<_>>()
            .join(", ");
        lines.push(format!(
            "- [ ] {} → {} | 공통  <!-- 근거: {keywords} -->",
            js_text(&get(c, "banned")),
            js_trim(&js_text(&get(c, "alt")).replace('\n', " "))
        ));
    }
    lines.extend([
        "".into(),
        format!(
            "## 참고 — 매치 없음, 기본 제외 ({}개, 상위 20개만 표시)",
            generic.len()
        ),
        "".into(),
        "전체 목록은 research/mcst-terms-scored.json 의 `tier: \"generic\"` 항목을 참고하세요."
            .into(),
        "".into(),
    ]);
    for c in generic.into_iter().take(20) {
        lines.push(format!(
            "- {} → {}",
            js_text(&get(c, "banned")),
            js_trim(&js_text(&get(c, "alt")).replace('\n', " "))
        ));
    }
    lines.push("".into());
    state.write(REVIEW, json!(lines.join("\n")))?;
    Ok((stdout, String::new(), 0))
}
fn matches(pattern: &str, text: &[u16]) -> Result<Option<regress::Match>, String> {
    let regex = regress::Regex::new(pattern).map_err(|e| format!("SyntaxError: {e}"))?;
    Ok(regex.find_from_ucs2(text, 0).next())
}
pub fn parse_review(input: &Value) -> Result<Value, String> {
    let text = domain_core::js::string_units(input)
        .ok_or_else(|| "TypeError: reviewText.split is not a function".to_owned())?;
    let mut approved = Vec::new();
    let lines = text.split(|u| *u == 10).collect::<Vec<_>>();
    for (i, line) in lines.iter().enumerate() {
        if String::from_utf16_lossy(line).contains("반영됨") {
            continue;
        }
        if let Some(m) = matches(
            r"^- \[([xX])\]\s*(.+?)\s*→\s*(.+?)\s*\|\s*([^<]+?)\s*(?:<!--.*-->)?\s*$",
            line,
        )? {
            let capture = |n: usize| {
                m.captures
                    .get(n)
                    .and_then(|range| range.clone())
                    .map(|range| value_string(trim_units(&line[range])))
                    .unwrap_or_else(|| json!(""))
            };
            approved.push(
                json!({"lineIndex":i,"banned":capture(1),"alt":capture(2),"context":capture(3)}),
            );
        }
    }
    Ok(json!({"lines":lines.into_iter().map(value_string).collect::<Vec<_>>(),"approved":approved}))
}
pub fn category_range(input: &Value) -> Result<Value, String> {
    let lines = input
        .as_array()
        .ok_or_else(|| "TypeError: principlesLines.findIndex is not a function".to_owned())?;
    let mut header = None;
    for (i, line) in lines.iter().enumerate() {
        if matches(r"^#### 카테고리 3\.\s*외래어", &string_units(line)?)?.is_some() {
            header = Some(i);
            break;
        }
    }
    let header = header.ok_or_else(|| {
        "Error: principles.md에서 \"#### 카테고리 3. 외래어·전문 용어\" 절을 찾지 못했습니다."
            .to_owned()
    })?;
    let mut start = None;
    for (i, line) in lines.iter().enumerate().skip(header) {
        if matches(r"^\|\s*쓰지 마세요", &string_units(line)?)?.is_some() {
            start = Some(i);
            break;
        }
    }
    let start = start.ok_or_else(|| {
        "Error: 카테고리 3 절 안에서 표 헤더(| 쓰지 마세요 |)를 찾지 못했습니다.".to_owned()
    })?;
    let mut end = start + 1;
    while end < lines.len() && string_units(&lines[end])?.first() == Some(&124) {
        end += 1;
    }
    Ok(json!({"lastRowIndex":end-1}))
}
pub fn apply(state: &mut ScriptState) -> Result<(String, String, i32), String> {
    if !state.exists(REVIEW) {
        return Ok((
            String::new(),
            format!(
                "{REVIEW} 이 없습니다. 먼저 fetch-mcst-terms.js / score-mcst-candidates.js 를 실행하세요.\n"
            ),
            1,
        ));
    }
    let review = parse_review(&json!(state.read_text(REVIEW)?))?;
    let approved = get(&review, "approved");
    let approved = approved.as_array().cloned().unwrap_or_default();
    if approved.is_empty() {
        return Ok(("체크된([x]) 신규 항목이 없습니다. research/mcst-terms-review.md 에서 반영할 항목을 체크하세요.\n".into(),String::new(),0));
    }
    let existing = existing(state)?;
    let mut seen = HashSet::new();
    let mut insert = Vec::new();
    let mut skipped = Vec::new();
    for item in &approved {
        let term = js_text(&get(item, "banned"));
        if existing.contains(&term) || !seen.insert(term.clone()) {
            skipped.push(term);
        } else {
            insert.push(item.clone());
        }
    }
    if insert.is_empty() {
        return Ok((
            format!(
                "체크된 항목 {}개가 모두 이미 사전에 있어 반영할 신규 항목이 없습니다.\n",
                approved.len()
            ),
            String::new(),
            0,
        ));
    }
    let original = state.read_text("principles.md")?;
    let mut lines = original.split('\n').map(str::to_owned).collect::<Vec<_>>();
    let range = category_range(&json!(lines))?;
    let index = range["lastRowIndex"].as_u64().unwrap_or(0) as usize + 1;
    let new_rows = insert
        .iter()
        .map(|item| {
            format!(
                "| {} | {} | {} |",
                js_text(&get(item, "banned")),
                js_text(&get(item, "alt")),
                js_text(&get(item, "context"))
            )
        })
        .collect::<Vec<_>>();
    lines.splice(index..index, new_rows);
    state.write("principles.md", json!(lines.join("\n")))?;
    let terms = insert
        .iter()
        .map(|item| js_text(&get(item, "banned")))
        .collect::<HashSet<_>>();
    let indexes = approved
        .iter()
        .filter(|item| terms.contains(&js_text(&get(item, "banned"))))
        .filter_map(|item| item["lineIndex"].as_u64())
        .collect::<HashSet<_>>();
    let updated = get(&review, "lines");
    let updated = updated
        .as_array()
        .into_iter()
        .flatten()
        .enumerate()
        .map(|(i, line)| {
            if indexes.contains(&(i as u64)) {
                format!("{}  ✅ 반영됨 {}", js_text(line), state.date)
            } else {
                js_text(line)
            }
        })
        .collect::<Vec<_>>();
    state.write(REVIEW, json!(updated.join("\n")))?;
    let mut stdout = format!(
        "principles.md § 2.1 \"카테고리 3. 외래어·전문 용어\" 표에 {}개 행 추가:\n",
        insert.len()
    );
    for item in insert {
        stdout += &format!(
            "  + {} → {} ({})\n",
            js_text(&get(&item, "banned")),
            js_text(&get(&item, "alt")),
            js_text(&get(&item, "context"))
        );
    }
    if !skipped.is_empty() {
        stdout += &format!("이미 사전에 있어 건너뜀: {}\n", skipped.join(", "));
    }
    stdout += "\n다음 단계: node scripts/extract-jargon.js 를 실행해 jargon-dictionary.json을 재생성하세요.\n";
    Ok((stdout, String::new(), 0))
}
pub fn download() -> Result<Vec<u8>, String> {
    let client = reqwest::blocking::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(None)
        .build()
        .map_err(|e| e.to_string())?;
    let mut url = DOWNLOAD_URL.to_owned();
    for redirects in (0..=3).rev() {
        let response = client
            .get(&url)
            .header(
                "User-Agent",
                "Mozilla/5.0 (krds-ux-writing fetch-mcst-terms.js)",
            )
            .send()
            .map_err(|e| e.to_string())?;
        let status = response.status().as_u16();
        if (300..400).contains(&status)
            && let Some(location) = response
                .headers()
                .get("location")
                .and_then(|v| v.to_str().ok())
        {
            if redirects == 0 {
                return Err("리다이렉트가 너무 많습니다".into());
            }
            url = location.into();
            continue;
        }
        if status != 200 {
            return Err(format!(
                "다운로드 실패: HTTP {status} ({DATASET_PAGE} 에서 다운로드 URL이 바뀌었을 수 있습니다)"
            ));
        }
        return response
            .bytes()
            .map(|bytes| bytes.to_vec())
            .map_err(|e| e.to_string());
    }
    Err("리다이렉트가 너무 많습니다".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn quoted_csv_and_keyword_exceptions() {
        assert_eq!(
            parse_line(&json!("\"a,b\",\"c\"\"d\",😀")).ok(),
            Some(json!(["a,b", "c\"d", "😀"]))
        );
        assert!(category_range(&json!([])).is_err());
        assert_eq!(
            parse_review(&json!("- [x] 비자 → 체류 허가 | 공통"))
                .ok()
                .map(|v| v["approved"].as_array().map_or(0, Vec::len)),
            Some(1)
        );
    }
}
