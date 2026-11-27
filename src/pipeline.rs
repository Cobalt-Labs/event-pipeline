use std::collections::{HashMap, HashSet};

use crate::event::{DropReason, EventKind, NormalizedEvent, RawEvent};

/// Aggregated metrics produced from a batch of normalized events.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnalyticsReport {
    pub total_received: usize,
    pub total_valid: usize,
    pub total_dropped: usize,
    pub unique_sessions: usize,
    pub counts_by_kind: HashMap<EventKind, usize>,
    pub counts_by_path: HashMap<String, usize>,
}

/// Validates and normalizes a raw event.
pub fn normalize_event(raw: RawEvent) -> Result<NormalizedEvent, DropReason> {
    let session_id = raw.session_id.trim().to_string();
    if session_id.is_empty() {
        return Err(DropReason::EmptySessionId);
    }

    let kind_trimmed = raw.kind.trim();
    if kind_trimmed.is_empty() {
        return Err(DropReason::EmptyKind);
    }

    let path = normalize_path(&raw.path).ok_or(DropReason::InvalidPath)?;

    Ok(NormalizedEvent {
        timestamp_ms: raw.timestamp_ms,
        session_id,
        kind: EventKind::parse(kind_trimmed),
        path,
    })
}

fn normalize_path(raw_path: &str) -> Option<String> {
    let trimmed = raw_path.trim();
    if trimmed.is_empty() {
        return None;
    }

    // Strip query string and trailing slash (except root "/").
    let without_query = trimmed.split('?').next().unwrap_or(trimmed);
    let with_leading_slash = if without_query.starts_with('/') {
        without_query.to_string()
    } else {
        format!("/{without_query}")
    };

    if with_leading_slash.len() > 1 && with_leading_slash.ends_with('/') {
        Some(with_leading_slash.trim_end_matches('/').to_string())
    } else {
        Some(with_leading_slash)
    }
}

/// Runs a rough end-to-end analytics pipeline over a batch of raw events:
/// ingest -> validate/normalize -> aggregate.
pub fn run_pipeline(raw_events: Vec<RawEvent>) -> AnalyticsReport {
    let total_received = raw_events.len();
    let mut valid_events = Vec::with_capacity(total_received);
    let mut total_dropped = 0;

    for raw in raw_events {
        match normalize_event(raw) {
            Ok(event) => valid_events.push(event),
            Err(_reason) => total_dropped += 1,
        }
    }

    aggregate(&valid_events, total_received, total_dropped)
}

fn aggregate(
    events: &[NormalizedEvent],
    total_received: usize,
    total_dropped: usize,
) -> AnalyticsReport {
    let mut sessions = HashSet::new();
    let mut counts_by_kind = HashMap::new();
    let mut counts_by_path = HashMap::new();

    for event in events {
        sessions.insert(event.session_id.as_str());
        *counts_by_kind.entry(event.kind.clone()).or_insert(0) += 1;
        *counts_by_path.entry(event.path.clone()).or_insert(0) += 1;
    }

    AnalyticsReport {
        total_received,
        total_valid: events.len(),
        total_dropped,
        unique_sessions: sessions.len(),
        counts_by_kind,
        counts_by_path,
    }
}

/// Formats an `AnalyticsReport` as a human-readable summary for stdout/logging sinks.
pub fn format_report(report: &AnalyticsReport) -> String {
    let mut lines = vec![
        "=== Analytics Pipeline Report ===".to_string(),
        format!("Received : {}", report.total_received),
        format!("Valid    : {}", report.total_valid),
        format!("Dropped  : {}", report.total_dropped),
        format!("Sessions : {}", report.unique_sessions),
        "Events by kind:".to_string(),
    ];

    let mut kinds: Vec<_> = report.counts_by_kind.iter().collect();
    kinds.sort_by(|a, b| b.1.cmp(a.1).then_with(|| a.0.to_string().cmp(&b.0.to_string())));
    for (kind, count) in kinds {
        lines.push(format!("  - {kind}: {count}"));
    }

    lines.push("Events by path:".to_string());
    let mut paths: Vec<_> = report.counts_by_path.iter().collect();
    paths.sort_by(|a, b| b.1.cmp(a.1).then_with(|| a.0.cmp(b.0)));
    for (path, count) in paths {
        lines.push(format!("  - {path}: {count}"));
    }

    lines.join("\n")
}
