//! Every example document of the specification.

mod support;

use owl_json_codec::{DocumentForm, GraphHandling, OwlJsonReader, ReadOptions};
use support::{files, name, read_with, scope};

fn options_for(name: &str) -> ReadOptions {
    if name.starts_with("graph-extension") {
        ReadOptions::default().with_graphs(GraphHandling::Preserve)
    } else {
        ReadOptions::default()
    }
}

#[tokio::test]
async fn every_valid_example_is_read() {
    let files = files("examples");
    assert!(files.len() >= 5, "{files:?}");
    for path in files {
        let name = name(&path);
        let bytes = std::fs::read(&path).expect("example");
        let document = read_with(&bytes, options_for(&name))
            .await
            .unwrap_or_else(|error| panic!("{name}: {error}"));
        assert!(!document.entries.is_empty(), "{name}");
        if name.ends_with(".owjl") {
            let lines = bytes.iter().filter(|&&byte| byte == b'\n').count();
            assert_eq!(document.entries.len(), lines - 1, "{name}");
        }
    }
}

#[tokio::test]
async fn every_invalid_example_has_the_code_in_its_name() {
    let files = files("examples/invalid");
    assert!(files.len() >= 34, "{}", files.len());
    for path in files {
        let name = name(&path);
        let bytes = std::fs::read(&path).expect("example");
        let error = read_with(&bytes, ReadOptions::default())
            .await
            .expect_err(&name);
        let code = error.code().expect("a document error");
        assert_eq!(code.as_str(), &name[..3], "{name}: {error}");
    }
}

#[tokio::test]
async fn the_pretty_primer_equals_its_line_form() {
    let files = files("examples");
    let find = |wanted: &str| {
        let path = files.iter().find(|path| name(path) == wanted);
        std::fs::read(path.expect(wanted)).expect(wanted)
    };
    let lines = find("primer.owjl");
    let pretty = find("primer.owj");
    let options = ReadOptions::default();
    let from_lines = read_with(&lines, options).await.expect("line form");
    let from_pretty = read_with(&pretty, options).await.expect("pretty form");
    assert_eq!(from_lines, from_pretty);

    for (bytes, form) in [
        (&lines, DocumentForm::Lines),
        (&pretty, DocumentForm::Pretty),
    ] {
        let mut reader = OwlJsonReader::new(bytes.as_slice(), scope(), options);
        assert_eq!(reader.form(), None);
        reader.header().await.expect("header");
        assert_eq!(reader.form(), Some(form));
    }
}

/// Every example has the extension of the form the reader finds in it.
#[tokio::test]
async fn the_extension_names_the_form() {
    for path in files("examples") {
        let source = std::fs::read(&path).expect("example");
        let options = ReadOptions::default().with_graphs(GraphHandling::Preserve);
        let mut reader = OwlJsonReader::new(source.as_slice(), scope(), options);
        reader.header().await.expect("valid");
        let form = reader.form().expect("the header is read");
        let extension = path.extension().and_then(|extension| extension.to_str());
        assert_eq!(extension, Some(form.file_extension()), "{}", path.display());
    }
}
