//! The reader, the writers and their futures can move between threads.

use owl_json_codec::{
    AxiomEntry, CanonicalWriter, Header, OwlJsonReader, OwlJsonWriter, ReadError, WriteError,
};
use sort_governor::{SortSpec, SorterHandle};
use tokio::io::{AsyncRead, AsyncWrite};

fn require_send<T: Send>(value: T) -> T {
    value
}

/// Never called: it has to compile.
#[allow(dead_code, reason = "a compile-time check")]
fn reader_futures_are_send<R: AsyncRead + Unpin + Send + Sync>(mut reader: OwlJsonReader<R>) {
    drop(require_send(reader.header()));
    drop(require_send(reader.next_axiom()));
    require_send(reader);
}

/// Never called: it has to compile.
#[allow(dead_code, reason = "a compile-time check")]
fn writer_futures_are_send<W: AsyncWrite + Unpin + Send + Sync>(
    mut writer: OwlJsonWriter<W>,
    header: &Header,
    entry: &AxiomEntry,
) {
    drop(require_send(writer.write_header(header)));
    drop(require_send(writer.write_entry(entry)));
    drop(require_send(writer.write_axiom(entry.axiom())));
    drop(require_send(writer.finish()));
}

/// Never called: it has to compile.
#[allow(dead_code, reason = "a compile-time check")]
fn canonical_futures_are_send<W: AsyncWrite + Unpin + Send>(
    mut writer: CanonicalWriter,
    sorter: &SorterHandle,
    entry: &AxiomEntry,
    sink: W,
) {
    let header = Header::default();
    let estimate = SortSpec::new(0, 0);
    drop(require_send(CanonicalWriter::new(
        sorter, &header, estimate,
    )));
    drop(require_send(writer.push_entry(entry)));
    drop(require_send(writer.push_axiom(entry.axiom())));
    drop(require_send(writer.finish(sink)));
}

#[test]
fn errors_cross_threads() {
    fn check<T: Send + Sync + std::error::Error + 'static>() {}
    check::<ReadError>();
    check::<WriteError>();
}
