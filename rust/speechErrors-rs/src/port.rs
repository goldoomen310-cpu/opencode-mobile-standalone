//! Rust port of `isBenignSpeechError` (`speech-errors.ts`).
#![forbid(unsafe_code)]

/// Port of `isBenignSpeechError` (`speech-errors.ts:12`).
pub fn is_benign_speech_error(code: Option<String>) -> Result<bool, String> {
    Ok(matches!(code.as_deref(), Some("no-speech" | "aborted")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn benign_codes() {
        assert!(is_benign_speech_error(Some("no-speech".into())).unwrap());
        assert!(is_benign_speech_error(Some("aborted".into())).unwrap());
        assert!(!is_benign_speech_error(Some("network".into())).unwrap());
        assert!(!is_benign_speech_error(None).unwrap());
    }
}
