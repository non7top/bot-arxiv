//! Element-wise streaming of single-document JSON sources (RFC-0002 section 7).
//!
//! The document is never held whole: the elements of one array are handed to a
//! visitor one at a time, so memory is bounded by the largest element. Damage
//! (truncation, a syntax error, an element over the bound) ends the stream with
//! a description and keeps every element delivered before it.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::fmt;
use std::io::{self, BufRead, Read};
use std::rc::Rc;

use serde::de::{DeserializeSeed, Deserializer, IgnoredAny, MapAccess, SeqAccess, Visitor};
use serde_json::Value;

use crate::{ProviderError, ReadOnlySource};

/// Top-level scalar values kept while streaming (see `keep_keys`).
pub type JsonHeader = BTreeMap<String, Value>;

/// What the stream does after an element was delivered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Visit {
    Continue,
    /// Stop reading; the rest of the document is not examined.
    Stop,
    /// Deliver no further elements but keep reading the document (cheaply) to
    /// collect `keep_keys` values that follow the array.
    SkipRest,
}

/// What an object-form document holds under its array key.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ArrayValue {
    /// The key was not read (absent, or the stream ended before it).
    #[default]
    Absent,
    Array,
    Null,
    /// A value of another JSON type; it is skipped.
    Other,
}

/// How a streamed document ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JsonStreamEnd {
    /// Elements handed to the visitor.
    pub elements: usize,
    /// What the array key held (object form only).
    pub array_value: ArrayValue,
    /// Top-level values of `keep_keys` read before the stream ended.
    pub header: JsonHeader,
    /// Why the document could not be read to its end, if so. Contains no
    /// document content.
    pub problem: Option<String>,
}

#[derive(Default)]
struct Progress {
    delivered: Cell<u64>,
    mark: Cell<u64>,
}

/// Decodes lossily (U+FFFD for invalid UTF-8, a leading BOM dropped) and fails
/// when more than `max_element_bytes` pass without an element completing.
struct ElementBoundedReader<R: BufRead> {
    inner: R,
    decoded: Vec<u8>,
    pos: usize,
    pending: Vec<u8>,
    bom_checked: bool,
    eof: bool,
    progress: Rc<Progress>,
    max_element_bytes: u64,
}

impl<R: BufRead> ElementBoundedReader<R> {
    fn decode_pending(&mut self) {
        let raw = std::mem::take(&mut self.pending);
        let mut rest = raw.as_slice();
        while !rest.is_empty() {
            match std::str::from_utf8(rest) {
                Ok(text) => {
                    self.decoded.extend_from_slice(text.as_bytes());
                    rest = &[];
                }
                Err(error) => {
                    let (valid, tail) = rest.split_at(error.valid_up_to());
                    self.decoded.extend_from_slice(valid);
                    match error.error_len() {
                        Some(bad) => {
                            self.decoded.extend_from_slice("\u{fffd}".as_bytes());
                            rest = &tail[bad..];
                        }
                        // A character cut by the chunk end: wait for the next chunk.
                        None => {
                            rest = tail;
                            break;
                        }
                    }
                }
            }
        }
        self.pending = rest.to_vec();
    }

    fn refill(&mut self) -> io::Result<()> {
        self.decoded.clear();
        self.pos = 0;
        while self.decoded.is_empty() && !self.eof {
            let chunk = self.inner.fill_buf()?;
            if chunk.is_empty() {
                self.eof = true;
                if !self.pending.is_empty() {
                    self.pending.clear();
                    self.decoded.extend_from_slice("\u{fffd}".as_bytes());
                }
                break;
            }
            let taken = chunk.len();
            self.pending.extend_from_slice(chunk);
            self.inner.consume(taken);
            self.decode_pending();
            if !self.bom_checked && !self.decoded.is_empty() {
                self.bom_checked = true;
                if self.decoded.starts_with(&[0xEF, 0xBB, 0xBF]) {
                    self.decoded.drain(..3);
                }
            }
        }
        Ok(())
    }
}

impl<R: BufRead> Read for ElementBoundedReader<R> {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        if out.is_empty() {
            return Ok(0);
        }
        if self.pos == self.decoded.len() {
            self.refill()?;
        }
        let count = (self.decoded.len() - self.pos).min(out.len());
        out[..count].copy_from_slice(&self.decoded[self.pos..self.pos + count]);
        self.pos += count;
        let delivered = self.progress.delivered.get() + count as u64;
        self.progress.delivered.set(delivered);
        if delivered - self.progress.mark.get() > self.max_element_bytes {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!(
                    "one element is larger than {} bytes",
                    self.max_element_bytes
                ),
            ));
        }
        Ok(count)
    }
}

