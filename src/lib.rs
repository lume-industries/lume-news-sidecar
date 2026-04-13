use serde::{Deserialize, Serialize};

mod hackernews;
mod reddit;
mod rss;

pub use hackernews::fetch_top as hn_fetch_top;
pub use reddit::fetch_new as reddit_fetch_new;
pub use rss::{default_feeds, fetch_feed, FeedState};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Headline {
    pub title: String,
    pub source: String,
    pub category: String,
    pub timestamp: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct NewsPayload {
    pub updated: String,
    pub headlines: Vec<Headline>,
}

pub fn truncate_headline(title: &str, max_chars: usize) -> String {
    let normalized = normalize_text(title);
    let count = normalized.chars().count();
    if count <= max_chars {
        return normalized;
    }

    let cutoff = max_chars.saturating_sub(3);
    let mut char_indices = normalized.char_indices().collect::<Vec<_>>();
    char_indices.push((normalized.len(), '\0'));

    let cutoff_idx = char_indices
        .get(cutoff)
        .map(|(idx, _)| *idx)
        .unwrap_or(normalized.len());
    let candidate = &normalized[..cutoff_idx];
    let trimmed = candidate.trim_end();
    let boundary = trimmed.rfind(' ').filter(|idx| *idx >= cutoff / 2);
    let prefix = boundary
        .map(|idx| trimmed[..idx].trim_end())
        .filter(|prefix| !prefix.is_empty())
        .unwrap_or(trimmed);

    let mut result = prefix.to_string();
    result.push_str("...");
    result
}

pub fn updated_label(epoch_secs: u64) -> String {
    format!("Updated {}", hhmm_from_unix(epoch_secs))
}

fn hhmm_from_unix(epoch_secs: u64) -> String {
    let seconds_today = epoch_secs % 86_400;
    let hours = seconds_today / 3_600;
    let minutes = (seconds_today / 60) % 60;
    format!("{hours:02}:{minutes:02}")
}

fn normalize_text(text: &str) -> String {
    text.replace('\n', " ")
        .replace('\r', "")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
