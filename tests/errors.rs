//! Every error code, with its position and JSON path.

mod support;

use owl_json_codec::{DocumentForm, ErrorCode, ReadError, ReadOptions};
use support::{read, read_with};

/// A header line, then `line` as line 2.
fn after_header(line: &str) -> String {
    format!("{{\"owlJson\":\"1\",\"prefixes\":{{\"\":\"http://e/\"}}}}\n{line}\n")
}

async fn check(text: &str, code: &str, line: u64, path: &str) {
    let error = read(text).await.expect_err(text);
    let found = error.document().expect("a document error");
    assert_eq!(found.code().as_str(), code, "{text}\n{error}");
    assert_eq!(found.path().to_string(), path, "{text}\n{error}");
    let position = found.position();
    assert_eq!(
        position.line().map(u64::from),
        Some(line),
        "{text}\n{error}"
    );
}

/// Check an axiom line. `$` marks the byte the error must point at.
async fn check_line(marked: &str, code: &str, path: &str) {
    let at = marked.find('$').expect("a marked byte");
    let line = marked.replacen('$', "", 1);
    let text = after_header(&line);
    check(&text, code, 2, path).await;
    let error = read(&text).await.expect_err(&text);
    let offset = error
        .document()
        .expect("document error")
        .position()
        .offset();
    let start = text.find('\n').expect("header line") + 1;
    assert_eq!(offset, (start + at) as u64, "{marked}\n{error}");
}

