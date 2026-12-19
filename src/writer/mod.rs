//! The asynchronous writer of both forms.

mod output;
mod stream;

pub(crate) use output::Output;
pub use stream::OwlJsonWriter;
