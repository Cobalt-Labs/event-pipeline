pub mod event;
pub mod pipeline;

#[cfg(test)]
mod tests {
    use crate::event::{DropReason, EventKind, RawEvent};
    use crate::pipeline::{normalize_event, run_pipeline};

    #[test]
    fn normalizes_paths_and_event_kinds() {
        let raw = RawEvent {
            timestamp_ms: 1_700_000_000_000,
            session_id: " sess-1 ".to_string(),
            kind: "PageView".to_string(),
            path: "docs/getting-started/?ref=nav".to_string(),
        };

        let normalized = normalize_event(raw).expect("event should be valid");
        assert_eq!(normalized.session_id, "sess-1");
        assert_eq!(normalized.kind, EventKind::PageView);
        assert_eq!(normalized.path, "/docs/getting-started");
    }

    #[test]
    fn rejects_missing_session_id() {
        let raw = RawEvent {
            timestamp_ms: 1_700_000_000_000,
            session_id: "   ".to_string(),
            kind: "click".to_string(),
            path: "/".to_string(),
        };

        assert_eq!(normalize_event(raw), Err(DropReason::EmptySessionId));
    }

    #[test]
    fn aggregates_valid_and_dropped_events() {
        let events = vec![
            RawEvent {
                timestamp_ms: 1,
                session_id: "s1".to_string(),
                kind: "page_view".to_string(),
                path: "/".to_string(),
            },
            RawEvent {
                timestamp_ms: 2,
                session_id: "s1".to_string(),
                kind: "click".to_string(),
                path: "/pricing/".to_string(),
            },
            RawEvent {
                timestamp_ms: 3,
                session_id: "s2".to_string(),
                kind: "page_view".to_string(),
                path: "/pricing?utm=1".to_string(),
            },
            RawEvent {
                timestamp_ms: 4,
                session_id: "".to_string(),
                kind: "page_view".to_string(),
                path: "/".to_string(),
            },
        ];

        let report = run_pipeline(events);
        assert_eq!(report.total_received, 4);
        assert_eq!(report.total_valid, 3);
        assert_eq!(report.total_dropped, 1);
        assert_eq!(report.unique_sessions, 2);
        assert_eq!(report.counts_by_kind.get(&EventKind::PageView), Some(&2));
        assert_eq!(report.counts_by_kind.get(&EventKind::Click), Some(&1));
        assert_eq!(report.counts_by_path.get("/pricing"), Some(&2));
        assert_eq!(report.counts_by_path.get("/"), Some(&1));
    }
}
