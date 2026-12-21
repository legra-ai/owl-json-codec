//! One generated ontology in three syntaxes.

use std::fmt::Write;

use owl_json_codec::DocumentForm;

use crate::codec::Codec;

/// The same ontology in every compared syntax. The functional text equals the
/// corpus of the `owl-functional-codec` benchmark.
pub struct Corpus {
    classes: usize,
    functional: String,
    lines: String,
    /// The line form with anonymous individuals and without declarations of
    /// individuals.
    anonymous: String,
    pretty: String,
}

impl Corpus {
    const DEFAULT_CLASSES: usize = 20_000;
    /// The size used when `cargo test --all-targets` runs the benchmark
    /// without `--bench`, as a smoke test.
    const SMOKE_CLASSES: usize = 50;
    const OBJECT_PROPERTIES: usize = 32;
    const DATA_PROPERTIES: usize = 16;

    pub fn from_env(codec: &Codec) -> Self {
        let classes = std::env::var("BENCH_CLASSES")
            .ok()
            .and_then(|value| value.parse().ok())
            .unwrap_or(if std::env::args().any(|arg| arg == "--bench") {
                Self::DEFAULT_CLASSES
            } else {
                Self::SMOKE_CLASSES
            });
        Self::generate(codec, classes)
    }

    fn generate(codec: &Codec, classes: usize) -> Self {
        let mut text = String::with_capacity(classes * 700);
        text.push_str(
            "Prefix(ex:=<http://example.org/bench#>)\n\
             Ontology(<http://example.org/bench>\n",
        );
        for property in 0..Self::OBJECT_PROPERTIES {
            writeln!(
                text,
                "Declaration(ObjectProperty(ex:p{property}))\n\
                 ObjectPropertyDomain(ex:p{property} ex:C0)"
            )
            .unwrap();
        }
        for property in 0..Self::DATA_PROPERTIES {
            writeln!(
                text,
                "Declaration(DataProperty(ex:d{property}))\n\
                 DataPropertyRange(ex:d{property} <http://www.w3.org/2001/XMLSchema#integer>)"
            )
            .unwrap();
        }
        for class in 0..classes {
            Self::class(&mut text, class, classes);
        }
        text.push_str(")\n");
        let lines = codec.convert(&text, DocumentForm::Lines);
        Self {
            classes,
            anonymous: Self::with_anonymous_individuals(&lines),
            lines,
            pretty: codec.convert(&text, DocumentForm::Pretty),
            functional: text,
        }
    }

    fn with_anonymous_individuals(lines: &str) -> String {
        lines
            .lines()
            .filter(|line| !line.contains("NamedIndividual"))
            .flat_map(|line| [line.replace("\"ex:i", "\"_:i"), "\n".to_owned()])
            .collect()
    }

    fn class(text: &mut String, class: usize, classes: usize) {
        let parent = class / 2;
        let object = class % Self::OBJECT_PROPERTIES;
        let data = class % Self::DATA_PROPERTIES;
        let filler = (class * 7 + 3) % classes;
        let sibling = (class + 1) % classes;
        writeln!(
            text,
            "Declaration(Class(ex:C{class}))\n\
             AnnotationAssertion(<http://www.w3.org/2000/01/rdf-schema#label> ex:C{class} \"Class {class}\"@en)\n\
             SubClassOf(ex:C{class} ex:C{parent})\n\
             SubClassOf(ex:C{class} ObjectSomeValuesFrom(ex:p{object} ex:C{filler}))\n\
             SubClassOf(ex:C{class} DataSomeValuesFrom(ex:d{data} <http://www.w3.org/2001/XMLSchema#integer>))\n\
             SubClassOf(ex:C{class} ObjectAllValuesFrom(ex:p{object} \
             ObjectUnionOf(ex:C{sibling} ex:C{parent})))\n\
             DisjointClasses(ex:C{class} ex:C{sibling})\n\
             Declaration(NamedIndividual(ex:i{class}))\n\
             ClassAssertion(ex:C{class} ex:i{class})\n\
             ObjectPropertyAssertion(ex:p{object} ex:i{class} ex:i{sibling})\n\
             DataPropertyAssertion(ex:d{data} ex:i{class} \"{class}\"^^<http://www.w3.org/2001/XMLSchema#integer>)"
        )
        .unwrap();
    }

    pub fn classes(&self) -> usize {
        self.classes
    }

    /// One axiom per line, after the header.
    pub fn axioms(&self) -> usize {
        self.lines.lines().count() - 1
    }

    pub fn anonymous_axioms(&self) -> usize {
        self.anonymous.lines().count() - 1
    }

    pub fn functional(&self) -> &str {
        &self.functional
    }

    pub fn lines(&self) -> &str {
        &self.lines
    }

    pub fn anonymous(&self) -> &str {
        &self.anonymous
    }

    pub fn pretty(&self) -> &str {
        &self.pretty
    }
}
