//! RDF/XML export, retaining original element order and Python collection semantics.
use super::pydata::{self as data, PyString, Value as PyValue};
use crate::pycompat::{self as py, PyError};
use serde_json::{Map, Value, json};
use std::sync::OnceLock;

fn constants() -> &'static Value {
    static CONSTANTS: OnceLock<Value> = OnceLock::new();
    // INFALLIBLE: this immutable JSON asset is parsed during the build/tests.
    CONSTANTS.get_or_init(|| {
        serde_json::from_str(include_str!("../assets/owl-constants.json")).expect("OWL constants")
    })
}

#[derive(Default)]
struct Node {
    tag: String,
    attrs: Vec<(String, PyString)>,
    text: PyValue,
    children: Vec<Node>,
}

impl Node {
    fn new(tag: &str, attrs: &[(&str, String)]) -> Self {
        Self {
            tag: tag.into(),
            attrs: attrs
                .iter()
                .map(|(k, v)| (k.to_string(), PyString::from(v.as_str())))
                .collect(),
            ..Self::default()
        }
    }
    fn child(&mut self, tag: &str, attrs: &[(&str, String)], text: PyValue) {
        let mut node = Self::new(tag, attrs);
        node.text = text;
        self.children.push(node);
    }
    fn literal(&mut self, tag: &str, text: impl Into<String>) {
        self.child(tag, &[], PyValue::string(text.into()));
    }
    fn label(&mut self, text: PyValue) {
        self.child("rdfs:label", &[("xml:lang", "ko".into())], text);
    }
    fn resource(&mut self, tag: &str, resource: impl Into<PyString>) {
        let mut child = Self::new(tag, &[]);
        child.attrs.push(("rdf:resource".into(), resource.into()));
        self.children.push(child);
    }
    fn validate(&self) -> Result<(), PyError> {
        if data::truth(&self.text) && !self.text.is_string() {
            if (self.text.is_array() || self.text.is_object())
                && !["&", "<", ">"]
                    .iter()
                    .any(|s| self.text.container_contains(s))
            {
                return Err(PyError::type_error(format!(
                    "string argument expected, got '{}'",
                    data::type_name(&self.text)
                )));
            }
            return Err(PyError::type_error(format!(
                "cannot serialize {} (type {})",
                data::repr(&self.text),
                data::type_name(&self.text)
            )));
        }
        for child in &self.children {
            child.validate()?;
        }
        Ok(())
    }
    fn serialize(&self, out: &mut PyString, depth: usize, pretty: bool) {
        if pretty {
            out.push_str(&"  ".repeat(depth));
        }
        out.push('<');
        out.push_str(&self.tag);
        for (key, value) in &self.attrs {
            out.push(' ');
            out.push_str(key);
            out.push_str("=\"");
            out.push_text(&escape(value, true, pretty));
            out.push('"');
        }
        let text = self.text.as_str().cloned().unwrap_or_default();
        if self.children.is_empty() && text.is_empty() {
            out.push_str(if pretty { "/>" } else { " />" });
        } else {
            out.push('>');
            if !text.is_empty() {
                out.push_text(&escape(&text, false, pretty));
            }
            if !self.children.is_empty() {
                if pretty {
                    out.push('\n');
                }
                for child in &self.children {
                    child.serialize(out, depth + 1, pretty);
                }
                if pretty {
                    out.push_str(&"  ".repeat(depth));
                }
            }
            out.push_str("</");
            out.push_str(&self.tag);
            out.push('>');
        }
        if pretty {
            out.push('\n');
        }
    }
}

fn escape(text: &PyString, attr: bool, pretty: bool) -> PyString {
    let mut result = PyString::default();
    let mut after_cr = false;
    for mut ch in text.0.iter().copied() {
        if pretty && !attr {
            if ch == 10 && after_cr {
                after_cr = false;
                continue;
            }
            after_cr = ch == 13;
            if ch == 13 {
                ch = 10;
            }
        }
        result.push_str(match ch {
            38 => "&amp;",
            60 => "&lt;",
            62 => "&gt;",
            34 if attr => "&quot;",
            13 if attr => "&#13;",
            10 if attr => "&#10;",
            9 if attr => {
                if pretty {
                    "&#9;"
                } else {
                    "&#09;"
                }
            }
            ch => {
                result.0.push(ch);
                continue;
            }
        });
    }
    result
}

