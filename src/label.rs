//! Labels of anonymous individuals.

use iri_namespace::LocalGrammar;

/// Whether `label`, without its `_:`, is one.
///
/// SPARQL 1.0 defines `BLANK_NODE_LABEL ::= '_:' PN_LOCAL`.
pub(crate) fn is_anonymous_label(label: &str) -> bool {
    !label.is_empty() && LocalGrammar::PnLocalSparql10.validate(label).is_ok()
}
