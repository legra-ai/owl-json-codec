//! Helpers for the canonical form.

use std::{collections::HashMap, path::Path, sync::Arc};

use owl_json_codec::{CanonicalLimits, CanonicalWriter, Header, WriteError};
use serde_json::Value;
use sort_governor::{SortSpec, SorterConfig, SorterHandle, StaticPressure};

use super::{Document, files, read_graphs};

/// A sorter with its own scratch directory.
pub struct Sorter {
    handle: SorterHandle,
    _scratch: tempfile::TempDir,
}

impl Sorter {
    pub fn new() -> Self {
        let scratch = tempfile::tempdir().expect("scratch directory");
        let pressure = Arc::new(StaticPressure::new(256 << 20, 0));
        let config = SorterConfig::from_fd_limit(256);
        let handle = SorterHandle::spawn(config, 160, pressure, scratch.path().to_owned());
        Self {
            handle,
            _scratch: scratch,
        }
    }

    pub async fn canonical(
        &self,
        document: &Document,
        estimate: SortSpec,
    ) -> Result<String, WriteError> {
        self.limited(document, estimate, CanonicalLimits::default())
            .await
    }

    pub async fn limited(
        &self,
        document: &Document,
        estimate: SortSpec,
        limits: CanonicalLimits,
    ) -> Result<String, WriteError> {
        let writer = CanonicalWriter::new(&self.handle, &document.header, estimate).await?;
        let mut writer = writer.with_limits(limits);
        for entry in &document.entries {
            writer.push_entry(entry).await?;
        }
        Ok(String::from_utf8(writer.finish(Vec::new()).await?).expect("UTF-8"))
    }

    pub async fn writer(&self, header: &Header, estimate: SortSpec) -> CanonicalWriter {
        let writer = CanonicalWriter::new(&self.handle, header, estimate).await;
        writer.expect("a header")
    }

    pub async fn canonical_text(&self, text: &str) -> Result<String, WriteError> {
        let document = read_graphs(text).await.expect("a valid document");
        self.canonical(&document, SortSpec::new(100, 10_000)).await
    }
}

/// The documents in `examples/canonical`, with their expected canonical form.
/// An independent script wrote those.
pub fn vectors() -> Vec<(String, String)> {
    let read = |path: &Path| std::fs::read_to_string(path).expect("example");
    let vectors: Vec<(String, String)> = files("examples/canonical")
        .iter()
        .filter_map(|path| {
            let expected = path.with_extension("canonical.owjl");
            expected.exists().then(|| (read(path), read(&expected)))
        })
        .collect();
    assert_eq!(vectors.len(), 15, "test vectors");
    vectors
}

/// Give the anonymous individuals of `text` other labels. Every third seed
/// makes them long.
pub fn renamed(text: &str, seed: u64) -> String {
    fn rename(value: &mut Value, names: &mut HashMap<String, String>, seed: u64) {
        match value {
            Value::String(text) if text.starts_with("_:") => {
                let next = names.len() as u64;
                let name = names.entry(text.clone()).or_insert_with(|| {
                    // Odd, so that different numbers stay different.
                    let mixed = (next + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15 ^ (seed << 1));
                    let padding = if seed % 3 == 2 { 300 } else { 0 };
                    format!("_:{:n<padding$}{mixed}", "n")
                });
                text.clone_from(name);
            }
            Value::Array(items) => items.iter_mut().for_each(|item| rename(item, names, seed)),
            Value::Object(members) => {
                for (name, value) in members {
                    if name != "Literal" {
                        rename(value, names, seed);
                    }
                }
            }
            _ => {}
        }
    }
    let mut names = HashMap::new();
    let lines = text.lines().map(|line| {
        let mut value: Value = serde_json::from_str(line).expect("JSON");
        rename(&mut value, &mut names, seed);
        format!("{value}\n")
    });
    lines.collect()
}

/// The constructs whose arguments are one set.
const SETS: [&str; 15] = [
    "EquivalentClasses",
    "DisjointClasses",
    "ObjectIntersectionOf",
    "ObjectUnionOf",
    "ObjectOneOf",
    "EquivalentObjectProperties",
    "DisjointObjectProperties",
    "EquivalentDataProperties",
    "DisjointDataProperties",
    "SameIndividual",
    "DifferentIndividuals",
    "DataIntersectionOf",
    "DataUnionOf",
    "DataOneOf",
    "annotations",
];

/// Reverse every array that stands for a set. This works on plain JSON, so
/// that it shares no code with the writer under test.
pub fn reverse_sets(value: &mut Value) {
    match value {
        Value::Array(items) => items.iter_mut().for_each(reverse_sets),
        Value::Object(members) => {
            for (name, value) in members {
                reverse_sets(value);
                let Value::Array(items) = value else { continue };
                match name.as_str() {
                    "DisjointUnion" => items[1..].reverse(),
                    "InverseObjectProperties" => items.reverse(),
                    "HasKey" => {
                        for list in &mut items[1..] {
                            list.as_array_mut().expect("a list").reverse();
                        }
                    }
                    "DatatypeRestriction" => {
                        items[1..].reverse();
                        items[1..]
                            .as_chunks_mut::<2>()
                            .0
                            .iter_mut()
                            .for_each(|pair| pair.reverse());
                    }
                    name if SETS.contains(&name) => {
                        // A repeated element changes nothing either.
                        items.reverse();
                        items.extend(items.last().cloned());
                    }
                    _ => {}
                }
            }
        }
        _ => {}
    }
}

/// The same ontology in another order.
pub fn reordered(text: &str) -> String {
    let mut lines = text.lines();
    let header = lines.next().expect("a header");
    let mut axioms: Vec<String> = lines
        .map(|line| {
            let mut value: Value = serde_json::from_str(line).expect("JSON");
            reverse_sets(&mut value);
            value.to_string()
        })
        .collect();
    axioms.reverse();
    axioms.extend(axioms.first().cloned());
    format!("{header}\n{}\n", axioms.join("\n"))
}

/// A repeatable source of different orders.
pub struct Shuffle(u64);

impl Shuffle {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    /// SplitMix64.
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mixed = (self.0 ^ (self.0 >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        let mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        mixed ^ (mixed >> 31)
    }

    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for end in (1..items.len()).rev() {
            let other = self.next() % (end as u64 + 1);
            items.swap(end, usize::try_from(other).expect("an index"));
        }
    }

    fn sets(&mut self, value: &mut Value) {
        match value {
            Value::Array(items) => items.iter_mut().for_each(|item| self.sets(item)),
            Value::Object(members) => {
                for (name, value) in members {
                    self.sets(value);
                    if let Value::Array(items) = value
                        && SETS.contains(&name.as_str())
                    {
                        self.shuffle(items);
                    }
                }
            }
            _ => {}
        }
    }
}

/// The same ontology with other labels and in any order.
pub fn shuffled(text: &str, seed: u64) -> String {
    let mut shuffle = Shuffle::new(seed);
    let mut lines = text.lines().map(|line| {
        let mut value: Value = serde_json::from_str(line).expect("JSON");
        shuffle.sets(&mut value);
        value.to_string()
    });
    let header = lines.next().expect("a header");
    let mut lines: Vec<String> = lines.collect();
    shuffle.shuffle(&mut lines);
    lines.insert(0, header);
    renamed(&lines.join("\n"), seed)
}