type VisitFn<'a> = dyn FnMut(&JsonHeader, usize, Value) -> Result<Visit, ProviderError> + 'a;

struct Stream<'a> {
    array_key: Option<&'a str>,
    keep_keys: &'a [&'a str],
    visit: &'a mut VisitFn<'a>,
    progress: Rc<Progress>,
    header: JsonHeader,
    elements: usize,
    array_value: ArrayValue,
    skipping: bool,
    stopped: bool,
    fatal: Option<ProviderError>,
}

struct Elements<'s, 'a>(&'s mut Stream<'a>);

impl Elements<'_, '_> {
    fn other<E>(self) -> Result<(), E> {
        self.0.array_value = ArrayValue::Other;
        Ok(())
    }
}

impl<'de> Visitor<'de> for Elements<'_, '_> {
    type Value = ();

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a JSON array")
    }

    fn visit_unit<E>(self) -> Result<(), E> {
        self.0.array_value = ArrayValue::Null;
        Ok(())
    }

    fn visit_bool<E>(self, _: bool) -> Result<(), E> {
        self.other()
    }

    fn visit_i64<E>(self, _: i64) -> Result<(), E> {
        self.other()
    }

    fn visit_u64<E>(self, _: u64) -> Result<(), E> {
        self.other()
    }

    fn visit_f64<E>(self, _: f64) -> Result<(), E> {
        self.other()
    }

    fn visit_str<E>(self, _: &str) -> Result<(), E> {
        self.other()
    }

    fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<(), A::Error> {
        IgnoredAny.visit_map(map)?;
        self.other()
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<(), A::Error> {
        let state = self.0;
        state.array_value = ArrayValue::Array;
        loop {
            if state.skipping {
                if seq.next_element::<IgnoredAny>()?.is_none() {
                    break;
                }
                continue;
            }
            let Some(value) = seq.next_element::<Value>()? else {
                break;
            };
            state.progress.mark.set(state.progress.delivered.get());
            let index = state.elements;
            state.elements += 1;
            match (state.visit)(&state.header, index, value) {
                Ok(Visit::Continue) => {}
                Ok(Visit::SkipRest) => state.skipping = true,
                Ok(Visit::Stop) => {
                    state.stopped = true;
                    break;
                }
                Err(error) => {
                    state.fatal = Some(error);
                    state.stopped = true;
                    break;
                }
            }
        }
        Ok(())
    }
}

impl<'de> DeserializeSeed<'de> for Elements<'_, '_> {
    type Value = ();

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<(), D::Error> {
        deserializer.deserialize_any(self)
    }
}

struct Document<'s, 'a>(&'s mut Stream<'a>);

impl<'de> Visitor<'de> for Document<'_, '_> {
    type Value = ();

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a JSON object")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<(), A::Error> {
        let state = self.0;
        while let Some(key) = map.next_key::<String>()? {
            if state.array_key == Some(key.as_str()) {
                map.next_value_seed(Elements(&mut *state))?;
                if state.stopped {
                    break;
                }
            } else if state.keep_keys.contains(&key.as_str()) {
                let value: Value = map.next_value()?;
                state.header.insert(key, value);
            } else {
                map.next_value::<IgnoredAny>()?;
            }
        }
        Ok(())
    }
}

fn describe(error: &serde_json::Error) -> String {
    use serde_json::error::Category;
    match error.classify() {
        Category::Eof => format!(
            "the document ends early (line {}, column {})",
            error.line(),
            error.column()
        ),
        Category::Syntax => format!(
            "invalid JSON at line {}, column {}",
            error.line(),
            error.column()
        ),
        Category::Data => "the document does not have the expected JSON shape".to_string(),
        Category::Io => error.to_string(),
    }
}

