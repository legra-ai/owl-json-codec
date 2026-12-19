//! Errors in the header.

use crate::{check, support::read};

#[tokio::test]
async fn headers() {
    for (text, code, path) in [
        ("", "E01", "$"),
        (" \n", "E01", "$"),
        ("[]\n", "E01", "$"),
        ("\"owlJson\"\n", "E01", "$"),
        ("{}\n", "E01", "$"),
        (r#"{"axioms":[],"owlJson":"1"}"#, "E01", "$"),
        (r#"{"type":"Ontology","owlJson":"2"}"#, "E03", "$.owlJson"),
        ("<rdf:RDF/>\n", "E04", "$"),
        ("{\"owlJson\":\"1\"", "E04", "$"),
        (r#"{"owlJson":"1","owlJson":"1"}"#, "E04", "$"),
        (
            r#"{"owlJson":"1","prefixes":{"a":"http://e/","a":"http://e/"}}"#,
            "E04",
            "$.prefixes",
        ),
        (r#"{"owlJson":"1","comment":"x"}"#, "E05", "$"),
        (r#"{"owlJson":"1","graph":":g"}"#, "E20", "$"),
        (r#"{"owlJson":"1","imports":[]}"#, "E08", "$.imports"),
        (r#"{"owlJson":"1","extensions":[]}"#, "E08", "$.extensions"),
        (
            r#"{"owlJson":"1","annotations":[]}"#,
            "E08",
            "$.annotations",
        ),
        (r#"{"owlJson":"1","prefixes":[]}"#, "E08", "$.prefixes"),
        (r#"{"owlJson":"1","ontology":[]}"#, "E08", "$.ontology"),
        (r#"{"owlJson":1}"#, "E09", "$.owlJson"),
        (r#"{"owlJson":"1","ontology":null}"#, "E09", "$.ontology"),
        (
            r#"{"owlJson":"1","prefixes":{"a":"<http://e/>"}}"#,
            "E10",
            "$.prefixes.a",
        ),
        (
            r#"{"owlJson":"1","prefixes":{"a":"e/"}}"#,
            "E10",
            "$.prefixes.a",
        ),
        (
            r#"{"owlJson":"1","prefixes":{"a:":"http://e/"}}"#,
            "E11",
            "$.prefixes",
        ),
        (
            r#"{"owlJson":"1","prefixes":{"owl":"http://e/"}}"#,
            "E11",
            "$.prefixes",
        ),
        (r#"{"owlJson":"1","ontology":"a:b"}"#, "E11", "$.ontology"),
        (r#"{"owlJson":"1","version":"<http://e/v>"}"#, "E17", "$"),
        (
            r#"{"owlJson":"1","extensions":["x"]}"#,
            "E19",
            "$.extensions[0]",
        ),
        (
            r#"{"owlJson":"1","extensions":["graph","graph"]}"#,
            "E19",
            "$.extensions[1]",
        ),
        (
            r#"{"owlJson":"1","extensions":["graph"]}"#,
            "E21",
            "$.extensions",
        ),
        (r#"{"owlJson":"1","imports":[{}]}"#, "E26", "$.imports[0]"),
        (
            r#"{"owlJson":"1","imports":[["<http://e/i>",""]]}"#,
            "E26",
            "$.imports[0][1]",
        ),
        (
            r#"{"owlJson":"1","imports":[["<http://e/i>","a b"]]}"#,
            "E26",
            "$.imports[0][1]",
        ),
        (
            r#"{"owlJson":"1","imports":[["<http://e/i>","a%2"]]}"#,
            "E26",
            "$.imports[0][1]",
        ),
        (
            r#"{"owlJson":"1","imports":[["<http://e/i>","ünits.ttl"]]}"#,
            "E26",
            "$.imports[0][1]",
        ),
        (
            r#"{"owlJson":"1","imports":[["<http://e/i>",1]]}"#,
            "E09",
            "$.imports[0][1]",
        ),
        (
            r#"{"owlJson":"1","annotations":[{"Annotation":["a:b",":c"]}]}"#,
            "E11",
            "$.annotations[0].Annotation[0]",
        ),
    ] {
        check(text, code, 1, path).await;
    }
}

#[tokio::test]
async fn the_first_error_in_a_header_wins() {
    // The undeclared prefix comes first, although prefixes are read first.
    let text = r#"{"owlJson":"1","ontology":"a:b","prefixes":{"c":"e"}}"#;
    check(text, "E10", 1, "$.prefixes.c").await;
    let text = r#"{"owlJson":"1","ontology":"<e>","prefixes":{"c":"e"}}"#;
    check(text, "E10", 1, "$.ontology").await;
    let text = r#"{"owlJson":"1","ontology":"<e>","x":"y"}"#;
    check(text, "E10", 1, "$.ontology").await;
    let text = r#"{"owlJson":"1","x":"y","ontology":"<e>"}"#;
    check(text, "E05", 1, "$").await;
    // Prefixes may follow the members that use them.
    let text = "{\"ontology\":\"a:b\",\"owlJson\":\"1\",\"prefixes\":{\"a\":\"http://e/\"}}\n";
    let header = read(text).await.expect("valid").header;
    let iri = header.ontology_id().ontology_iri().expect("named");
    assert_eq!(iri.as_str(), "http://e/b");
}
