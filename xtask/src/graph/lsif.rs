//! Read the LSIF dump of `rust-analyzer`.
//!
//! LSIF is a graph in JSON lines. Each `range` vertex is one identifier in
//! one document. A range points through `next` edges to a result set, and the
//! result set points to a `definitionResult`, whose `item` edge lists the
//! range of the definition. This module follows these links and keeps only
//! the answer: for each range, the range of its definition.

use std::collections::{HashMap, HashSet};

use super::json::{self, Value};

/// A position in a document. `col` counts UTF-16 units, as LSIF does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pos {
    /// Line, from 0.
    pub line: u32,
    /// Column in UTF-16 units, from 0.
    pub col: u32,
}

/// One identifier in one document, with the range of its definition.
#[derive(Clone, Debug)]
pub struct RangeRef {
    /// Index into [`Index::docs`].
    pub doc: usize,
    /// First position of the identifier.
    pub start: Pos,
    /// Index into [`Index::ranges`] of the definition, if the project has one.
    /// A definition points to itself.
    pub def: Option<usize>,
}

/// The resolved LSIF data.
#[derive(Debug, Default)]
pub struct Index {
    /// The file path of each document.
    pub docs: Vec<String>,
    /// All ranges, grouped by document in dump order.
    pub ranges: Vec<RangeRef>,
}

/// Labels of vertices and edges that the task never reads. A line that has
/// one of these is skipped before it is parsed. The dump is 40 MB, and most
/// of it is hover text.
const SKIPPED: [&str; 5] = [
    "\"label\":\"hoverResult\"",
    "\"label\":\"foldingRangeResult\"",
    "\"label\":\"moniker\"",
    "\"label\":\"packageInformation\"",
    "\"label\":\"referenceResult\"",
];

/// Raw links of the dump, before they are resolved.
#[derive(Default)]
struct Raw {
    docs: Vec<(u64, String)>,
    ranges: HashMap<u64, Pos>,
    next: HashMap<u64, u64>,
    definition_edge: HashMap<u64, u64>,
    definition_results: HashSet<u64>,
    definitions: HashMap<u64, u64>,
    contains: Vec<(u64, Vec<u64>)>,
}

/// Parse and resolve a dump.
pub fn load(text: &str) -> Result<Index, String> {
    let mut raw = Raw::default();
    for line in text.lines() {
        if line.is_empty() || SKIPPED.iter().any(|label| line.contains(label)) {
            continue;
        }
        let value = json::parse(line)?;
        raw.add(&value);
    }
    Ok(raw.resolve())
}

impl Raw {
    fn add(&mut self, value: &Value) {
        let Some(id) = value.get("id").and_then(Value::as_u64) else {
            return;
        };
        let label = value.get("label").and_then(Value::as_str).unwrap_or("");
        let is_vertex = value.get("type").and_then(Value::as_str) == Some("vertex");
        if is_vertex {
            self.add_vertex(id, label, value);
        } else {
            self.add_edge(label, value);
        }
    }

    fn add_vertex(&mut self, id: u64, label: &str, value: &Value) {
        match label {
            "document" => {
                let uri = value.get("uri").and_then(Value::as_str).unwrap_or("");
                self.docs.push((id, uri_to_path(uri)));
            }
            "range" => {
                if let Some(start) = pos(value.get("start")) {
                    self.ranges.insert(id, start);
                }
            }
            "definitionResult" => {
                self.definition_results.insert(id);
            }
            _ => {}
        }
    }

    fn add_edge(&mut self, label: &str, value: &Value) {
        let out = value.get("outV").and_then(Value::as_u64);
        let single = value.get("inV").and_then(Value::as_u64);
        let many: Vec<u64> = value
            .get("inVs")
            .and_then(Value::as_array)
            .map(|items| items.iter().filter_map(Value::as_u64).collect())
            .unwrap_or_default();
        let Some(out) = out else {
            return;
        };
        match (label, single) {
            ("next", Some(to)) => {
                self.next.insert(out, to);
            }
            ("textDocument/definition", Some(to)) => {
                self.definition_edge.insert(out, to);
            }
            ("item", _) if self.definition_results.contains(&out) => {
                if let Some(first) = many.first() {
                    self.definitions.entry(out).or_insert(*first);
                }
            }
            ("contains", _) => self.contains.push((out, many)),
            _ => {}
        }
    }

