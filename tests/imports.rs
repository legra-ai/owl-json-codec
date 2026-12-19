//! Import entries and their locations.

mod support;

use owl_json_codec::{ImportEntry, Notice, NoticeCode};
use support::read;

const IMPORTS: &str = r#"{"owlJson":"1","prefixes":{"e":"http://e/"},"imports":["<http://e/plain>",["e:units","units.ttl","../a/units.ttl","https://e/files/units.ttl?v=1#x","file:///data/my%20units.ttl","s3://example-bucket/onto/units.ttl","C:/data/units.ttl"],["e:units","second.ttl"],"e:plain"]}
"#;

#[tokio::test]
async fn locations_are_kept_exactly_as_written() {
    let header = read(IMPORTS).await.expect("valid").header;
    let seen: Vec<(&str, Vec<&str>)> = header
        .imports()
        .iter()
        .map(|entry: &ImportEntry| {
            let locations = entry.locations().iter().map(|found| found.as_str());
            (entry.iri().as_str(), locations.collect())
        })
        .collect();
    assert_eq!(
        seen,
        [
            ("http://e/plain", vec![]),
            (
                "http://e/units",
                vec![
                    "units.ttl",
                    "../a/units.ttl",
                    "https://e/files/units.ttl?v=1#x",
                    "file:///data/my%20units.ttl",
                    "s3://example-bucket/onto/units.ttl",
                    "C:/data/units.ttl",
                ]
            ),
            ("http://e/units", vec!["second.ttl"]),
            ("http://e/plain", vec![]),
        ]
    );
}

#[tokio::test]
async fn a_converter_can_report_the_locations_it_drops() {
    let header = read(IMPORTS).await.expect("valid").header;
    let notice = Notice::locations_dropped(&header).expect("locations");
    assert_eq!(notice.code(), NoticeCode::N02);
    let Notice::LocationsDropped(imports) = &notice else {
        panic!("not a location notice: {notice}");
    };
    let counts: Vec<(&str, usize)> = imports
        .iter()
        .map(|import| (import.iri().as_str(), import.locations().len()))
        .collect();
    assert_eq!(counts, [("http://e/units", 6), ("http://e/units", 1)]);
    assert!(notice.to_string().contains("second.ttl"));

    let plain = "{\"owlJson\":\"1\",\"imports\":[\"<http://e/i>\"]}\n";
    let header = read(plain).await.expect("valid").header;
    assert_eq!(Notice::locations_dropped(&header), None);
}
