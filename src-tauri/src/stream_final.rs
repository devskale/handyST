//! What a finalized remote stream means for the transcript — one rule for the
//! live dictation path (`actions.rs`) and the headless `--transcribe-file` run
//! (`lib.rs`).
//!
//! Only a non-empty final counts. No open stream (the connect was still in
//! flight when recording stopped), an empty final and a failed final all hand
//! the recording to the batch endpoint, which transcribes the whole capture.

use anyhow::Result;

/// The outcome of `TranscriptionManager::finalize_stream`, classified.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum StreamFinal {
    /// Usable final text from the stream.
    Text(String),
    /// Batch has to take over; the reason is for the log.
    Batch(String),
}

/// Classify a finalized stream. Both callers log [`StreamFinal::Batch`]'s
/// reason and send the recording to `TranscriptionManager::transcribe`.
pub(crate) fn stream_final_outcome(result: Result<Option<String>>) -> StreamFinal {
    match result {
        Ok(Some(text)) if !text.trim().is_empty() => StreamFinal::Text(text),
        Ok(Some(_)) => StreamFinal::Batch("stream final is empty".to_string()),
        Ok(None) => StreamFinal::Batch("no stream final (nothing was streamed)".to_string()),
        Err(e) => StreamFinal::Batch(format!("stream finalize failed: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::{stream_final_outcome, StreamFinal};
    use anyhow::{anyhow, Result};

    /// (name, what `finalize_stream` returned, the text that is usable —
    /// `None` when the batch endpoint has to take over)
    fn cases() -> Vec<(&'static str, Result<Option<String>>, Option<&'static str>)> {
        vec![
            (
                "final text",
                Ok(Some("Hallo Welt".into())),
                Some("Hallo Welt"),
            ),
            (
                "text is handed over untrimmed — post-processing owns that",
                Ok(Some("  Hallo Welt\n".into())),
                Some("  Hallo Welt\n"),
            ),
            ("whitespace only", Ok(Some(" \n\t".into())), None),
            ("empty final", Ok(Some(String::new())), None),
            ("no stream was open", Ok(None), None),
            ("finalize failed", Err(anyhow!("socket closed")), None),
        ]
    }

    #[test]
    fn only_a_non_empty_final_is_usable() {
        for (name, input, expected) in cases() {
            let usable = match stream_final_outcome(input) {
                StreamFinal::Text(text) => Some(text),
                StreamFinal::Batch(_) => None,
            };
            assert_eq!(usable.as_deref(), expected, "{name}");
        }
    }

    #[test]
    fn batch_names_the_cause() {
        let cases = [
            (Ok(Some("  ".to_string())), "stream final is empty"),
            (Ok(None), "no stream final (nothing was streamed)"),
            (
                Err(anyhow!("socket closed")),
                "stream finalize failed: socket closed",
            ),
        ];
        for (input, reason) in cases {
            assert_eq!(
                stream_final_outcome(input),
                StreamFinal::Batch(reason.to_string())
            );
        }
    }
}
