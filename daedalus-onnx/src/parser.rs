#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StreamSegment {
    Thinking(String),
    Answer(String),
}

#[derive(Debug, Default)]
pub struct ThinkParser {
    in_think: bool,
    partial_tag: String,
}

impl ThinkParser {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn feed(&mut self, chunk: &str) -> Vec<StreamSegment> {
        let mut out = Vec::new();
        let mut current = String::new();

        for ch in chunk.chars() {
            if !self.partial_tag.is_empty() || ch == '<' {
                self.partial_tag.push(ch);

                if self.partial_tag == "<think>" {
                    self.emit(&mut out, &mut current);
                    self.in_think = true;
                    self.partial_tag.clear();
                } else if self.partial_tag == "</think>" {
                    self.emit(&mut out, &mut current);
                    self.in_think = false;
                    self.partial_tag.clear();
                } else if !"<think>".starts_with(&self.partial_tag)
                    && !"</think>".starts_with(&self.partial_tag)
                {
                    if ch == '<' && self.partial_tag.len() > 1 {
                        let invalid = self.partial_tag[..self.partial_tag.len() - 1].to_string();
                        current.push_str(&invalid);
                        self.partial_tag.clear();
                        self.partial_tag.push('<');
                    } else {
                        current.push_str(&self.partial_tag);
                        self.partial_tag.clear();
                    }
                }
            } else {
                current.push(ch);
            }
        }

        self.emit(&mut out, &mut current);
        out
    }

    pub fn flush(&mut self) -> Vec<StreamSegment> {
        let mut out = Vec::new();
        if !self.partial_tag.is_empty() {
            let rem = std::mem::take(&mut self.partial_tag);
            if self.in_think {
                out.push(StreamSegment::Thinking(rem));
            } else {
                out.push(StreamSegment::Answer(rem));
            }
        }
        out
    }

    fn emit(&self, out: &mut Vec<StreamSegment>, buf: &mut String) {
        if buf.is_empty() {
            return;
        }
        let text = std::mem::take(buf);
        if self.in_think {
            out.push(StreamSegment::Thinking(text));
        } else {
            out.push(StreamSegment::Answer(text));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_char_by_char_split_tags() {
        let mut parser = ThinkParser::new();
        let input = "<think>step 1</think>final answer";
        let mut thinking = String::new();
        let mut answer = String::new();

        for ch in input.chars() {
            for seg in parser.feed(&ch.to_string()) {
                match seg {
                    StreamSegment::Thinking(t) => thinking.push_str(&t),
                    StreamSegment::Answer(a) => answer.push_str(&a),
                }
            }
        }
        for seg in parser.flush() {
            match seg {
                StreamSegment::Thinking(t) => thinking.push_str(&t),
                StreamSegment::Answer(a) => answer.push_str(&a),
            }
        }

        assert_eq!(thinking, "step 1");
        assert_eq!(answer, "final answer");
    }

    #[test]
    fn flushes_false_positive_angle_brackets() {
        let mut parser = ThinkParser::new();
        let mut answer = String::new();
        for chunk in ["2 < 3 and ", "<div", ">ok</div>"] {
            for seg in parser.feed(chunk) {
                if let StreamSegment::Answer(a) = seg {
                    answer.push_str(&a);
                }
            }
        }
        assert_eq!(answer, "2 < 3 and <div>ok</div>");
    }

    #[test]
    fn handles_plain_stream_without_tags() {
        let mut parser = ThinkParser::new();
        let segs = parser.feed("direct response");
        assert_eq!(segs, vec![StreamSegment::Answer("direct response".into())]);
    }
}
