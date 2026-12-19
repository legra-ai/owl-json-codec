//! Argument arrays.

use super::Parser;
use crate::{
    ArgumentFault, Construct,
    json::{Fault, Parsed, WithinPath},
};

/// The position in one flat array of arguments.
pub(super) struct Arguments {
    construct: Option<Construct>,
    next: usize,
    closed: bool,
}

impl Arguments {
    /// Enter the argument array of `construct`.
    pub(super) fn open(parser: &mut Parser<'_>, construct: Construct) -> Parsed<Self> {
        parser.cursor.enter_array().at_member(construct.name())?;
        Ok(Self {
            construct: Some(construct),
            next: 0,
            closed: false,
        })
    }

    /// Enter an array that belongs to no construct of its own.
    pub(super) fn open_nested(parser: &mut Parser<'_>) -> Parsed<Self> {
        parser.cursor.enter_array()?;
        Ok(Self {
            construct: None,
            next: 0,
            closed: false,
        })
    }

    /// The number of arguments read.
    pub(super) fn count(&self) -> usize {
        self.next
    }

    /// Read the next argument, if there is one.
    pub(super) fn optional<'a, T>(
        &mut self,
        parser: &mut Parser<'a>,
        read: impl FnOnce(&mut Parser<'a>) -> Parsed<T>,
    ) -> Parsed<Option<T>> {
        if self.closed {
            return Ok(None);
        }
        let more = parser.cursor.next_element(self.next);
        if !self.within(more)? {
            self.closed = true;
            return Ok(None);
        }
        let index = self.next;
        self.next += 1;
        let value = read(parser).at_index(index);
        self.within(value).map(Some)
    }

    /// Read the next argument, which is required.
    pub(super) fn required<'a, T>(
        &mut self,
        parser: &mut Parser<'a>,
        read: impl FnOnce(&mut Parser<'a>) -> Parsed<T>,
    ) -> Parsed<T> {
        match self.optional(parser, read)? {
            Some(value) => Ok(value),
            None => Err(self.too_few(parser, self.next + 1)),
        }
    }

    /// Read all remaining arguments, at least `minimum`.
    pub(super) fn rest<'a, T>(
        &mut self,
        parser: &mut Parser<'a>,
        minimum: usize,
        mut read: impl FnMut(&mut Parser<'a>) -> Parsed<T>,
    ) -> Parsed<Vec<T>> {
        let before = self.next;
        // bounded: the line length and operand limits.
        let mut values = Vec::with_capacity(minimum);
        while let Some(value) = self.optional(parser, &mut read)? {
            values.push(value);
        }
        if values.len() < minimum {
            return Err(self.too_few(parser, before + minimum));
        }
        Ok(values)
    }

    /// Leave the array, which must have no more arguments.
    pub(super) fn close(mut self, parser: &mut Parser<'_>) -> Parsed<()> {
        let maximum = self.next;
        match self.optional(parser, |parser| {
            Err::<(), _>(parser.cursor.fault(ArgumentFault::TooMany { maximum }))
        })? {
            None => Ok(()),
            Some(()) => unreachable!("a further argument is an error"),
        }
    }

    /// An error about the arguments as a whole, at the end of the array.
    pub(super) fn fault(&self, parser: &Parser<'_>, fault: ArgumentFault) -> Box<Fault> {
        let end = parser.cursor.position().saturating_sub(1);
        let result = self.within(Err::<(), _>(Fault::new(end, fault)));
        match result {
            Err(fault) => fault,
            Ok(()) => unreachable!("built as an error"),
        }
    }

    fn too_few(&self, parser: &Parser<'_>, minimum: usize) -> Box<Fault> {
        self.fault(parser, ArgumentFault::TooFew { minimum })
    }

    /// Add this array's member name to the path of a fault.
    pub(super) fn within<T>(&self, result: Parsed<T>) -> Parsed<T> {
        match self.construct {
            Some(construct) => result.at_member(construct.name()),
            None => result,
        }
    }
}
