//! Splits the game's TCP byte stream into JSON messages.
//!
//! Objects arrive back to back and can be cut anywhere by TCP, so bytes are
//! buffered and parsed with serde_json's streaming deserializer. An incomplete
//! object at the end stays in the buffer for the next read.

use serde_json::Value;

use crate::protocol::{into_message, Message};

/// Start of the next object. Doesn't match inside the string-encoded `Data`
/// (its quotes are escaped); a nested object is skipped by later resyncs.
const RESYNC_MARKER: &[u8] = b"{\"";
/// Drop garbage rather than grow forever if the stream never resyncs.
const MAX_BUFFER: usize = 16 * 1024 * 1024;

#[derive(Default)]
pub struct Decoder {
    buf: Vec<u8>,
}

impl Decoder {
    pub fn new() -> Self {
        Self::default()
    }

    /// Feeds bytes in and returns every complete message found so far.
    pub fn push(&mut self, bytes: &[u8]) -> Vec<Message> {
        self.buf.extend_from_slice(bytes);
        let mut out = Vec::new();
        let mut consumed = 0;

        loop {
            let mut stream = serde_json::Deserializer::from_slice(&self.buf[consumed..]).into_iter::<Value>();
            match stream.next() {
                Some(Ok(value)) => {
                    consumed += stream.byte_offset();
                    if let Some(msg) = into_message(value) {
                        out.push(msg);
                    }
                }
                // Incomplete object: wait for more bytes.
                Some(Err(e)) if e.is_eof() => break,
                // Corrupt data: skip to the next message start.
                Some(Err(_)) => match find(&self.buf[consumed + 1..], RESYNC_MARKER) {
                    Some(i) => consumed += 1 + i,
                    None => {
                        consumed = self.buf.len();
                        break;
                    }
                },
                // Only whitespace left.
                None => {
                    consumed = self.buf.len();
                    break;
                }
            }
        }

        self.buf.drain(..consumed);
        if self.buf.len() > MAX_BUFFER {
            self.buf.clear();
        }
        out
    }
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn msg(event: &str, data: &str) -> String {
        serde_json::json!({ "Event": event, "Data": data }).to_string()
    }

    #[test]
    fn decodes_back_to_back_objects() {
        let mut d = Decoder::new();
        let input = format!("{}{}", msg("A", "{\"MatchGuid\":\"1\"}"), msg("B", "{}"));
        let out = d.push(input.as_bytes());
        assert_eq!(out.iter().map(|m| m.event.as_str()).collect::<Vec<_>>(), ["A", "B"]);
    }

    #[test]
    fn handles_objects_split_across_reads() {
        let mut d = Decoder::new();
        let input = format!("{}{}", msg("A", "{}"), msg("B", "{\"x\":\"}{\"}"));
        let bytes = input.as_bytes();
        let mut events = Vec::new();
        for chunk in bytes.chunks(7) {
            events.extend(d.push(chunk).into_iter().map(|m| m.event));
        }
        assert_eq!(events, ["A", "B"]);
    }

    #[test]
    fn resyncs_after_garbage() {
        let mut d = Decoder::new();
        let input = format!("{{\"Event\":\"A\",oops}}{}", msg("B", "{}"));
        let out = d.push(input.as_bytes());
        assert_eq!(out.iter().map(|m| m.event.as_str()).collect::<Vec<_>>(), ["B"]);
    }
}
