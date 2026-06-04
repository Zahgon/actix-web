use std::{cmp, fmt, future::Future, io, pin::Pin, task::{Context, Poll}};
use actix_web::{error::Error, web::Bytes};
#[cfg(feature = "experimental-io-uring")]
use bytes::BytesMut;
use futures_core::{ready, Stream};
use pin_project_lite::pin_project;
use super::named::File;
#[derive(Debug, Clone, Copy)]
pub(crate) enum ReadMode {
    Sync,
    Async,
}
pin_project! {
    #[doc = " Adapter to read a `std::file::File` in chunks."] #[doc(hidden)] pub struct
    ChunkedReadFile < F, Fut > { size : u64, offset : u64, #[pin] state :
    ChunkedReadFileState < Fut >, counter : u64, callback : F, read_mode : ReadMode, }
}
#[cfg(not(feature = "experimental-io-uring"))]
pin_project! {
    #[project = ChunkedReadFileStateProj] #[project_replace =
    ChunkedReadFileStateProjReplace] enum ChunkedReadFileState < Fut > { File { file :
    Option < File >, }, Future { #[pin] fut : Fut }, }
}
#[cfg(feature = "experimental-io-uring")]
pin_project! {
    #[project = ChunkedReadFileStateProj] #[project_replace =
    ChunkedReadFileStateProjReplace] enum ChunkedReadFileState < Fut > { File { file :
    Option < (File, BytesMut) > }, Future { #[pin] fut : Fut }, }
}
impl<F, Fut> fmt::Debug for ChunkedReadFile<F, Fut> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        panic!("STUB: not implemented");
    }
}
pub(crate) fn new_chunked_read(
    size: u64,
    offset: u64,
    file: File,
    read_mode_threshold: u64,
) -> impl Stream<Item = Result<Bytes, Error>> {
    panic!("STUB: not implemented");
    #[allow(unreachable_code)] loop {}
}
#[cfg(not(feature = "experimental-io-uring"))]
fn chunked_read_file_callback_sync(
    mut file: File,
    offset: u64,
    max_bytes: usize,
) -> Result<(File, Bytes), io::Error> {
    panic!("STUB: not implemented");
}
#[cfg(not(feature = "experimental-io-uring"))]
#[inline]
async fn chunked_read_file_callback(
    file: File,
    offset: u64,
    max_bytes: usize,
    read_mode: ReadMode,
) -> Result<(File, Bytes), Error> {
    panic!("STUB: not implemented");
}
#[cfg(feature = "experimental-io-uring")]
async fn chunked_read_file_callback(
    file: File,
    offset: u64,
    max_bytes: usize,
    mut bytes_mut: BytesMut,
) -> io::Result<(File, Bytes, BytesMut)> {
    panic!("STUB: not implemented");
}
#[cfg(feature = "experimental-io-uring")]
impl<F, Fut> Stream for ChunkedReadFile<F, Fut>
where
    F: Fn(File, u64, usize, BytesMut) -> Fut,
    Fut: Future<Output = io::Result<(File, Bytes, BytesMut)>>,
{
    type Item = Result<Bytes, Error>;
    fn poll_next(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Self::Item>> {
        panic!("STUB: not implemented");
    }
}
#[cfg(not(feature = "experimental-io-uring"))]
impl<F, Fut> Stream for ChunkedReadFile<F, Fut>
where
    F: Fn(File, u64, usize, ReadMode) -> Fut,
    Fut: Future<Output = Result<(File, Bytes), Error>>,
{
    type Item = Result<Bytes, Error>;
    fn poll_next(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Self::Item>> {
        panic!("STUB: not implemented");
    }
}