fn invalid_xml(text: &str) -> Option<PyError> {
    let mut line = 1;
    let mut column = 0;
    let mut after_cr = false;
    for ch in text.chars() {
        let cp = ch as u32;
        if (cp < 32 && !matches!(cp, 9 | 10 | 13)) || matches!(cp, 0xfffe | 0xffff) {
            return Some(PyError::new(
                "ExpatError",
                format!("not well-formed (invalid token): line {line}, column {column}"),
            ));
        }
        if ch == '\r' || (ch == '\n' && !after_cr) {
            line += 1;
            column = 0;
        } else if ch != '\n' {
            column += 1;
        }
        after_cr = ch == '\r';
    }
    None
}

fn required(value: &PyValue, key: &str) -> Result<PyValue, PyError> {
    if let Some(object) = value.as_object() {
        return object
            .get(&PyString::from(key))
            .cloned()
            .ok_or_else(|| PyError::new("KeyError", format!("'{key}'")));
    }
    Err(PyError::type_error(match data::type_name(value) {
        "list" => "list indices must be integers or slices, not str".into(),
        "str" => "string indices must be integers, not 'str'".into(),
        _ => format!("'{}' object is not subscriptable", data::type_name(value)),
    }))
}

fn input_data(input: &Value, key: &str, root: &str) -> Result<PyValue, PyError> {
    let path = format!(
        "{root}/{}",
        if key == "jargon" {
            "jargon-dictionary.json"
        } else {
            "agency-issues.json"
        }
    );
    if input["missing"]
        .as_array()
        .is_some_and(|v| v.contains(&Value::String(path.clone())))
    {
        return Err(PyError::new(
            "FileNotFoundError",
            format!("[Errno 2] No such file or directory: '{}'", path),
        ));
    }
    if let Some(raw) = input[format!("{key}Raw")].as_str() {
        return parse_data_with_limit(raw, input["intLimit"].as_u64().unwrap_or(4300) as usize);
    }
    Ok(PyValue::from_json(&input[key]))
}

pub(crate) fn parse_data(raw: &str) -> Result<PyValue, PyError> {
    parse_data_with_limit(raw, 4300)
}

pub(crate) fn parse_data_with_limit(raw: &str, limit: usize) -> Result<PyValue, PyError> {
    data::parse(raw, limit)
}

pub(crate) fn read_text(bytes: Vec<u8>) -> Result<String, PyError> {
    String::from_utf8(bytes)
        // Python's open(..., encoding='utf-8') performs universal newline reading.
        .map(|text| text.replace("\r\n", "\n").replace('\r', "\n"))
        .map_err(|error| {
            let invalid = error.utf8_error();
            let start = invalid.valid_up_to();
            let bytes = error.as_bytes();
            let count = invalid.error_len().unwrap_or(bytes.len() - start);
            let reason = if invalid.error_len().is_none() {
                "unexpected end of data"
            } else if matches!(bytes[start], 0xc2..=0xf4) {
                "invalid continuation byte"
            } else {
                "invalid start byte"
            };
            let position = if count == 1 {
                format!("byte 0x{:02x} in position {start}", bytes[start])
            } else {
                format!("bytes in position {start}-{}", start + count - 1)
            };
            PyError::new(
                "UnicodeDecodeError",
                format!("'utf-8' codec can't decode {position}: {reason}"),
            )
        })
}

type Frequencies = Vec<(PyValue, Vec<(PyString, usize)>)>;