    /// The range id of the definition of `range`, through the `next` chain.
    fn definition_of(&self, range: u64) -> Option<u64> {
        let mut current = range;
        for _ in 0..8 {
            if let Some(result) = self.definition_edge.get(&current) {
                return self.definitions.get(result).copied();
            }
            current = *self.next.get(&current)?;
        }
        None
    }

    fn resolve(&self) -> Index {
        let doc_index: HashMap<u64, usize> = self
            .docs
            .iter()
            .enumerate()
            .map(|(i, (id, _))| (*id, i))
            .collect();
        let mut index = Index {
            docs: self.docs.iter().map(|(_, path)| path.clone()).collect(),
            ranges: Vec::new(),
        };
        let mut range_index: HashMap<u64, usize> = HashMap::new();
        let mut pending: Vec<Option<u64>> = Vec::new();
        for (doc_id, range_ids) in &self.contains {
            let Some(doc) = doc_index.get(doc_id) else {
                continue;
            };
            for id in range_ids {
                let Some(start) = self.ranges.get(id) else {
                    continue;
                };
                range_index.insert(*id, index.ranges.len());
                pending.push(self.definition_of(*id));
                index.ranges.push(RangeRef {
                    doc: *doc,
                    start: *start,
                    def: None,
                });
            }
        }
        for (range, def_id) in index.ranges.iter_mut().zip(pending) {
            range.def = def_id.and_then(|id| range_index.get(&id).copied());
        }
        index
    }
}

fn pos(value: Option<&Value>) -> Option<Pos> {
    let value = value?;
    let line = u32::try_from(value.get("line")?.as_u64()?).ok()?;
    let col = u32::try_from(value.get("character")?.as_u64()?).ok()?;
    Some(Pos { line, col })
}

/// The path part of a `file://` URI, with `%XX` escapes decoded.
fn uri_to_path(uri: &str) -> String {
    let path = uri.strip_prefix("file://").unwrap_or(uri);
    let bytes = path.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = path
            .get(i + 1..i + 3)
            .and_then(|h| u8::from_str_radix(h, 16).ok());
        match (bytes[i], hex) {
            (b'%', Some(byte)) => {
                out.push(byte);
                i += 3;
            }
            (byte, _) => {
                out.push(byte);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two documents. The range 12 in `b.rs` uses the definition 5 in `a.rs`.
    const DUMP: &str = r#"
{"id":1,"type":"vertex","label":"document","uri":"file:///p/a%20x.rs","languageId":"rust"}
{"id":2,"type":"vertex","label":"document","uri":"file:///p/b.rs","languageId":"rust"}
{"id":5,"type":"vertex","label":"range","start":{"line":1,"character":3},"end":{"line":1,"character":6}}
{"id":6,"type":"vertex","label":"resultSet"}
{"id":7,"type":"vertex","label":"definitionResult"}
{"id":8,"type":"vertex","label":"hoverResult","result":{"contents":"x"}}
{"id":12,"type":"vertex","label":"range","start":{"line":4,"character":0},"end":{"line":4,"character":3}}
{"id":20,"type":"edge","label":"next","outV":5,"inV":6}
{"id":21,"type":"edge","label":"next","outV":12,"inV":6}
{"id":22,"type":"edge","label":"textDocument/definition","outV":6,"inV":7}
{"id":23,"type":"edge","label":"item","outV":7,"inVs":[5],"document":1}
{"id":24,"type":"edge","label":"contains","outV":1,"inVs":[5]}
{"id":25,"type":"edge","label":"contains","outV":2,"inVs":[12]}
"#;

    #[test]
    fn resolves_a_reference_to_its_definition() {
        let index = load(DUMP).expect("valid dump");
        assert_eq!(index.docs, vec!["/p/a x.rs", "/p/b.rs"]);
        assert_eq!(index.ranges.len(), 2);
        assert_eq!(index.ranges[1].doc, 1);
        assert_eq!(index.ranges[1].def, Some(0));
        assert_eq!(index.ranges[0].def, Some(0));
        assert_eq!(index.ranges[0].start, Pos { line: 1, col: 3 });
    }

    #[test]
    fn a_range_without_a_definition_has_none() {
        let dump = r#"
{"id":1,"type":"vertex","label":"document","uri":"file:///p/a.rs"}
{"id":5,"type":"vertex","label":"range","start":{"line":0,"character":0},"end":{"line":0,"character":1}}
{"id":24,"type":"edge","label":"contains","outV":1,"inVs":[5]}
"#;
        let index = load(dump).expect("valid dump");
        assert_eq!(index.ranges[0].def, None);
    }
}
