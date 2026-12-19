//! Object property expressions.

use owl_structural_model::{
    ObjectPropertyChain, ObjectPropertyExpression, SubObjectPropertyExpression,
};

use super::{Parser, arguments::Arguments};
use crate::{
    ArgumentFault, Construct,
    json::{Parsed, ValueKind, WithinPath},
};

impl Parser<'_> {
    pub(super) fn object_property(&mut self) -> Parsed<ObjectPropertyExpression> {
        if self.cursor.value_kind()? != ValueKind::Object {
            return self.iri().map(ObjectPropertyExpression::named);
        }
        self.open_construct(|construct| construct == Construct::ObjectInverseOf)?;
        self.inverse()
    }

    /// The rest of an inverse property, after its key.
    fn inverse(&mut self) -> Parsed<ObjectPropertyExpression> {
        let construct = Construct::ObjectInverseOf;
        let property = self.iri().at_member(construct.name())?;
        self.close_construct(construct)?;
        Ok(ObjectPropertyExpression::inverse_of(property))
    }

    /// The first argument of `SubObjectPropertyOf`.
    pub(super) fn sub_object_property(&mut self) -> Parsed<SubObjectPropertyExpression> {
        if self.cursor.value_kind()? != ValueKind::Object {
            return self
                .iri()
                .map(ObjectPropertyExpression::named)
                .map(SubObjectPropertyExpression::Property);
        }
        let construct = self.open_construct(|construct| {
            matches!(
                construct,
                Construct::ObjectInverseOf | Construct::ObjectPropertyChain
            )
        })?;
        if construct == Construct::ObjectInverseOf {
            return self.inverse().map(SubObjectPropertyExpression::Property);
        }
        let mut arguments = Arguments::open(self, construct)?;
        let members = arguments.rest(self, 2, Self::object_property)?;
        let chain = ObjectPropertyChain::try_new(members)
            .map_err(|error| arguments.fault(self, ArgumentFault::Structure(error)))?;
        self.close_construct(construct)?;
        Ok(SubObjectPropertyExpression::Chain(chain))
    }
}
