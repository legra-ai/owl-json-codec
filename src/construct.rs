//! Every construct key of the format.

use std::fmt;

/// The kind of construct a construct key names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ConstructFamily {
    /// A declaration, named by its entity kind.
    Declaration,
    /// An axiom other than a declaration.
    Axiom,
    /// An inverse property or a property chain.
    ObjectPropertyExpression,
    /// A class expression.
    ClassExpression,
    /// A data range.
    DataRange,
    /// A literal.
    Literal,
    /// An annotation.
    Annotation,
}

/// Declare the constructs, their names and their families once.
macro_rules! constructs {
    ($count:literal: $($family:ident { $($name:ident),+ $(,)? })+) => {
        /// A construct key: the name of a structural construct, spelled as in
        /// Functional-Style Syntax.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Construct {
            $($(
                #[doc = concat!("The `", stringify!($name), "` construct.")]
                $name,
            )+)+
        }

        impl Construct {
            /// Every construct key, in the order of the specification.
            pub const ALL: [Self; $count] = [$($(Self::$name),+),+];

            /// The construct key `name`, if it is one.
            #[must_use]
            pub fn from_name(name: &str) -> Option<Self> {
                match name {
                    $($(stringify!($name) => Some(Self::$name),)+)+
                    _ => None,
                }
            }

            /// The construct key as written.
            #[must_use]
            pub const fn name(self) -> &'static str {
                match self {
                    $($(Self::$name => stringify!($name),)+)+
                }
            }

            /// The kind of construct this key names.
            #[must_use]
            pub const fn family(self) -> ConstructFamily {
                match self {
                    $($(Self::$name)|+ => ConstructFamily::$family,)+
                }
            }
        }
    };
}

constructs! { 68:
    Declaration {
        Class,
        Datatype,
        ObjectProperty,
        DataProperty,
        AnnotationProperty,
        NamedIndividual,
    }
    Axiom {
        SubClassOf,
        EquivalentClasses,
        DisjointClasses,
        DisjointUnion,
        SubObjectPropertyOf,
        EquivalentObjectProperties,
        DisjointObjectProperties,
        InverseObjectProperties,
        ObjectPropertyDomain,
        ObjectPropertyRange,
        FunctionalObjectProperty,
        InverseFunctionalObjectProperty,
        ReflexiveObjectProperty,
        IrreflexiveObjectProperty,
        SymmetricObjectProperty,
        AsymmetricObjectProperty,
        TransitiveObjectProperty,
        SubDataPropertyOf,
        EquivalentDataProperties,
        DisjointDataProperties,
        DataPropertyDomain,
        DataPropertyRange,
        FunctionalDataProperty,
        DatatypeDefinition,
        HasKey,
        SameIndividual,
        DifferentIndividuals,
        ClassAssertion,
        ObjectPropertyAssertion,
        NegativeObjectPropertyAssertion,
        DataPropertyAssertion,
        NegativeDataPropertyAssertion,
        AnnotationAssertion,
        SubAnnotationPropertyOf,
        AnnotationPropertyDomain,
        AnnotationPropertyRange,
    }
    ObjectPropertyExpression {
        ObjectInverseOf,
        ObjectPropertyChain,
    }
    ClassExpression {
        ObjectIntersectionOf,
        ObjectUnionOf,
        ObjectComplementOf,
        ObjectOneOf,
        ObjectSomeValuesFrom,
        ObjectAllValuesFrom,
        ObjectHasValue,
        ObjectHasSelf,
        ObjectMinCardinality,
        ObjectMaxCardinality,
        ObjectExactCardinality,
        DataSomeValuesFrom,
        DataAllValuesFrom,
        DataHasValue,
        DataMinCardinality,
        DataMaxCardinality,
        DataExactCardinality,
    }
    DataRange {
        DataIntersectionOf,
        DataUnionOf,
        DataComplementOf,
        DataOneOf,
        DatatypeRestriction,
    }
    Literal {
        Literal,
    }
    Annotation {
        Annotation,
    }
}

impl fmt::Display for Construct {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}
