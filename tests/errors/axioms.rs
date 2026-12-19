//! Errors inside an axiom, down to the JSON text.

use owl_json_codec::{ErrorCode, ReadOptions};

use crate::{check_line, support::read_with};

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
