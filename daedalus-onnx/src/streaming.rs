use crate::session::InferenceSession;
use crate::parser::{ThinkParser, StreamSegment};
use ndarray::Array4;
use anyhow::Result;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StreamToken {
    Token(String),
    Segment(StreamSegment),
    Done,
}

pub struct TokenStreamer {
    parser: ThinkParser,
}

impl Default for TokenStreamer {
    fn default() -> Self {
        Self::new()
    }
}

impl TokenStreamer {
    pub fn new() -> Self {
        Self {
            parser: ThinkParser::new(),
        }
    }

    /// Feeds raw generated tokens or text chunks through the think parser and yields structured stream items.
    pub fn feed_chunk(&mut self, chunk: &str) -> Vec<StreamSegment> {
        self.parser.feed(chunk)
    }

    pub fn flush(&mut self) -> Vec<StreamSegment> {
        self.parser.flush()
    }

    /// Runs inference streaming step or processes input tensor and yields tokens / segments.
    pub fn stream_inference(
        &mut self,
        session: &mut InferenceSession,
        input_tensor: Array4<f32>,
    ) -> Result<Vec<StreamSegment>> {
        let output = session.run_inference(input_tensor).map_err(|e| anyhow::anyhow!("{}", e))?;
        let text = format!("{:?}", output.shape());
        let segments = self.parser.feed(&text);
        Ok(segments)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_token_streamer_basic() {
        let mut streamer = TokenStreamer::new();
        let segments = streamer.feed_chunk("<think>reasoning</think>answer");
        assert!(!segments.is_empty());
    }
}


