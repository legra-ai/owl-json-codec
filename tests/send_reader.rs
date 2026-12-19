//! The reader and its futures can move between threads.

use owl_json_codec::{OwlJsonReader, ReadError};
use tokio::io::AsyncRead;

fn require_send<T: Send>(value: T) -> T {
    value
}

/// Never called: it has to compile.
#[allow(dead_code, reason = "a compile-time check")]
fn public_futures_are_send<R: AsyncRead + Unpin + Send + Sync>(mut reader: OwlJsonReader<R>) {
    drop(require_send(reader.header()));
    drop(require_send(reader.next_axiom()));
    require_send(reader);
}

#[test]
fn errors_cross_threads() {
    fn check<T: Send + Sync + std::error::Error + 'static>() {}
    check::<ReadError>();
}
