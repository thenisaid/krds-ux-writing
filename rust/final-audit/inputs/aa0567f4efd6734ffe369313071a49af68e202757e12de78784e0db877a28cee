//! Functional algorithms recorded from the original browser wrappers.
#![forbid(unsafe_code)]
fn error(value: wasm_bindgen::JsValue) -> String {
    let name = js_sys::Reflect::get(&value, &"name".into())
        .ok()
        .and_then(|v| v.as_string())
        .unwrap_or_else(|| "Error".into());
    let message = js_sys::Reflect::get(&value, &"message".into())
        .ok()
        .and_then(|v| v.as_string())
        .unwrap_or_default();
    format!("{name}: {message}")
}
pub fn normalize_path(input: String) -> Result<String, String> {
    krds_web_common::functional::normalize_path(input).map_err(error)
}
pub fn path_for_file(input: String) -> Result<String, String> {
    krds_web_common::functional::path_for_file(input).map_err(error)
}
pub fn label_problems(input: String) -> Result<String, String> {
    krds_web_common::functional::label_problems(input).map_err(error)
}
pub fn active_tab_for(input: String) -> Result<String, String> {
    krds_web_common::functional::active_tab_for(input).map_err(error)
}
pub fn active_sub_for(input: String) -> Result<String, String> {
    krds_web_common::functional::active_sub_for(input).map_err(error)
}
pub fn aria_current_for(input: String) -> Result<String, String> {
    krds_web_common::functional::aria_current_for(input).map_err(error)
}
pub fn base_paths(context: String, input: String) -> Result<String, String> {
    krds_web_common::functional::base_paths(context, input).map_err(error)
}
pub fn parse_derived_guide(input: String) -> Result<String, String> {
    krds_web_common::functional::parse_derived_guide(input).map_err(error)
}
pub fn render_archive(input: String) -> Result<String, String> {
    krds_web_common::functional::render_archive(input).map_err(error)
}
pub fn build_full_entries(input: String) -> Result<String, String> {
    krds_web_common::functional::build_full_entries(input).map_err(error)
}
pub fn render_full_rows(input: String) -> Result<String, String> {
    krds_web_common::functional::render_full_rows(input).map_err(error)
}
pub fn normalize_dictionary(input: String) -> Result<String, String> {
    krds_web_common::functional::normalize_dictionary(input).map_err(error)
}
pub fn build_vis_node(input: String) -> Result<String, String> {
    krds_web_common::functional::build_vis_node(input).map_err(error)
}
pub fn build_vis_edge(input: String, index: f64) -> Result<String, String> {
    krds_web_common::functional::build_vis_edge(input, index).map_err(error)
}

#[cfg(test)]
mod tests {
    #[test]
    fn arbitrary_host_prefix_does_not_strip_neighbor_segment() {
        let base = krds_web_common::functional::BasePath {
            root: "/한국😀".into(),
        };
        assert_eq!(base.relative("/한국😀-other/a"), "/한국😀-other/a");
        assert_eq!(base.normalize("/krds-ux-writing?x=😀"), "/한국😀/?x=😀");
    }
}
