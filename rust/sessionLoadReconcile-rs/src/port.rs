//! Rust port of `session-load-reconcile.ts` functions.
#![forbid(unsafe_code)]

/// Port of `isColdSessionLoad` (`session-load-reconcile.ts:29`).
pub fn is_cold_session_load(
    current_session_id: Option<String>,
    target_session_id: String,
) -> Result<bool, String> {
    Ok(match &current_session_id {
        None => true,
        Some(current) => current != &target_session_id,
    })
}

/// Port of `isLiveEventForSession` (`session-load-reconcile.ts:39`).
pub fn is_live_event_for_session(
    event_session_id: Option<String>,
    active_session_id: Option<String>,
) -> Result<bool, String> {
    Ok(matches!(
        (&event_session_id, &active_session_id),
        (Some(event), Some(active)) if !event.is_empty() && !active.is_empty() && event == active
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cold_and_live() {
        assert!(is_cold_session_load(None, "a".into()).unwrap());
        assert!(!is_cold_session_load(Some("a".into()), "a".into()).unwrap());
        assert!(is_live_event_for_session(Some("a".into()), Some("a".into())).unwrap());
        assert!(!is_live_event_for_session(Some("".into()), Some("".into())).unwrap());
    }
}
