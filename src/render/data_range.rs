//! Data ranges.

use owl_structural_model::{DataRange, FacetRestriction};

use super::renderer::{Rendered, Renderer};
use crate::{Construct, WriteError};

impl Renderer<'_> {
    /// Write a data range in a position that requires `arity`. A range with
    /// another arity would be read back as a different range.
    pub(super) fn data_range(&mut self, range: &DataRange, arity: usize) -> Rendered {
        let (construct, operands) = match range {
            DataRange::Datatype(iri) if arity == 1 => {
                self.iri(iri);
                return Ok(());
            }
            DataRange::NaryDatatype {
                datatype,
                arity: own,
            } if own.get() == arity => {
                self.iri(datatype);
                return Ok(());
            }
            DataRange::DataComplementOf(operand) => {
                self.open(Construct::DataComplementOf);
                self.data_range(operand, arity)?;
                self.out.push('}');
                return Ok(());
            }
            DataRange::DataIntersectionOf(operands) => (Construct::DataIntersectionOf, operands),
            DataRange::DataUnionOf(operands) => (Construct::DataUnionOf, operands),
            DataRange::DataOneOf(literals) if arity == 1 => {
                self.open_array(Construct::DataOneOf);
                self.set(literals, 1, |renderer, literal| {
                    renderer.literal(literal);
                    Ok(())
                })?;
                self.out.push_str("]}");
                return Ok(());
            }
            DataRange::DatatypeRestriction {
                datatype,
                restrictions,
            } if arity == 1 => {
                self.open_array(Construct::DatatypeRestriction);
                self.iri(datatype);
                self.comma();
                self.facets(restrictions)?;
                self.out.push_str("]}");
                return Ok(());
            }
            DataRange::Datatype(_)
            | DataRange::NaryDatatype { .. }
            | DataRange::DataOneOf(_)
            | DataRange::DatatypeRestriction { .. } => {
                return Err(WriteError::DataRangeArity {
                    found: range.arity().get(),
                    required: arity,
                });
            }
        };
        self.open_array(construct);
        self.set(operands, 2, |renderer, operand| {
            renderer.data_range(operand, arity)
        })?;
        self.out.push_str("]}");
        Ok(())
    }

    /// Write facet and value pairs. A pair sorts as the array `[F, lt]`. The
    /// text without the brackets has the same order: both texts of a compared
    /// pair lose the same first byte, and neither can be a prefix of the other.
    fn facets(&mut self, restrictions: &[FacetRestriction]) -> Rendered {
        self.set(restrictions, 1, |renderer, restriction| {
            renderer.iri(restriction.facet());
            renderer.comma();
            renderer.literal(restriction.value());
            Ok(())
        })
    }
}
