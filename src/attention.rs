//! What an agent's alert does besides its notification: one is withdrawn once
//! it is old news, and the app icon's badge counts the agents that need the
//! person or finished unseen, whatever is in front.

use crate::model::Alert;

/// Whether a posted notification is old news: the person is looking at the
/// agent, or it no longer has the status it was posted for (it went back to
/// work, was seen elsewhere, or is gone).
pub fn stale(alert: Alert, status: Option<&str>, looking: bool) -> bool {
    let posted_for = match alert {
        Alert::Blocked => "blocked",
        Alert::Done => "done",
    };
    looking || status != Some(posted_for)
}

/// The badge for a number of agents wanting attention: none at zero.
pub fn badge_label(count: usize) -> Option<String> {
    (count > 0).then(|| count.to_string())
}

/// One system notification per agent: posting again under the same id replaces it.
pub fn notification_id(address: &str) -> String {
    format!("agent:{address}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_notification_goes_once_looked_at_or_moved_on() {
        assert!(!stale(Alert::Blocked, Some("blocked"), false));
        assert!(stale(Alert::Blocked, Some("blocked"), true), "looked at, still blocked");
        assert!(stale(Alert::Blocked, Some("working"), false));
        assert!(!stale(Alert::Done, Some("done"), false));
        assert!(stale(Alert::Done, Some("idle"), false), "seen on another client");
        assert!(stale(Alert::Done, Some("blocked"), false), "a newer alert posts its own");
        assert!(stale(Alert::Done, None, false), "gone");
    }

    #[test]
    fn the_badge_counts_and_clears_at_zero() {
        assert_eq!(badge_label(0), None);
        assert_eq!(badge_label(3).as_deref(), Some("3"));
    }
}
