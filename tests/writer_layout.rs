//! What a caller can choose about the text, and that it changes no value.

mod support;

use std::num::NonZeroUsize;

use owl_json_codec::{DocumentForm, OwlJsonWriter};
use support::{Document, files, read_graphs, write};

const FORMS: [DocumentForm; 2] = [DocumentForm::Lines, DocumentForm::Pretty];

/// Names, prefixes, texts and addresses with all kinds of characters.
const CHARACTERS: &str = "{\"owlJson\":\"1\",\"prefixes\":{\"\":\"http://e/\",\"é\":\"http://e/é#\"},\
    \"ontology\":\"<http://e/shop>\",\"version\":\":v1\",\
    \"imports\":[\":pots\",[\":cups\",\"cups.ofn\"]],\
    \"annotations\":[{\"Annotation\":[\"rdfs:seeAlso\",\":shop\"]}]}\n\
    {\"Class\":\"é:Thé\"}\n\
    {\"Class\":\"<urn:x:a\u{200B}b>\"}\n\
    {\"AnnotationAssertion\":[\"rdfs:label\",\"é:Thé\",{\"Literal\":[\"a\u{200B}\\u200b\\\\\\\"\\n\\u0001\\u007f😀~ \",\"@en\"]}]}\n";

async fn written(
    document: &Document,
    form: DocumentForm,
    choose: impl FnOnce(OwlJsonWriter<Vec<u8>>) -> OwlJsonWriter<Vec<u8>>,
) -> String {
    let mut writer = choose(OwlJsonWriter::new(Vec::new(), form));
    writer.write_header(&document.header).await.expect("header");
    for entry in &document.entries {
        writer.write_entry(entry).await.expect("an axiom");
    }
    String::from_utf8(writer.finish().await.expect("finished")).expect("UTF-8")
}

async fn valid(text: &str) -> Document {
    read_graphs(text)
        .await
        .unwrap_or_else(|error| panic!("{text}: {error}"))
}

async fn examples() -> Vec<Document> {
    let mut documents = vec![valid(CHARACTERS).await];
    for path in files("examples") {
        let text = std::fs::read_to_string(&path).expect("an example");
        documents.push(valid(&text).await);
    }
    documents
}

fn width(characters: usize) -> NonZeroUsize {
    NonZeroUsize::new(characters).expect("a width")
}

#[tokio::test]
async fn the_width_is_88_unless_the_caller_says_otherwise() {
    for document in examples().await {
        let usual = write(&document, DocumentForm::Pretty).await.expect("text");
        let same = written(&document, DocumentForm::Pretty, |it| {
            it.with_line_width(width(88))
        });
        assert_eq!(same.await, usual);
        for characters in [1, 40, 120, usize::MAX] {
            let text = written(&document, DocumentForm::Pretty, |it| {
                it.with_line_width(width(characters))
            })
            .await;
            assert_eq!(valid(&text).await, document, "{text}");
        }
        let lines = write(&document, DocumentForm::Lines).await.expect("text");
        let same = written(&document, DocumentForm::Lines, |it| {
            it.with_line_width(width(1))
        });
        assert_eq!(same.await, lines, "the line form has no width");
    }
}

/// The array of the axiom ends one character before the line does. The brace
/// after it does not count.
#[tokio::test]
async fn the_width_counts_characters() {
    for name in ["Cup", "Thé", "茶碗だ"] {
        let line = format!("    {{\"SubClassOf\": [\"<urn:x:{name}>\", \"owl:Thing\"]}}");
        let document = valid(&format!("{{\"owlJson\":\"1\"}}\n{}\n", line.trim())).await;
        let characters = line.chars().count();
        for (characters, is_whole) in [(characters - 1, true), (characters - 2, false)] {
            let text = written(&document, DocumentForm::Pretty, |it| {
                it.with_line_width(width(characters))
            })
            .await;
            assert_eq!(text.contains(&line), is_whole, "{characters}: {text}");
        }
    }
}

