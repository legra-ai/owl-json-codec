//! The schemas, the model's catalogs and the codec name the same constructs.

use std::collections::BTreeSet;

use owl_json_codec::{Construct, ConstructFamily};
use owl_structural_model::{AxiomKind, ClassExpressionKind, DataRangeKind};
use serde_json::Value;

/// The constructs a schema defines: each definition whose name is also its
/// only required member.
fn schema_constructs(name: &str) -> BTreeSet<String> {
    let path = format!(
        "{}/schema/owl-json-{name}.schema.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(path).expect("schema");
    let schema: Value = serde_json::from_str(&text).expect("JSON");
    let definitions = schema["$defs"].as_object().expect("definitions");
    definitions
        .iter()
        .filter(|(name, body)| {
            body["required"]
                .as_array()
                .is_some_and(|required| *required == [Value::from(name.as_str())])
        })
        .map(|(name, _)| name.clone())
        .collect()
}

fn family(family: ConstructFamily) -> BTreeSet<&'static str> {
    Construct::ALL
        .into_iter()
        .filter(|construct| construct.family() == family)
        .map(Construct::name)
        .collect()
}

#[test]
fn the_schemas_define_exactly_the_constructs_of_the_codec() {
    let codec: BTreeSet<String> = Construct::ALL
        .iter()
        .map(|construct| construct.name().to_owned())
        .collect();
    assert_eq!(codec.len(), Construct::ALL.len());
    assert_eq!(schema_constructs("axiom"), codec);
    assert_eq!(schema_constructs("document"), codec);
    for construct in Construct::ALL {
        assert_eq!(Construct::from_name(construct.name()), Some(construct));
    }
}

#[test]
fn the_codec_covers_the_catalogs_of_the_structural_model() {
    let axioms: BTreeSet<&str> = AxiomKind::ALL
        .into_iter()
        .filter(|kind| *kind != AxiomKind::Declaration)
        .map(AxiomKind::functional_syntax_production)
        .collect();
    assert_eq!(AxiomKind::ALL.len(), 37);
    assert_eq!(family(ConstructFamily::Axiom), axioms);

    let classes: BTreeSet<&str> = ClassExpressionKind::ALL
        .into_iter()
        .filter(|kind| *kind != ClassExpressionKind::Named)
        .map(ClassExpressionKind::functional_syntax_production)
        .collect();
    assert_eq!(ClassExpressionKind::ALL.len(), 18);
    assert_eq!(family(ConstructFamily::ClassExpression), classes);

    let ranges: BTreeSet<&str> = DataRangeKind::ALL
        .into_iter()
        .filter(|kind| *kind != DataRangeKind::Datatype)
        .map(DataRangeKind::functional_syntax_production)
        .collect();
    assert_eq!(DataRangeKind::ALL.len(), 6);
    assert_eq!(family(ConstructFamily::DataRange), ranges);
    assert_eq!(family(ConstructFamily::Declaration).len(), 6);
}
