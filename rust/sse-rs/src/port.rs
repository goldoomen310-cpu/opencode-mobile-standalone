//! The Rust port of `sse.ts` (the `SSEParser` class only; the exported
//! constants stay in TS).

#![forbid(unsafe_code)]

/// Port of class `SSEParser` (`sse.ts:35`): holds the instance state.
#[derive(Default)]
pub struct SSEParser {
    buffer: String,
}

impl SSEParser {
    /// Port of `SSEParser` constructor (`sse.ts:35`).
    pub fn new() -> Result<Self, String> {
        Ok(Self {
            buffer: String::new(),
        })
    }

    /// Port of `SSEParser.push` (`sse.ts:45`).
    pub fn push(&mut self, chunk: String) -> Result<Vec<String>, String> {
        self.buffer.push_str(&chunk);
        let mut lines: Vec<&str> = self.buffer.split('\n').collect();
        let held = lines.pop().unwrap_or("");
        let mut out = Vec::new();
        for line in lines {
            if let Some(data) = line.strip_prefix("data: ")
                && !data.is_empty()
                && data != "[DONE]"
            {
                out.push(data.to_string());
            }
        }
        self.buffer = held.to_string();
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn holds_partial_line_across_chunks() {
        let mut parser = SSEParser::new().unwrap();
        assert!(parser.push("data: hel".to_string()).unwrap().is_empty());
        assert_eq!(
            parser.push("lo\n".to_string()).unwrap(),
            vec!["hello".to_string()]
        );
    }

    #[test]
    fn filters_done_and_non_data_lines() {
        let mut parser = SSEParser::default();
        assert_eq!(
            parser
                .push(": c\ndata: [DONE]\ndata: x\n".to_string())
                .unwrap(),
            vec!["x".to_string()]
        );
    }
}
