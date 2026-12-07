use krds_http_host::settings;
use std::collections::HashMap;

#[test]
fn immutable_original_dotenv_records_preserve_values_keys_and_precedence() {
    let records: serde_json::Value =
        serde_json::from_str(include_str!("../../config-reference/dotenv.json"))
            .expect("original configuration records");
    let records = records.as_array().expect("records");
    assert_eq!(records.len(), 34);
    for record in records {
        let input = &record["input"];
        let env: HashMap<String, String> = input
            .get("env")
            .map(|value| serde_json::from_value(value.clone()).expect("process variables"))
            .unwrap_or_default();
        let actual = settings::parse(input["text"].as_str().expect("dotenv text"), env);
        let expected: HashMap<String, String> =
            serde_json::from_value(record["output"].clone()).expect("original variables");
        // Environment enumeration is not returned or serialized by the service.
        // Every key and every byte of its value must agree.
        assert_eq!(actual, expected, "input: {input}");
    }
}

#[test]
fn original_node_listen_normalization_and_errors_are_exact() {
    let records: serde_json::Value =
        serde_json::from_str(include_str!("../../config-reference/ports.json"))
            .expect("original port records");
    let records = records.as_array().expect("records");
    assert_eq!(records.len(), 33);
    for record in records {
        let input = record["input"].as_str().expect("port input");
        let actual = match settings::binding(input, 3000) {
            Ok(settings::Binding::Tcp(port)) => serde_json::json!({"kind":"tcp", "port":port}),
            Ok(settings::Binding::Pipe(path)) => serde_json::json!({"kind":"pipe", "path":path}),
            Err(error) => {
                serde_json::json!({"error":"RangeError", "message":error.message, "code":"ERR_SOCKET_BAD_PORT"})
            }
        };
        assert_eq!(actual, record["output"], "input: {input:?}");
    }
}

#[test]
fn original_server_startup_output_is_byte_exact() {
    let records: serde_json::Value =
        serde_json::from_str(include_str!("../../config-reference/startup.json"))
            .expect("original startup records");
    let records = records.as_array().expect("records");
    assert_eq!(records.len(), 7);
    for record in records {
        let input = &record["input"];
        let env: HashMap<String, String> =
            serde_json::from_value(input["env"].clone()).expect("environment");
        assert_eq!(
            settings::startup(&env, input["lan"].as_str()),
            record["output"].as_str().expect("stdout")
        );
    }
}
