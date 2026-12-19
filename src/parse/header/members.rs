//! The values of the header's members.

use std::collections::HashSet;

use iri_rfc3987::Iri;
use owl_structural_model::OntologyId;

use super::outline::HeaderMember;
use crate::{
    ArgumentFault, ErrorKind, Extension, ExtensionFault, Header, ImportEntry, ImportFault,
    ImportLocation, JsonFault, LimitKind, PrefixDeclarationError, PrefixFault,
    header::Prefixes,
    json::{Fault, Parsed, ValueKind, WithinPath},
    parse::{Parser, arguments::Arguments},
};

/// The member values read so far.
#[derive(Default)]
pub(super) struct HeaderParts {
    header: Header,
    ontology: Option<Iri<String>>,
    version: Option<Iri<String>>,
}

impl HeaderParts {
    pub(super) fn build(self, prefixes: Prefixes) -> Result<Header, ErrorKind> {
        let id = OntologyId::try_new(self.ontology, self.version)
            .map_err(|_| ErrorKind::VersionWithoutOntology)?;
        Ok(self.header.with_ontology_id(id).with_prefixes(prefixes))
    }
}

impl Parser<'_> {
    /// Read the value of `member`. The version and the prefixes are read
    /// separately, before the rest.
    pub(super) fn member(&mut self, member: HeaderMember, parts: &mut HeaderParts) -> Parsed<()> {
        match member {
            HeaderMember::Version | HeaderMember::Prefixes => {}
            HeaderMember::Ontology => parts.ontology = Some(self.iri()?),
            HeaderMember::OntologyVersion => parts.version = Some(self.iri()?),
            HeaderMember::Extensions => {
                let mut items = Arguments::open_nested(self)?;
                while let Some((at, name)) = items.optional(self, Self::string_at)? {
                    let extension = Self::extension(&name, &parts.header)
                        .map_err(|fault| Fault::new(at, fault))
                        .at_index(items.count() - 1)?;
                    parts.header.push_extension(extension);
                }
                self.require_items(&items)?;
            }
            HeaderMember::Imports => {
                let mut items = Arguments::open_nested(self)?;
                while let Some(import) = items.optional(self, Self::import)? {
                    parts.header.push_import(import);
                }
                self.require_items(&items)?;
            }
            HeaderMember::Annotations => {
                for annotation in self.annotations()? {
                    parts.header.push_annotation(annotation);
                }
            }
        }
        Ok(())
    }

    fn require_items(&self, items: &Arguments) -> Parsed<()> {
        if items.count() == 0 {
            return Err(items.fault(self, ArgumentFault::EmptyArray));
        }
        Ok(())
    }

    fn extension(name: &str, header: &Header) -> Result<Extension, ExtensionFault> {
        let extension =
            Extension::from_name(name).ok_or_else(|| ExtensionFault::Unknown(name.into()))?;
        if header.declares(extension) {
            return Err(ExtensionFault::Duplicate(name.into()));
        }
        Ok(extension)
    }

    /// Read one entry of `imports`.
    fn import(&mut self) -> Parsed<ImportEntry> {
        match self.cursor.value_kind()? {
            ValueKind::String => return self.iri().map(ImportEntry::new),
            ValueKind::Array => {}
            ValueKind::Object => return Err(self.cursor.fault(ImportFault::NotAString)),
            ValueKind::Forbidden(value) => return Err(self.cursor.fault(value)),
        }
        let at = self.cursor.position();
        let mut items = Arguments::open_nested(self)?;
        let Some(iri) = items.optional(self, Self::import_iri)? else {
            return Err(Fault::new(at, ImportFault::Empty));
        };
        let mut entry = ImportEntry::new(iri);
        while let Some(location) = items.optional(self, Self::location)? {
            entry = entry.with_location(location);
        }
        if entry.locations().is_empty() {
            return Err(Fault::new(at, ImportFault::NoLocation));
        }
        Ok(entry)
    }

    fn import_iri(&mut self) -> Parsed<Iri<String>> {
        self.require_import_string()?;
        self.iri()
    }

    fn location(&mut self) -> Parsed<ImportLocation> {
        self.require_import_string()?;
        let (at, text) = self.string_at()?;
        ImportLocation::try_new(&text).map_err(|error| Fault::new(at, ImportFault::from(error)))
    }

    fn require_import_string(&mut self) -> Parsed<()> {
        match self.cursor.value_kind()? {
            ValueKind::String => Ok(()),
            ValueKind::Forbidden(value) => Err(self.cursor.fault(value)),
            ValueKind::Array | ValueKind::Object => Err(self.cursor.fault(ImportFault::NotAString)),
        }
    }

    /// Read the `prefixes` object.
    pub(super) fn prefixes(&mut self, prefixes: &mut Prefixes) -> Parsed<()> {
        match self.cursor.value_kind()? {
            ValueKind::Object => self.cursor.enter()?,
            ValueKind::Forbidden(value) => return Err(self.cursor.fault(value)),
            ValueKind::String | ValueKind::Array => {
                return Err(self.cursor.fault(ArgumentFault::ExpectedObject));
            }
        }
        // bounded: limited by `Limits::prefixes`, plus the standard prefixes.
        let mut labels = HashSet::new();
        let limit = self.context.limits.prefixes;
        let mut declared = 0;
        while let Some(member) = self.cursor.next_member(labels.is_empty())? {
            let label = member.name;
            if !Prefixes::is_standard(&label) {
                declared += 1;
            }
            if declared > limit {
                return Err(Fault::new(member.at, LimitKind::Prefixes { limit }));
            }
            if !labels.insert(label.clone()) {
                let fault = JsonFault::DuplicateMember(label.into());
                return Err(Fault::new(member.at, fault));
            }
            self.cursor.colon()?;
            let (at, value) = self.string_at().at_member(&label)?;
            let iri = Self::absolute(&value)
                .map_err(|kind| Fault::new(at, kind))
                .at_member(&label)?;
            prefixes.declare(&label, iri).map_err(|error| match error {
                PrefixDeclarationError::InvalidLabel(label) => {
                    Fault::new(member.at, PrefixFault::InvalidLabel(label))
                }
                PrefixDeclarationError::Rebound(label) => {
                    Fault::new(at, PrefixFault::StandardRebound(label))
                }
            })?;
        }
        Ok(())
    }
}
