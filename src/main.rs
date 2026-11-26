use analytics_pipeline::event::RawEvent;
use analytics_pipeline::pipeline::{format_report, run_pipeline};

fn sample_events() -> Vec<RawEvent> {
    vec![
        RawEvent {
            timestamp_ms: 1_700_000_001_000,
            session_id: "sess_a".to_string(),
            kind: "page_view".to_string(),
            path: "/".to_string(),
        },
        RawEvent {
            timestamp_ms: 1_700_000_002_500,
            session_id: "sess_a".to_string(),
            kind: "click".to_string(),
            path: "/docs/?ref=hero".to_string(),
        },
        RawEvent {
            timestamp_ms: 1_700_000_004_000,
            session_id: "sess_b".to_string(),
            kind: "PageView".to_string(),
            path: "docs/".to_string(),
        },
        RawEvent {
            timestamp_ms: 1_700_000_005_000,
            session_id: "sess_b".to_string(),
            kind: "signup".to_string(),
            path: "/pricing".to_string(),
        },
        // Malformed event (empty session_id) to demonstrate filtering.
        RawEvent {
            timestamp_ms: 1_700_000_006_000,
            session_id: "   ".to_string(),
            kind: "page_view".to_string(),
            path: "/".to_string(),
        },
    ]
}

fn main() {
    let raw_events = sample_events();
    let report = run_pipeline(raw_events);
    println!("{}", format_report(&report));
}