fn render(
    input: &Value,
    stdout: &mut String,
    files: &mut Map<String, Value>,
) -> Result<(), PyError> {
    let root = input["root"].as_str().unwrap_or("/virtual/krds");
    stdout.push_str("📂 데이터 로딩...\n");
    let jargon = input_data(input, "jargon", root)?;
    let issues = input_data(input, "issues", root)?;
    let entries = required(&jargon, "entries")?;
    let issues = required(&issues, "issues")?;
    let empty = PyValue::string("");
    let mut freq: Frequencies = Vec::new();
    for issue in data::values(&issues)? {
        let agency = data::get(&issue, "agency", &empty)?;
        let original = data::get(&issue, "original", &empty)?;
        let title = data::get(&issue, "title", &empty)?;
        let Some(original) = original.as_str() else {
            return Err(PyError::type_error(format!(
                "unsupported operand type(s) for +: '{}' and 'str'",
                data::type_name(original)
            )));
        };
        let Some(title) = title.as_str() else {
            return Err(PyError::type_error(format!(
                "can only concatenate str (not \"{}\") to str",
                data::type_name(title)
            )));
        };
        let mut text = original.clone();
        text.push(' ');
        text.push_text(title);
        for entry in data::values(&entries)? {
            let banned = data::get(&entry, "banned", &empty)?;
            if !data::truth(banned) {
                continue;
            }
            let Some(banned) = banned.as_str() else {
                return Err(PyError::type_error(format!(
                    "'in <string>' requires string as left operand, not {}",
                    data::type_name(banned)
                )));
            };
            if !text.contains(banned) {
                continue;
            }
            if agency.is_array() || agency.is_object() {
                return Err(PyError::type_error(format!(
                    "unhashable type: '{}'",
                    data::type_name(agency)
                )));
            }
            let index = freq
                .iter()
                .position(|(a, _)| data::equal(a, agency))
                .unwrap_or_else(|| {
                    freq.push((agency.clone(), Vec::new()));
                    freq.len() - 1
                });
            let terms = &mut freq[index].1;
            if let Some((_, count)) = terms.iter_mut().find(|(term, _)| term == banned) {
                *count += 1;
            } else {
                terms.push((banned.clone(), 1));
            }
        }
    }
    let links: usize = freq.iter().map(|(_, terms)| terms.len()).sum();
    stdout.push_str(&format!("  사전: {}개 항목\n  기관 이슈: {}개\n  기관-용어 연결: {links}개\n\n🔧 OWL/RDF 생성 중...\n",data::len(&entries)?,data::len(&issues)?));
    let c = constants();
    let ns = c["NS_KRDS"].as_str().unwrap_or_default();
    let iri = ns.trim_end_matches('#');
    let mut rdf = Node::new(
        "rdf:RDF",
        &[
            ("xmlns", ns.into()),
            ("xmlns:rdf", py::stringify(&c["NS_RDF"])),
            ("xmlns:rdfs", py::stringify(&c["NS_RDFS"])),
            ("xmlns:owl", py::stringify(&c["NS_OWL"])),
            ("xmlns:xsd", py::stringify(&c["NS_XSD"])),
            ("xml:base", ns.into()),
        ],
    );
    let mut ontology = Node::new("owl:Ontology", &[("rdf:about", iri.into())]);
    ontology.literal("rdfs:label", "KRDS UX Writing 행정어 온톨로지");
    ontology.literal(
        "rdfs:comment",
        "KRDS 3대 원칙(무번역·정보핵심화·심리적안전망) 기반 공공기관 행정어 지식 그래프",
    );
    ontology.literal("owl:versionInfo", "1.0.0");
    rdf.children.push(ontology);
    for class in c["CLASSES"].as_array().into_iter().flatten() {
        let mut node = Node::new(
            "owl:Class",
            &[("rdf:about", format!("{ns}{}", py::stringify(&class[0])))],
        );
        node.label(PyValue::from_json(&class[1]));
        node.child(
            "rdfs:comment",
            &[("xml:lang", "ko".into())],
            PyValue::from_json(&class[2]),
        );
        rdf.children.push(node);
    }
    for prop in c["OBJ_PROPS"].as_array().into_iter().flatten() {
        let mut node = Node::new(
            "owl:ObjectProperty",
            &[("rdf:about", format!("{ns}{}", py::stringify(&prop[0])))],
        );
        node.label(PyValue::from_json(&prop[1]));
        node.resource("rdfs:domain", format!("{ns}{}", py::stringify(&prop[2])));
        node.resource("rdfs:range", format!("{ns}{}", py::stringify(&prop[3])));
        rdf.children.push(node);
    }
    for prop in c["DT_PROPS"].as_array().into_iter().flatten() {
        let mut node = Node::new(
            "owl:DatatypeProperty",
            &[("rdf:about", format!("{ns}{}", py::stringify(&prop[0])))],
        );
        node.label(PyValue::from_json(&prop[1]));
        node.resource(
            "rdfs:range",
            format!(
                "{}{}",
                py::stringify(&c["NS_XSD"]),
                py::stringify(&prop[2])
                    .split(':')
                    .nth(1)
                    .unwrap_or_default()
            ),
        );
        rdf.children.push(node);
    }
    for (key, info) in c["PRINCIPLES"].as_object().into_iter().flatten() {
        let mut node = individual(
            format!(
                "{ns}Principle_{}",
                data::slugify(&PyValue::string(key.as_str()))
            ),
            format!("{ns}Principle"),
        );
        node.label(PyValue::from_json(&info["label"]));
        node.child(
            "rdfs:comment",
            &[("xml:lang", "ko".into())],
            PyValue::from_json(&info["desc"]),
        );
        rdf.children.push(node);
    }
    let mut cats = Vec::new();
    for entry in data::values(&entries)? {
        if let Some(object) = entry.as_object() {
            if let Some(cat) = object.get(&PyString::from("cat")) {
                cats.push(cat.clone());
            }
        } else if entry.is_scalar() {
            return Err(PyError::type_error(format!(
                "argument of type '{}' is not a container or iterable",
                data::type_name(&entry)
            )));
        } else if entry.container_contains("cat")
            || entry
                .as_str()
                .is_some_and(|s| s.contains(&PyString::from("cat")))
        {
            required(&entry, "cat")?;
        }
    }
    let seed = input["seed"].as_u64().unwrap_or(0) as u32;
    let secret: [u8; 16] = if let Some(bytes) = input["hashSecret"].as_array() {
        std::array::from_fn(|i| bytes.get(i).and_then(Value::as_u64).unwrap_or(0) as u8)
    } else {
        py::hash_secret(seed)
    };
    let categories = data::set_order(cats, &secret)?;
    for cat in &categories {
        let mut node = individual(
            format!("{ns}Category_{}", data::slugify(cat)),
            format!("{ns}JargonCategory"),
        );
        node.label(cat.clone());
        rdf.children.push(node);
    }
    for (key, info) in c["AGENCIES"].as_object().into_iter().flatten() {
        let mut node = individual(format!("{ns}Agency_{key}"), format!("{ns}Agency"));
        node.label(PyValue::from_json(&info["label"]));
        node.resource("rdfs:seeAlso", py::stringify(&info["url"]));
        rdf.children.push(node);
    }
    let default_cat = PyValue::string("기타");
    let mut count = 0;
    for (i, entry) in data::values(&entries)?.iter().enumerate() {
        let mut banned = data::get(entry, "banned", &empty)?.clone();
        if !data::truth(&banned) {
            if data::truth(data::get(entry, "bannedRegex", &PyValue::null())?) {
                banned = PyValue::string(format!("regex_{i}"));
            } else {
                continue;
            }
        }
        let alt = data::get(entry, "alt", &empty)?;
        let cat = data::get(entry, "cat", &default_cat)?;
        let mut node = individual(
            format!("{ns}Jargon_{}", data::slugify(&banned)),
            format!("{ns}AdministrativeJargon"),
        );
        node.label(banned.clone());
        node.child("ns0:bannedForm", &[], banned.clone());
        let cat_key = cat.as_str().and_then(|s| s.utf8().ok()).unwrap_or_default();
        if cat.is_array() || cat.is_object() {
            return Err(PyError::type_error(format!(
                "unhashable type: '{}'",
                data::type_name(cat)
            )));
        }
        node.literal(
            "ns0:severity",
            c["SEVERITY_MAP"][&cat_key].as_str().unwrap_or("warning"),
        );
        if data::truth(alt) {
            let slice = alt.slice(30)?;
            node.resource(
                "ns0:hasReplacement",
                format!("{ns}Replacement_{}", data::slugify(&slice)),
            );
            node.child(
                "rdfs:comment",
                &[("xml:lang", "ko".into())],
                PyValue::string(data::stringify(alt).prefixed("대체어: ")),
            );
        }
        node.resource(
            "ns0:belongsToCategory",
            format!("{ns}Category_{}", data::slugify(cat)),
        );
        if let Some(principle) = c["CAT_TO_PRINCIPLE"][&cat_key].as_str() {
            node.resource(
                "ns0:violatesPrinciple",
                format!(
                    "{ns}Principle_{}",
                    data::slugify(&PyValue::string(principle))
                ),
            );
        }
        for (agency, terms) in &freq {
            if let Some((_, n)) = terms.iter().find(|(term, _)| banned.as_str() == Some(term)) {
                node.resource(
                    "ns0:usedByAgency",
                    data::stringify(agency).prefixed(&format!("{ns}Agency_")),
                );
                node.literal("ns0:issueCount", n.to_string());
            }
        }
        rdf.children.push(node);
        count += 1;
    }
    if count > 0 {
        rdf.attrs.insert(0, ("xmlns:ns0".into(), ns.into()));
    }
    stdout.push_str("\n💾 저장 중...\n");
    rdf.validate()?;
    let declaration = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>";
    let mut compact = PyString::from(declaration);
    rdf.serialize(&mut compact, 0, false);
    let compact = compact.utf8()?;
    if let Some(error) = invalid_xml(&compact) {
        return Err(error);
    }
    let mut xml = PyString::from(format!("{declaration}\n"));
    rdf.serialize(&mut xml, 0, true);
    let xml = xml.utf8()?;
    let owl = format!("{root}/krds-ontology.owl");
    let report_path = format!("{root}/ontology-report.json");
    files.insert(owl.clone(), Value::String(xml));
    let report = json!({"version":"1.0.0","generated":input["now"],"stats":{"classes":6,"object_properties":5,"datatype_properties":4,"principles":3,"agencies":3,"categories":categories.len(),"jargon_instances":count,"agency_term_links":links},"ontology_iri":iri,"playground_import":"https://microsoft.github.io/Ontology-Playground/#/designer"});
    files.insert(
        report_path.clone(),
        Value::String(
            serde_json::to_string_pretty(&report)
                .map_err(|e| PyError::new("ValueError", e.to_string()))?,
        ),
    );
    stdout.push_str(&format!("  → {owl}\n  → {report_path}\n\n✅ 완료!\n   클래스: 6개\n   속성: 9개 (5 object + 4 datatype)\n   행정어 인스턴스: {count}개\n   기관-용어 연결: {links}개\n\n📋 다음 단계:\n   1. {owl} 파일을 Ontology Playground에 Import\n   2. https://microsoft.github.io/Ontology-Playground/#/designer\n   3. 'Import' 버튼 → 'krds-ontology.owl' 선택\n"));
    Ok(())
}

fn individual(id: String, kind: String) -> Node {
    let mut node = Node::new("owl:NamedIndividual", &[("rdf:about", id)]);
    node.resource("rdf:type", kind);
    node
}

/// Exact fixture facade, including serialized exceptions and partial writes.
pub fn export_owl(input: &Value) -> Value {
    let mut stdout = String::new();
    let mut files = Map::new();
    let result = render(input, &mut stdout, &mut files);
    let mut out = json!({"stdout":stdout,"stderr":"","status":0,"files":files});
    if let Err(error) = result {
        out["stderr"] = Value::String(format!("{}\n", error.display()));
        out["status"] = json!(1);
        out["error"] = json!({"type":error.kind,"message":error.message});
    }
    out
}
