//! Original content overlay offsets and rendering through an extracted facade.
#![forbid(unsafe_code)]
pub fn characterize(input: String) -> Result<String, String> {
    krds_extension::core::characterize_content(&input)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn korean_emoji_line_offsets_and_issue_application_ranges() {
        assert_eq!(
            characterize(r#"{"fn":"offsets","args":[["😀귀하","한글",""]]}"#.into()).unwrap(),
            "[0,5,8]"
        );
        let output = characterize(r#"{"fn":"render","args":["😀귀하",[{"line":1,"col":3,"match":"귀하","severity":"error"}]]}"#.into()).unwrap();
        let output: serde_json::Value = serde_json::from_str(&output).unwrap();
        assert_eq!(output["marks"][0]["start"], 2);
        assert!(output["html"].as_str().unwrap().starts_with("😀<mark"));
    }
}