/// Stream the elements of a JSON array held by `source`.
///
/// With `array_key == None` the document itself is the array. With
/// `Some(key)` the document is an object and the array is its value under
/// `key`; `null` there counts as an empty array. Values of `keep_keys` at the
/// object's top level are collected into the header passed to `visit`, which
/// holds what was read before the element (all of it after the stream ends).
///
/// `max_element_bytes` bounds the bytes read without an element completing.
/// Damage ends the stream with `JsonStreamEnd::problem` set; a failing source
/// or visitor is an `Err`.
pub fn stream_json_array(
    source: &dyn ReadOnlySource,
    array_key: Option<&str>,
    keep_keys: &[&str],
    max_element_bytes: u64,
    visit: &mut VisitFn<'_>,
) -> Result<JsonStreamEnd, ProviderError> {
    let reader = source.open().map_err(crate::provider_io)?;
    let progress = Rc::new(Progress::default());
    let bounded = ElementBoundedReader {
        inner: reader,
        decoded: Vec::new(),
        pos: 0,
        pending: Vec::new(),
        bom_checked: false,
        eof: false,
        progress: Rc::clone(&progress),
        max_element_bytes,
    };
    let mut deserializer = serde_json::Deserializer::from_reader(bounded);
    let mut state = Stream {
        array_key,
        keep_keys,
        visit,
        progress,
        header: JsonHeader::new(),
        elements: 0,
        array_value: ArrayValue::Absent,
        skipping: false,
        stopped: false,
        fatal: None,
    };
    let outcome = match array_key {
        None => deserializer.deserialize_seq(Elements(&mut state)),
        Some(_) => deserializer.deserialize_map(Document(&mut state)),
    };
    if let Some(error) = state.fatal.take() {
        return Err(error);
    }
    if let Err(error) = &outcome
        && !state.stopped
        && error.is_io()
        && error.io_error_kind() != Some(io::ErrorKind::InvalidData)
    {
        return Err(ProviderError::Io(error.to_string()));
    }
    let problem = match outcome {
        Ok(()) if state.stopped => None,
        Ok(()) => deserializer.end().err().map(|error| {
            format!(
                "content after the end of the document: {}",
                describe(&error)
            )
        }),
        Err(_) if state.stopped => None,
        Err(error) => Some(describe(&error)),
    };
    Ok(JsonStreamEnd {
        elements: state.elements,
        array_value: state.array_value,
        header: state.header,
        problem,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SliceSource;

    const LIMIT: u64 = 1 << 20;

    fn collect(
        bytes: &[u8],
        array_key: Option<&str>,
        keep: &[&str],
        limit: u64,
    ) -> (Vec<Value>, JsonStreamEnd) {
        let source = SliceSource::new(bytes);
        let mut seen = Vec::new();
        let end = stream_json_array(&source, array_key, keep, limit, &mut |_, _, value| {
            seen.push(value);
            Ok(Visit::Continue)
        })
        .unwrap();
        (seen, end)
    }

    #[test]
    fn complete_array_yields_every_element_without_a_problem() {
        let (seen, end) = collect(br#"[1, {"a": 2}, "c"]"#, None, &[], LIMIT);
        assert_eq!(seen.len(), 3);
        assert_eq!(end.elements, 3);
        assert_eq!(end.problem, None);
    }

    #[test]
    fn truncated_array_keeps_complete_elements_and_names_the_problem() {
        let (seen, end) = collect(br#"[{"a": 1}, {"a": 2}, {"a": 3"#, None, &[], LIMIT);
        assert_eq!(seen.len(), 2);
        assert!(end.problem.unwrap().contains("ends early"));
    }

    #[test]
    fn syntax_error_after_elements_keeps_them() {
        let (seen, end) = collect(br#"[1, 2, oops, 4]"#, None, &[], LIMIT);
        assert_eq!(seen.len(), 2);
        assert!(end.problem.unwrap().starts_with("invalid JSON"));
    }

    #[test]
    fn array_missing_its_closing_bracket_keeps_every_element() {
        let (seen, end) = collect(br#"[1, 2]"#.strip_suffix(b"]").unwrap(), None, &[], LIMIT);
        assert_eq!(seen.len(), 2);
        assert!(end.problem.is_some());
    }

    #[test]
    fn wrong_top_level_shape_has_no_elements_and_leaks_no_content() {
        let (seen, end) = collect(br#"{"secret-token": "abc"}"#, None, &[], LIMIT);
        assert!(seen.is_empty());
        let problem = end.problem.unwrap();
        assert!(!problem.contains("secret-token"), "{problem}");
    }

    #[test]
    fn content_after_the_document_is_reported_but_elements_are_kept() {
        let (seen, end) = collect(b"[1] [2]", None, &[], LIMIT);
        assert_eq!(seen.len(), 1);
        assert!(end.problem.unwrap().contains("after the end"));
    }

    #[test]
    fn object_form_streams_the_keyed_array_and_collects_header_values() {
        let doc = br#"{"id": "s1", "skip": [1,2], "messages": [{"n": 1}, {"n": 2}], "start": "t0", "other": 7}"#;
        let source = SliceSource::new(doc);
        let mut headers_seen = Vec::new();
        let end = stream_json_array(
            &source,
            Some("messages"),
            &["id", "start"],
            LIMIT,
            &mut |header, _, _| {
                headers_seen.push(header.keys().cloned().collect::<Vec<_>>());
                Ok(Visit::Continue)
            },
        )
        .unwrap();
        assert_eq!(end.elements, 2);
        assert_eq!(end.problem, None);
        assert_eq!(headers_seen[0], vec!["id".to_string()]);
        assert_eq!(end.header.len(), 2);
        assert_eq!(end.header["start"], "t0");
    }

    #[test]
    fn skip_rest_still_collects_keys_that_follow_the_array() {
        let doc = br#"{"messages": [1, 2, 3], "start": "late"}"#;
        let source = SliceSource::new(doc);
        let end = stream_json_array(
            &source,
            Some("messages"),
            &["start"],
            LIMIT,
            &mut |_, _, _| Ok(Visit::SkipRest),
        )
        .unwrap();
        assert_eq!(end.elements, 1);
        assert_eq!(end.header["start"], "late");
        assert_eq!(end.problem, None);
    }

    #[test]
    fn stop_ends_the_stream_without_a_problem() {
        let source = SliceSource::new(br#"[1, 2, 3"#);
        let end =
            stream_json_array(&source, None, &[], LIMIT, &mut |_, _, _| Ok(Visit::Stop)).unwrap();
        assert_eq!(end.elements, 1);
        assert_eq!(end.problem, None);
    }

    #[test]
    fn non_array_values_under_the_key_are_reported_not_refused() {
        for (doc, expected) in [
            (&br#"{"messages": null}"#[..], ArrayValue::Null),
            (br#"{"messages": 7}"#, ArrayValue::Other),
            (br#"{"messages": "text"}"#, ArrayValue::Other),
            (br#"{"messages": {"a": [1]}}"#, ArrayValue::Other),
            (br#"{"messages": []}"#, ArrayValue::Array),
            (br#"{"other": 1}"#, ArrayValue::Absent),
        ] {
            let (seen, end) = collect(doc, Some("messages"), &[], LIMIT);
            assert!(seen.is_empty());
            assert_eq!(end.problem, None, "{}", String::from_utf8_lossy(doc));
            assert_eq!(
                end.array_value,
                expected,
                "{}",
                String::from_utf8_lossy(doc)
            );
        }
    }

    #[test]
    fn element_over_the_bound_ends_the_stream_but_keeps_earlier_elements() {
        let big = format!(r#"["small", "{}", "never"]"#, "x".repeat(4096));
        let (seen, end) = collect(big.as_bytes(), None, &[], 1024);
        assert_eq!(seen.len(), 1);
        assert!(end.problem.unwrap().contains("larger than 1024 bytes"));
    }

    #[test]
    fn many_small_elements_are_not_bounded_by_the_total_size() {
        let elements: Vec<String> = (0..2000).map(|i| format!(r#""{i:0>40}""#)).collect();
        let doc = format!("[{}]", elements.join(","));
        assert!(doc.len() > 4096);
        let (seen, end) = collect(doc.as_bytes(), None, &[], 4096);
        assert_eq!(seen.len(), 2000);
        assert_eq!(end.problem, None);
    }

    #[test]
    fn invalid_utf8_is_replaced_and_a_bom_is_dropped() {
        let mut doc = vec![0xEF, 0xBB, 0xBF];
        doc.extend_from_slice(br#"["a"#);
        doc.push(0xFF);
        doc.extend_from_slice(br#"b"]"#);
        let (seen, end) = collect(&doc, None, &[], LIMIT);
        assert_eq!(seen, vec![Value::String("a\u{fffd}b".into())]);
        assert_eq!(end.problem, None);
    }

    #[test]
    fn a_character_split_across_reads_decodes_intact() {
        struct OneByte<'a>(&'a [u8]);
        impl Read for OneByte<'_> {
            fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
                let Some((first, rest)) = self.0.split_first() else {
                    return Ok(0);
                };
                out[0] = *first;
                self.0 = rest;
                Ok(1)
            }
        }
        let text = "[\"h\u{e9}llo \u{1f600}\"]";
        let progress = Rc::new(Progress::default());
        let reader = ElementBoundedReader {
            inner: io::BufReader::with_capacity(1, OneByte(text.as_bytes())),
            decoded: Vec::new(),
            pos: 0,
            pending: Vec::new(),
            bom_checked: false,
            eof: false,
            progress,
            max_element_bytes: LIMIT,
        };
        let value: Value = serde_json::from_reader(reader).unwrap();
        assert_eq!(value, serde_json::json!(["h\u{e9}llo \u{1f600}"]));
    }

    #[test]
    fn visitor_error_is_returned_not_reported_as_a_problem() {
        let source = SliceSource::new(b"[1, 2]");
        let error = stream_json_array(&source, None, &[], LIMIT, &mut |_, _, _| {
            Err(ProviderError::StructuralFatal("sink refused".into()))
        })
        .unwrap_err();
        assert!(matches!(error, ProviderError::StructuralFatal(_)));
    }
}
