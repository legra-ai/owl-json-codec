//! The order of errors in a header, and values of the wrong JSON type.

use crate::{check, check_line, support::read};

#[tokio::test]
async fn header_errors_have_an_order() {
    for (text, code, path) in [
        ("1\n", "E01", "$"),
        // Broken JSON hides whether `owlJson` follows.
        (r#"{"ontology":null,"owlJson":"2"}"#, "E09", "$.ontology"),
        (r#"{"x":null,"owlJson":"2"}"#, "E05", "$"),
        (r#"{"ontology":"<e>" "owlJson":"1"}"#, "E04", "$"),
        (r#"{"ontology":"<e>"}"#, "E01", "$"),
        (r#"{"x":"y"}"#, "E01", "$"),
        // The version decides before everything else.
        (
            r#"{"ontology":"<e>","owlJson":"2","x":null}"#,
            "E03",
            "$.owlJson",
        ),
        (r#"{"owlJson":"2","owlJson":"1"}"#, "E03", "$.owlJson"),
        (
            r#"{"version":"<http://e/v>","owlJson":"1","x":"y"}"#,
            "E05",
            "$",
        ),
        (
            "{\"owlJson\":\"1\",\n\"version\":\"<http://e/v>\"}\n",
            "E17",
            "$",
        ),
    ] {
        check(text, code, if code == "E17" { 2 } else { 1 }, path).await;
    }
    check(
        "{\"owlJson\":\"1\",\n\"extensions\":[\"graph\"]}\n",
        "E15",
        1,
        "$",
    )
    .await;
}

#[tokio::test]
async fn values_of_the_wrong_type() {
    for (text, code, path) in [
        (r#"{"owlJson":"1","imports":"x"}"#, "E08", "$.imports"),
        (
            r#"{"owlJson":"1","annotations":{}}"#,
            "E08",
            "$.annotations",
        ),
        (
            r#"{"owlJson":"1","extensions":[[]]}"#,
            "E08",
            "$.extensions[0]",
        ),
        (r#"{"owlJson":"1","ontology":{}}"#, "E07", "$.ontology"),
        (r#"{"owlJson":"1","prefixes":"x"}"#, "E08", "$.prefixes"),
        (
            r#"{"owlJson":"1","imports":[["<http://e/i>",[]]]}"#,
            "E26",
            "$.imports[0][1]",
        ),
        (
            r#"{"owlJson":"1","imports":[[{},"a"]]}"#,
            "E26",
            "$.imports[0][0]",
        ),
    ] {
        check(text, code, 1, path).await;
    }
    for (line, code, path) in [
        (
            r#"{"DataPropertyAssertion":[":p",":a",{"Literal":[$[]]}]}"#,
            "E08",
            "$.DataPropertyAssertion[2].Literal[0]",
        ),
        (
            r#"{"DataPropertyAssertion":[":p",":a",{"Literal":[{$"Class":":A"}]}]}"#,
            "E06",
            "$.DataPropertyAssertion[2].Literal[0]",
        ),
        (r#"{"Class":{$}}"#, "E07", "$.Class"),
        (
            r#"{"SubClassOf":[":A",{"ObjectMinCardinality":[$1,":p"]}]}"#,
            "E13",
            "$.SubClassOf[1].ObjectMinCardinality[0]",
        ),
        (
            r#"{"SubClassOf":[":A",{"ObjectMinCardinality":[$[],":p"]}]}"#,
            "E08",
            "$.SubClassOf[1].ObjectMinCardinality[0]",
        ),
        (r#"{"SubClassOf":${}}"#, "E08", "$.SubClassOf"),
    ] {
        check_line(line, code, path).await;
    }
}

#[tokio::test]
async fn whitespace_around_lines_and_a_pretty_document_on_one_line() {
    let lines = " \t{ \"owlJson\" : \"1\" } \n\t{\"Class\": \"owl:Thing\"}\t \n";
    assert_eq!(read(lines).await.expect("valid").entries.len(), 1);
    let pretty = "{\"owlJson\":\"1\",\"axioms\":[{\"Class\":\"owl:Thing\"}]}";
    assert_eq!(read(pretty).await.expect("valid").entries.len(), 1);
}
