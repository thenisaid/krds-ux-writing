use krds_generation_core::port::{Platform, StreamParser};
use serde_json::{Value, json};

fn edge_error() -> Value {
    json!({"type":"error","message":"연결이 끊겼습니다. 다시 시도하거나 기본 양식을 사용해 주세요."})
}

#[test]
fn edge_null_event_cancels_once_across_chunk_splits_and_eof() {
    for platform in [Platform::Vercel, Platform::Cloudflare] {
        for wire in [
            "data: null",
            "data: null\n\n",
            "data: null\r\n\r\ndata: {\"type\":\"message_stop\"}\n",
        ] {
            for split in 0..=wire.len() {
                let mut parser = StreamParser::new(platform, false);
                let mut events = parser.push(&wire[..split]);
                events.extend(parser.push(&wire[split..]));
                events.extend(parser.finish());
                assert_eq!(events, vec![edge_error()], "{platform:?}: {split}");
                let body = format!("data: {}\n\n", events[0]);
                assert_eq!(body.len(), 124);
                assert!(
                    parser
                        .push("data: {\"type\":\"message_stop\"}\n")
                        .is_empty()
                );
                assert!(parser.failure("later transport error").is_empty());
                assert!(parser.finish().is_empty());
            }
        }
    }
}

#[test]
fn edge_null_retains_prior_content_and_stops_before_later_events() {
    let wire = "data: {\"type\":\"content_block_delta\",\"delta\":{\"type\":\"text_delta\",\"text\":\"앞😀\"}}\ndata: null\ndata: {\"type\":\"message_stop\"}\n";
    for platform in [Platform::Vercel, Platform::Cloudflare] {
        for split in wire
            .char_indices()
            .map(|(index, _)| index)
            .chain([wire.len()])
        {
            let mut parser = StreamParser::new(platform, false);
            let mut events = parser.push(&wire[..split]);
            events.extend(parser.push(&wire[split..]));
            events.extend(parser.finish());
            assert_eq!(
                events,
                vec![json!({"type":"chunk","text":"앞😀"}), edge_error()],
                "{platform:?}: {split}"
            );
        }
    }
}

#[test]
fn native_null_and_edge_other_json_values_keep_their_existing_behavior() {
    let mut native = StreamParser::new(Platform::Native, false);
    assert!(native.push("data: null\n").is_empty());
    assert_eq!(
        native.push("data: {\"type\":\"message_stop\"}\n"),
        vec![json!({"type":"done"})]
    );
    for platform in [Platform::Vercel, Platform::Cloudflare] {
        let mut parser = StreamParser::new(platform, false);
        assert!(parser.push("data: [DONE]\ndata: {\ndata: false\ndata: 0\ndata: []\ndata: {}\ndata: \"text\"\n").is_empty());
        assert_eq!(
            parser.push("data: {\"type\":\"message_stop\"}\n"),
            vec![json!({"type":"done"})]
        );
    }
}