#[tokio::test]
async fn construct_objects() {
    for (line, code, path) in [
        (r#"{"SubClassOf":[":A",":B"],$"x":":C"}"#, "E05", "$"),
        (
            r#"{"SubClassOf":[":A",{"ObjectHasSelf":":p",$"annotations":[]}]}"#,
            "E05",
            "$.SubClassOf[1]",
        ),
        (
            r#"{"DataPropertyAssertion":[":p",":a",{"Literal":["x"],$"annotations":[]}]}"#,
            "E05",
            "$.DataPropertyAssertion[2]",
        ),
        (
            r#"{"DataPropertyAssertion":[":p",":a",{"Literal":["x"],$"graph":":g"}]}"#,
            "E05",
            "$.DataPropertyAssertion[2]",
        ),
        (r#"{$"ObjectHasSelf":":p"}"#, "E06", "$"),
        (r#"{$"Literal":["x"]}"#, "E06", "$"),
        (
            r#"{"SubClassOf":[":A",{$"DataOneOf":[{"Literal":["x"]}]}]}"#,
            "E06",
            "$.SubClassOf[1]",
        ),
        (
            r#"{"SubClassOf":[{$"ObjectPropertyChain":[":p",":q"]},":B"]}"#,
            "E06",
            "$.SubClassOf[0]",
        ),
        (r#"{"Class":{$"ObjectInverseOf":":p"}}"#, "E06", "$.Class"),
        (
            r#"{"DataPropertyAssertion":[":p",":a",$":b"]}"#,
            "E06",
            "$.DataPropertyAssertion[2]",
        ),
        (
            r#"{"Class":":A","annotations":[$":b"]}"#,
            "E06",
            "$.annotations[0]",
        ),
        (r#"{$}"#, "E07", "$"),
        (r#"{$"graph":":g","Class":":A"}"#, "E07", "$"),
        (r#"{"SubClassOf":[{$},":B"]}"#, "E07", "$.SubClassOf[0]"),
        (r#"{"Class":":A",$"Datatype":":A"}"#, "E18", "$"),
        (r#"{"Class":":A",$"Class":":A"}"#, "E04", "$"),
        (r#"{"Class":":A",$"graph":":g"}"#, "E20", "$"),
        (
            r#"{"SubClassOf":[":A",{"ObjectHasSelf":":p",$"graph":":g"}]}"#,
            "E20",
            "$.SubClassOf[1]",
        ),
        (
            r#"{"Class":":A","annotations":[{"Annotation":[":p",":b"],$"graph":":g"}]}"#,
            "E20",
            "$.annotations[0]",
        ),
    ] {
        check_line(line, code, path).await;
    }
}

#[tokio::test]
async fn arguments() {
    for (line, code, path) in [
        (r#"{"SubClassOf":[":A"$]}"#, "E08", "$.SubClassOf"),
        (
            r#"{"SubClassOf":[":A",":B",$":C"]}"#,
            "E08",
            "$.SubClassOf[2]",
        ),
        (r#"{"SubClassOf":$":A"}"#, "E08", "$.SubClassOf"),
        (r#"{"SubClassOf":[$[":A"],":B"]}"#, "E08", "$.SubClassOf[0]"),
        (
            r#"{"DisjointUnion":[":A",":B"$]}"#,
            "E08",
            "$.DisjointUnion",
        ),
        (r#"{"HasKey":[":A",[":p"]$]}"#, "E08", "$.HasKey"),
        (r#"{"HasKey":[":A",$":p",[]]}"#, "E08", "$.HasKey[1]"),
        (
            r#"{"Class":":A","annotations":[$]}"#,
            "E08",
            "$.annotations",
        ),
        (
            r#"{"DatatypeDefinition":[":d",{"DatatypeRestriction":[":t"$]}]}"#,
            "E08",
            "$.DatatypeDefinition[1].DatatypeRestriction",
        ),
        (
            r#"{"DatatypeDefinition":[":d",{"DatatypeRestriction":[":t",":f",$":g"]}]}"#,
            "E08",
            "$.DatatypeDefinition[1].DatatypeRestriction[2]",
        ),
        (
            r#"{"SubClassOf":[":A",{"DataSomeValuesFrom":[":p"$]}]}"#,
            "E08",
            "$.SubClassOf[1].DataSomeValuesFrom",
        ),
        (
            r#"{"DataPropertyAssertion":[":p",":a",{"Literal":["a","@en","ltr",$"x"]}]}"#,
            "E08",
            "$.DataPropertyAssertion[2].Literal[3]",
        ),
        (r#"{"Class":$null}"#, "E09", "$.Class"),
        (r#"{"Class":$true}"#, "E09", "$.Class"),
        (r#"{"SubClassOf":[":A",$-1.5e3]}"#, "E09", "$.SubClassOf[1]"),
        (
            r#"{"SubClassOf":[":A",{"ObjectMinCardinality":[$null,":p"]}]}"#,
            "E09",
            "$.SubClassOf[1].ObjectMinCardinality[0]",
        ),
        (
            r#"{"SubClassOf":[":A",{"ObjectMinCardinality":[$"01",":p"]}]}"#,
            "E13",
            "$.SubClassOf[1].ObjectMinCardinality[0]",
        ),
        (
            r#"{"SubClassOf":[":A",{"DataMaxCardinality":[$"",":p"]}]}"#,
            "E13",
            "$.SubClassOf[1].DataMaxCardinality[0]",
        ),
        (
            r#"{"SubClassOf":[":A",{"DataMaxCardinality":[$"٣",":p"]}]}"#,
            "E13",
            "$.SubClassOf[1].DataMaxCardinality[0]",
        ),
        (
            r#"{"SubClassOf":[":A",{"DataAllValuesFrom":[{$"DataComplementOf":":d"},":p"]}]}"#,
            "E06",
            "$.SubClassOf[1].DataAllValuesFrom[0]",
        ),
        (
            r#"{"SubClassOf":[":A",{"DataAllValuesFrom":[":p",{$"DataComplementOf":":d"},":q"]}]}"#,
            "E06",
            "$.SubClassOf[1].DataAllValuesFrom[1]",
        ),
        (
            r#"{"SubClassOf":[":A",{"DataAllValuesFrom":[":p",":q",{"DataComplementOf":{$"DatatypeRestriction":[":t",":f",{"Literal":["1"]}]}}]}]}"#,
            "E25",
            "$.SubClassOf[1].DataAllValuesFrom[2].DataComplementOf",
        ),
    ] {
        check_line(line, code, path).await;
    }
}

#[tokio::test]
async fn terms() {
    for (line, code, path) in [
        (r#"{"Class":$"A"}"#, "E10", "$.Class"),
        (r#"{"Class":$""}"#, "E10", "$.Class"),
        (r#"{"Class":$":"}"#, "E10", "$.Class"),
        (r#"{"Class":$":a b"}"#, "E10", "$.Class"),
        (r#"{"Class":$"<a>"}"#, "E10", "$.Class"),
        (r#"{"Class":$"<http://e/A"}"#, "E10", "$.Class"),
        (r#"{"Class":$"_:a"}"#, "E10", "$.Class"),
        (r#"{"Class":$"9x:a"}"#, "E10", "$.Class"),
        (r#"{"Class":$"http:x"}"#, "E11", "$.Class"),
        (
            r#"{"ClassAssertion":[":A",$"_:"]}"#,
            "E14",
            "$.ClassAssertion[1]",
        ),
        (
            r#"{"ClassAssertion":[":A",$"_:a b"]}"#,
            "E14",
            "$.ClassAssertion[1]",
        ),
        (
            r#"{"DataPropertyAssertion":[":p",":a",{"Literal":["a",$"@en-"]}]}"#,
            "E12",
            "$.DataPropertyAssertion[2].Literal[1]",
        ),
        (
            r#"{"DataPropertyAssertion":[":p",":a",{"Literal":["a",$"rdf:dirLangString"]}]}"#,
            "E12",
            "$.DataPropertyAssertion[2].Literal[1]",
        ),
        (
            r#"{"DataPropertyAssertion":[":p",":a",{"Literal":["a",":d",$"ltr"]}]}"#,
            "E12",
            "$.DataPropertyAssertion[2].Literal[2]",
        ),
        (
            r#"{"DataPropertyAssertion":[":p",":a",{"Literal":["a","@en",$"LTR"]}]}"#,
            "E12",
            "$.DataPropertyAssertion[2].Literal[2]",
        ),
    ] {
        check_line(line, code, path).await;
    }
}

#[tokio::test]
async fn json_syntax_and_encoding() {
    for (line, code, path) in [
        (r#"{"Class":":A"$"#, "E04", "$"),
        (r#"{"Class" $":A"}"#, "E04", "$"),
        (r#"{"Class":$nul}"#, "E04", "$.Class"),
        (r#"{"Class":$-x}"#, "E04", "$.Class"),
        (r#"{"SubClassOf":[":A",":B",$]}"#, "E04", "$.SubClassOf"),
        (r#"{"SubClassOf":[":A"$":B"]}"#, "E04", "$.SubClassOf"),
        (r#"{"Class":":A",$}"#, "E04", "$"),
        (r#"{"Class":":A"}$]"#, "E04", "$"),
        (r#"{"Class":":$\x41"}"#, "E04", "$.Class"),
        ("{\"Class\":\":A$\t\"}", "E04", "$.Class"),
        (r#"{"Class":":$\ud800"}"#, "E02", "$.Class"),
        (r#"{"Class":":$\udc00"}"#, "E02", "$.Class"),
        (r#"{"Class":":$\ud800\u0041"}"#, "E02", "$.Class"),
        ("{\"Class\":\":A\"}$\r", "E02", "$"),
        ("{\"Class\":$\r\":A\"}", "E02", "$.Class"),
    ] {
        check_line(line, code, path).await;
    }
    let header = b"{\"owlJson\":\"1\"}\n".to_vec();
    for (bytes, offset) in [
        (
            [header.clone(), b"{\"Class\":\"\xff\"}\n".to_vec()].concat(),
            26,
        ),
        ([header.clone(), b"{\"Class\":\"\xc3".to_vec()].concat(), 26),
        (b"\xEF\xBB\xBF{\"owlJson\":\"1\"}\n".to_vec(), 0),
        (b"{\"owlJson\":\"1\"}\r\n".to_vec(), 15),
        (b"{\"owlJson\":\"1\"}".to_vec(), 15),
        (
            [header.clone(), b"{\"Class\":\"owl:Thing\"}".to_vec()].concat(),
            37,
        ),
    ] {
        let error = read_with(&bytes, ReadOptions::default())
            .await
            .expect_err("E02");
        assert_eq!(error.code(), Some(ErrorCode::E02), "{error}");
        let found = error.document().expect("document error");
        assert_eq!(found.position().offset(), offset, "{error}");
    }
}

#[tokio::test]
async fn lines() {
    for (line, path) in [
        ("$", "$"),
        ("$ \t", "$"),
        (r#"$["Class"]"#, "$"),
        (r#"$"Class""#, "$"),
        (r#"{$"owlJson":"1"}"#, "$"),
        (r#"{"Class":":A"} ${"Class":":B"}"#, "$"),
    ] {
        check_line(line, "E15", path).await;
    }
    check("{\"owlJson\":\"1\"} {}\n", "E15", 1, "$").await;
    check("\n{\"owlJson\":\"1\"}\n", "E15", 1, "$").await;
    check("{\"owlJson\":\n\"1\"}\n", "E15", 1, "$").await;
}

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

#[tokio::test]
async fn pretty_documents() {
    for (text, code, path) in [
        (r#"{"owlJson":"1","axioms":[$null]}"#, "E09", "$.axioms[0]"),
        (r#"{"owlJson":"1","axioms":[$"x"]}"#, "E06", "$.axioms[0]"),
        (r#"{"owlJson":"1","axioms":[$[]]}"#, "E08", "$.axioms[0]"),
        (r#"{"owlJson":"1","axioms":${}}"#, "E08", "$.axioms"),
        (r#"{"owlJson":"1","axioms":$1}"#, "E09", "$.axioms"),
        (
            r#"{"owlJson":"1","axioms":[{"Class":"owl:Thing"},$]}"#,
            "E04",
            "$.axioms[1]",
        ),
        (r#"{"owlJson":"1","axioms":[$,]}"#, "E04", "$.axioms[0]"),
        (
            r#"{"owlJson":"1","axioms":[{"Class":"owl:Thing"},{"Class":$"x"}]}"#,
            "E10",
            "$.axioms[1].Class",
        ),
        (
            r#"{"owlJson":"1","axioms":[{"Class":"owl:Thing"}${"Class":"owl:Thing"}]}"#,
            "E04",
            "$",
        ),
        (
            r#"{"owlJson":"1","axioms":[{$"owlJson":"1"}]}"#,
            "E06",
            "$.axioms[0]",
        ),
        (r#"{"owlJson":"1","axioms":[]$"#, "E04", "$"),
        (
            r#"{"owlJson":"1","axioms":[]$,"version":"a:b"}"#,
            "E16",
            "$",
        ),
        (r#"{"owlJson":"1","axioms":[]} ${}"#, "E16", "$"),
        ("{\"owlJson\":\"1\",$\r\"axioms\":[]}", "E02", "$"),
        ("{\"owlJson\":\"1\",\"axioms\":[$\r]}", "E02", "$"),
        (r#"{"owlJson":"1"$"axioms":[]}"#, "E04", "$"),
    ] {
        let at = text.find('$').expect("a marked byte") as u64;
        let text = text.replacen('$', "", 1);
        let error = read(&text).await.expect_err(&text);
        let found = error.document().expect("document error");
        assert_eq!(found.code().as_str(), code, "{text}\n{error}");
        assert_eq!(found.path().to_string(), path, "{text}\n{error}");
        assert_eq!(found.position().offset(), at, "{text}\n{error}");
    }
    let empty = "{\"owlJson\" : \"1\",\n \"\\u0061xioms\" : [ ] } \n\n";
    assert!(read(empty).await.expect("valid").entries.is_empty());
}

#[tokio::test]
async fn a_stated_form_must_match() {
    let lines = ReadOptions::default().with_form(DocumentForm::Lines);
    let pretty = ReadOptions::default().with_form(DocumentForm::Pretty);
    let line_document = b"{\"owlJson\":\"1\"}\n";
    let pretty_document = b"{\"owlJson\":\"1\",\"axioms\":[]}\n";
    read_with(line_document, lines).await.expect("line form");
    read_with(pretty_document, pretty)
        .await
        .expect("pretty form");
    let error = read_with(pretty_document, lines).await.expect_err("E15");
    assert_eq!(error.code(), Some(ErrorCode::E15));
    let error = read_with(line_document, pretty).await.expect_err("E16");
    assert_eq!(error.code(), Some(ErrorCode::E16));
}

#[tokio::test]
async fn a_reader_stops_at_the_first_error() {
    let text = after_header("{\"Class\":\"x\"}\n{\"Class\":\":A\"}");
    let mut reader = owl_json_codec::OwlJsonReader::new(
        text.as_bytes(),
        support::scope(),
        ReadOptions::default(),
    );
    assert!(matches!(
        reader.next_axiom().await,
        Err(ReadError::Document(_))
    ));
    assert!(matches!(reader.next_axiom().await, Err(ReadError::Stopped)));
}
