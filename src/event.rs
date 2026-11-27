use std::fmt;

/// Supported analytics event types.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EventKind {
    PageView,
    Click,
    Custom(String),
}

impl EventKind {
    /// Parses an event kind from a raw string.
    pub fn parse(raw: &str) -> Self {
        match raw.trim().to_lowercase().as_str() {
            "page_view" | "pageview" => Self::PageView,
            "click" => Self::Click,
            other => Self::Custom(other.to_string()),
        }
    }
}

impl fmt::Display for EventKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PageView => write!(f, "page_view"),
            Self::Click => write!(f, "click"),
            Self::Custom(name) => write!(f, "custom:{name}"),
        }
    }
}

/// Unvalidated event as received by the ingestion layer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawEvent {
    pub timestamp_ms: u64,
    pub session_id: String,
    pub kind: String,
    pub path: String,
}

/// Validated and normalized event ready for aggregation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NormalizedEvent {
    pub timestamp_ms: u64,
    pub session_id: String,
    pub kind: EventKind,
    pub path: String,
}

/// Reason a raw event was rejected during transformation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DropReason {
    EmptySessionId,
    EmptyKind,
    InvalidPath,
}

impl fmt::Display for DropReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptySessionId => write!(f, "empty session_id"),
            Self::EmptyKind => write!(f, "empty event kind"),
            Self::InvalidPath => write!(f, "invalid or empty path"),
        }
    }
}