#[tokio::test]
async fn a_code_is_as_wide_as_it_is_written() {
    let line = "    {\"SubClassOf\": [\"<urn:x:a\\u200Bb>\", \"owl:Thing\"]}";
    let document = valid(&format!("{{\"owlJson\":\"1\"}}\n{}\n", line.trim())).await;
    for (characters, is_whole) in [(line.len() - 1, true), (line.len() - 2, false)] {
        let text = written(&document, DocumentForm::Pretty, |it| {
            it.with_line_width(width(characters))
                .with_codes_for(|_| true)
        })
        .await;
        assert_eq!(text.contains(line), is_whole, "{characters}: {text}");
    }
}

#[tokio::test]
async fn an_empty_line_comes_only_between_two_axioms() {
    let document = valid(
        "{\"owlJson\":\"1\",\"axioms\":[{\"Class\":\"owl:Thing\"},{\"Class\":\"owl:Nothing\"},{\"Datatype\":\"rdfs:Literal\"}]}",
    )
    .await;
    for form in FORMS {
        let mut writer = OwlJsonWriter::new(Vec::new(), form);
        // Before the header and before the first axiom: nothing.
        writer.write_empty_line();
        writer.write_header(&document.header).await.expect("header");
        writer.write_empty_line();
        for (index, entry) in document.entries.iter().enumerate() {
            writer.write_entry(entry).await.expect("an axiom");
            if index != 1 {
                // Twice is once.
                writer.write_empty_line();
                writer.write_empty_line();
            }
        }
        let text = String::from_utf8(writer.finish().await.expect("finished")).expect("UTF-8");
        assert_eq!(valid(&text).await, document);
        if form == DocumentForm::Lines {
            assert_eq!(text, write(&document, form).await.expect("text"));
        } else {
            assert_eq!(
                text,
                "{\n  \"owlJson\": \"1\",\n  \"axioms\": [\n    {\"Class\": \"owl:Thing\"},\n\n    {\"Class\": \"owl:Nothing\"},\n    {\"Datatype\": \"rdfs:Literal\"}\n  ]\n}\n"
            );
        }
    }
}

#[tokio::test]
async fn addresses_can_be_in_full() {
    let document = valid(CHARACTERS).await;
    let usual = write(&document, DocumentForm::Lines).await.expect("text");
    let text = written(
        &document,
        DocumentForm::Lines,
        OwlJsonWriter::with_full_addresses,
    )
    .await;
    let [usual, full] = [usual, text].map(|it| it.lines().next().unwrap_or_default().to_owned());
    assert!(
        usual.contains("\"ontology\":\":shop\",\"version\":\":v1\",\"imports\":[\":pots\",[\":cups\",\"cups.ofn\"]]"),
        "{usual}"
    );
    assert!(
        full.contains("\"ontology\":\"<http://e/shop>\",\"version\":\"<http://e/v1>\",\"imports\":[\"<http://e/pots>\",[\"<http://e/cups>\",\"cups.ofn\"]]"),
        "{full}"
    );
    // An annotation is about something else than a document.
    assert!(full.contains("[\"rdfs:seeAlso\",\":shop\"]"), "{full}");
}

#[tokio::test]
async fn every_choice_keeps_the_ontology() {
    for document in examples().await {
        for form in FORMS {
            let usual = write(&document, form).await.expect("text");
            let none = written(&document, form, |it| it.with_codes_for(|_| false));
            assert_eq!(none.await, usual, "no character is chosen");
            let all = written(&document, form, |it| {
                it.with_codes_for(|_| true)
                    .with_full_addresses()
                    .with_line_width(width(120))
            })
            .await;
            let only_printable = |it: char| it == '\n' || (' '..='~').contains(&it);
            assert!(all.chars().all(only_printable), "{all}");
            assert_eq!(valid(&all).await, document, "{all}");
        }
    }
}

#[tokio::test]
async fn codes_are_for_every_string() {
    let document = valid(CHARACTERS).await;
    let text = written(&document, DocumentForm::Lines, |it| {
        it.with_codes_for(|_| true)
    })
    .await;
    for expected in [
        r#""prefixes":{"":"http://e/","\u00E9":"http://e/\u00E9#"}"#,
        r#"{"Class":"\u00E9:Th\u00E9"}"#,
        r#"{"Class":"<urn:x:a\u200Bb>"}"#,
        // What JSON requires stays as it was.
        r#"["a\u200B\u200B\\\"\n\u0001\u007F\uD83D\uDE00~ ","@en"]"#,
    ] {
        assert!(text.contains(expected), "{expected}: {text}");
    }
}
