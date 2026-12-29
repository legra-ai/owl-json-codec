//! The header object.

use super::renderer::{Rendered, Renderer};
use crate::{
    Extension, Header, ImportEntry,
    header::{FORMAT_VERSION, Prefixes},
};

impl Renderer<'_> {
    /// Write the header with its members in the order of the specification's
    /// table, or sorted by name in the canonical form.
    pub(crate) fn header(&mut self, header: &Header) -> Rendered {
        if self.is_canonical() {
            return self.canonical_header(header);
        }
        self.out.push_str("{\"owlJson\":\"");
        self.out.push_str(FORMAT_VERSION);
        self.out.push('"');
        self.extensions(header.extensions());
        self.prefixes(header.prefixes());
        if let Some(iri) = header.ontology_id().ontology_iri() {
            self.out.push_str(",\"ontology\":");
            self.address(iri);
        }
        if let Some(iri) = header.ontology_id().version_iri() {
            self.out.push_str(",\"version\":");
            self.address(iri);
        }
        self.imports(header.imports())?;
        self.annotations_member(header.annotations())?;
        self.out.push('}');
        Ok(())
    }

    fn extensions(&mut self, extensions: &[Extension]) {
        if extensions.is_empty() {
            return;
        }
        self.out.push_str(",\"extensions\":[");
        for (index, extension) in extensions.iter().enumerate() {
            if index > 0 {
                self.comma();
            }
            self.string(extension.name());
        }
        self.out.push(']');
    }

    fn prefixes(&mut self, prefixes: &Prefixes) {
        for (index, (label, iri)) in prefixes.declared().enumerate() {
            self.out
                .push_str(if index == 0 { ",\"prefixes\":{" } else { "," });
            self.string(label);
            self.out.push(':');
            self.string(iri);
        }
        if prefixes.declared().next().is_some() {
            self.out.push('}');
        }
    }

    fn imports(&mut self, imports: &[ImportEntry]) -> Rendered {
        if imports.is_empty() {
            return Ok(());
        }
        self.out.push_str(",\"imports\":[");
        self.set(imports, 1, |renderer, import| {
            renderer.import(import);
            Ok(())
        })?;
        self.out.push(']');
        Ok(())
    }

    /// An import with its locations. The canonical form leaves them out.
    fn import(&mut self, import: &ImportEntry) {
        if import.locations().is_empty() || self.is_canonical() {
            return self.address(import.iri());
        }
        self.out.push('[');
        self.address(import.iri());
        for location in import.locations() {
            self.comma();
            self.string(location.as_str());
        }
        self.out.push(']');
    }

    /// Members sorted by name, as RFC 8785 requires, and no prefixes.
    fn canonical_header(&mut self, header: &Header) -> Rendered {
        let start = self.out.len();
        self.annotations_member(header.annotations())?;
        // bounded: at most one entry per known extension.
        let mut extensions = header.extensions().to_vec();
        extensions.sort_unstable_by_key(|extension| extension.name());
        self.extensions(&extensions);
        self.imports(header.imports())?;
        if let Some(iri) = header.ontology_id().ontology_iri() {
            self.out.push_str(",\"ontology\":");
            self.address(iri);
        }
        self.out.push_str(",\"owlJson\":\"");
        self.out.push_str(FORMAT_VERSION);
        self.out.push('"');
        if let Some(iri) = header.ontology_id().version_iri() {
            self.out.push_str(",\"version\":");
            self.address(iri);
        }
        self.out.push('}');
        // Every member starts with a comma. The first one opens the object.
        self.out.replace_range(start..=start, "{");
        Ok(())
    }
}
