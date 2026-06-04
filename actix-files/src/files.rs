use std::{
    borrow::Cow, cell::RefCell, ffi::{OsStr, OsString},
    fmt, io, path::{Path, PathBuf},
    rc::Rc,
};
use actix_service::{boxed, IntoServiceFactory, ServiceFactory, ServiceFactoryExt};
use actix_web::{
    dev::{
        AppService, HttpServiceFactory, RequestHead, ResourceDef, ServiceRequest,
        ServiceResponse,
    },
    error::Error, guard::Guard, http::header::DispositionType, HttpRequest,
};
use futures_core::future::LocalBoxFuture;
use crate::{
    directory_listing, named, service::{FilesService, FilesServiceInner},
    Directory, DirectoryRenderer, HttpNewService, MimeOverride, PathFilter,
};
/// Static files handling service.
///
/// `Files` service must be registered with `App::service()` method.
///
/// # Examples
/// ```
/// use actix_web::App;
/// use actix_files::Files;
///
/// let app = App::new()
///     .service(Files::new("/static", "."));
/// ```
pub struct Files {
    mount_path: String,
    directories: Vec<PathBuf>,
    index: Option<String>,
    show_index: bool,
    redirect_to_slash: bool,
    with_permanent_redirect: bool,
    default: Rc<RefCell<Option<Rc<HttpNewService>>>>,
    renderer: Rc<DirectoryRenderer>,
    mime_override: Option<Rc<MimeOverride>>,
    path_filter: Option<Rc<PathFilter>>,
    file_flags: named::Flags,
    use_guards: Option<Rc<dyn Guard>>,
    guards: Vec<Rc<dyn Guard>>,
    hidden_files: bool,
    try_compressed: bool,
    read_mode_threshold: u64,
}
impl fmt::Debug for Files {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        panic!("STUB: not implemented");
    }
}
impl Clone for Files {
    fn clone(&self) -> Self {
        panic!("STUB: not implemented");
    }
}
/// File serving root directories for [`Files`].
///
/// This type is used by [`Files::new`] to accept either one root directory or an ordered
/// collection of root directories.
#[derive(Debug)]
pub struct FilesDirs(Vec<PathBuf>);
impl FilesDirs {
    fn canonicalize(self) -> Vec<PathBuf> {
        panic!("STUB: not implemented");
    }
}
impl From<&Path> for FilesDirs {
    fn from(dir: &Path) -> Self {
        panic!("STUB: not implemented");
    }
}
impl From<&PathBuf> for FilesDirs {
    fn from(dir: &PathBuf) -> Self {
        panic!("STUB: not implemented");
    }
}
impl From<PathBuf> for FilesDirs {
    fn from(dir: PathBuf) -> Self {
        panic!("STUB: not implemented");
    }
}
impl From<&str> for FilesDirs {
    fn from(dir: &str) -> Self {
        panic!("STUB: not implemented");
    }
}
impl From<&String> for FilesDirs {
    fn from(dir: &String) -> Self {
        panic!("STUB: not implemented");
    }
}
impl From<String> for FilesDirs {
    fn from(dir: String) -> Self {
        panic!("STUB: not implemented");
    }
}
impl From<&OsStr> for FilesDirs {
    fn from(dir: &OsStr) -> Self {
        panic!("STUB: not implemented");
    }
}
impl From<OsString> for FilesDirs {
    fn from(dir: OsString) -> Self {
        panic!("STUB: not implemented");
    }
}
impl From<&OsString> for FilesDirs {
    fn from(dir: &OsString) -> Self {
        panic!("STUB: not implemented");
    }
}
impl From<Box<Path>> for FilesDirs {
    fn from(dir: Box<Path>) -> Self {
        panic!("STUB: not implemented");
    }
}
impl From<Cow<'_, Path>> for FilesDirs {
    fn from(dir: Cow<'_, Path>) -> Self {
        panic!("STUB: not implemented");
    }
}
impl<P, const N: usize> From<[P; N]> for FilesDirs
where
    P: Into<PathBuf>,
{
    fn from(dirs: [P; N]) -> Self {
        panic!("STUB: not implemented");
    }
}
impl<P, const N: usize> From<&[P; N]> for FilesDirs
where
    P: Clone + Into<PathBuf>,
{
    fn from(dirs: &[P; N]) -> Self {
        panic!("STUB: not implemented");
    }
}
impl<P> From<&[P]> for FilesDirs
where
    P: Clone + Into<PathBuf>,
{
    fn from(dirs: &[P]) -> Self {
        panic!("STUB: not implemented");
    }
}
impl<P> From<Vec<P>> for FilesDirs
where
    P: Into<PathBuf>,
{
    fn from(dirs: Vec<P>) -> Self {
        panic!("STUB: not implemented");
    }
}
impl Files {
    /// Create new `Files` instance for a specified base directory.
    ///
    /// # Argument Order
    /// The first argument (`mount_path`) is the root URL at which the static files are served.
    /// For example, `/assets` will serve files at `example.com/assets/...`.
    ///
    /// The second argument (`serve_from`) is the location on disk that files are served from. This
    /// can be a single path or an ordered collection of paths. Relative paths are resolved from the
    /// current working directory.
    ///
    /// When multiple directories are provided, they are checked in order. The first directory that
    /// can serve the requested path is used.
    ///
    /// Directory listings are generated from the first matching directory and are not merged across
    /// roots. When [`Files::index_file()`] is configured, later roots are searched if an earlier
    /// matching directory does not contain the index file.
    ///
    /// Empty root collections never match files; requests fall through to the default handler, or
    /// return `404 Not Found` if none is configured.
    ///
    /// # Implementation Notes
    /// If the mount path is set as the root path `/`, services registered after this one will
    /// be inaccessible. Register more specific handlers and services first.
    ///
    /// If a `serve_from` path cannot be canonicalized at startup, an error is logged and the
    /// original path is preserved. Requests will return `404 Not Found` until the path exists.
    ///
    /// `Files` utilizes the existing Tokio thread-pool for blocking filesystem operations.
    /// The number of running threads is adjusted over time as needed, up to a maximum of 512 times
    /// the number of server [workers](actix_web::HttpServer::workers), by default.
    pub fn new<T: Into<FilesDirs>>(mount_path: &str, serve_from: T) -> Files {
        panic!("STUB: not implemented");
    }
    /// Show files listing for directories.
    ///
    /// By default show files listing is disabled.
    ///
    /// When used with [`Files::index_file()`], files listing is shown as a fallback
    /// when the index file is not found.
    pub fn show_files_listing(mut self) -> Self {
        panic!("STUB: not implemented");
    }
    /// Redirects to a slash-ended path when browsing a directory.
    ///
    /// By default never redirect.
    ///
    /// When multiple root directories are configured, a matching directory in an earlier root can
    /// trigger a redirect before later roots are checked for a file at the same path.
    pub fn redirect_to_slash_directory(mut self) -> Self {
        panic!("STUB: not implemented");
    }
    /// Redirect with permanent redirect status code (308).
    ///
    /// By default redirect with temporary redirect status code (307).
    pub fn with_permanent_redirect(mut self) -> Self {
        panic!("STUB: not implemented");
    }
    /// Set custom directory renderer.
    pub fn files_listing_renderer<F>(mut self, f: F) -> Self
    where
        for<'r, 's> F: Fn(
                &'r Directory,
                &'s HttpRequest,
            ) -> Result<ServiceResponse, io::Error> + 'static,
    {
        panic!("STUB: not implemented");
    }
    /// Specifies MIME override callback.
    pub fn mime_override<F>(mut self, f: F) -> Self
    where
        F: Fn(&mime::Name<'_>) -> DispositionType + 'static,
    {
        panic!("STUB: not implemented");
    }
    /// Sets path filtering closure.
    ///
    /// The path provided to the closure is relative to `serve_from` path.
    /// You can safely join this path with the `serve_from` path to get the real path.
    /// However, the real path may not exist since the filter is called before checking path existence.
    ///
    /// When a path doesn't pass the filter, [`Files::default_handler`] is called if set, otherwise,
    /// `404 Not Found` is returned.
    ///
    /// # Examples
    /// ```
    /// use std::path::Path;
    /// use actix_files::Files;
    ///
    /// // prevent searching subdirectories and following symlinks
    /// let files_service = Files::new("/", "./static").path_filter(|path, _| {
    ///     path.components().count() == 1
    ///         && Path::new("./static")
    ///             .join(path)
    ///             .symlink_metadata()
    ///             .map(|m| !m.file_type().is_symlink())
    ///             .unwrap_or(false)
    /// });
    /// ```
    pub fn path_filter<F>(mut self, f: F) -> Self
    where
        F: Fn(&Path, &RequestHead) -> bool + 'static,
    {
        panic!("STUB: not implemented");
    }
    /// Sets index file for directory requests.
    ///
    /// When a directory is requested, this value is appended to the directory's path on disk.
    /// Therefore, the index file path is relative to the served directory (the `serve_from` path
    /// passed to [`Files::new`]) and should not include the `serve_from` prefix.
    ///
    /// For example, to serve `./static/index.html` when mounting `Files::new("/", "./static")`,
    /// configure it as `.index_file("index.html")` (not `.index_file("./static/index.html")`).
    ///
    /// If the index file is not found, files listing is shown as a fallback if
    /// [`Files::show_files_listing()`] is set.
    pub fn index_file<T: Into<String>>(mut self, index: T) -> Self {
        panic!("STUB: not implemented");
    }
    /// Sets the size threshold that determines file read mode (sync/async).
    ///
    /// When a file is smaller than the threshold (bytes), the reader will use synchronous
    /// (blocking) file reads. For larger files, it switches to async reads to avoid blocking the
    /// main thread.
    ///
    /// Tweaking this value according to your expected usage may lead to significant performance
    /// gains (or losses in other handlers, if `size` is too high).
    ///
    /// When the `experimental-io-uring` crate feature is enabled, file reads are always async.
    ///
    /// Default is 0, meaning all files are read asynchronously.
    pub fn read_mode_threshold(mut self, size: u64) -> Self {
        panic!("STUB: not implemented");
    }
    /// Specifies whether to use ETag or not.
    ///
    /// Default is true.
    pub fn use_etag(mut self, value: bool) -> Self {
        panic!("STUB: not implemented");
    }
    /// Specifies whether to use Last-Modified or not.
    ///
    /// Default is true.
    pub fn use_last_modified(mut self, value: bool) -> Self {
        panic!("STUB: not implemented");
    }
    /// Specifies whether text responses should signal a UTF-8 encoding.
    ///
    /// Default is false (but will default to true in a future version).
    pub fn prefer_utf8(mut self, value: bool) -> Self {
        panic!("STUB: not implemented");
    }
    /// Adds a routing guard.
    ///
    /// Use this to allow multiple chained file services that respond to strictly different
    /// properties of a request. Due to the way routing works, if a guard check returns true and the
    /// request starts being handled by the file service, it will not be able to back-out and try
    /// the next service, you will simply get a 404 (or 405) error response.
    ///
    /// To allow `POST` requests to retrieve files, see [`Files::method_guard()`].
    ///
    /// # Examples
    /// ```
    /// use actix_web::{guard::Header, App};
    /// use actix_files::Files;
    ///
    /// App::new().service(
    ///     Files::new("/","/my/site/files")
    ///         .guard(Header("Host", "example.com"))
    /// );
    /// ```
    pub fn guard<G: Guard + 'static>(mut self, guard: G) -> Self {
        panic!("STUB: not implemented");
    }
    /// Specifies guard to check before fetching directory listings or files.
    ///
    /// Note that this guard has no effect on routing; it's main use is to guard on the request's
    /// method just before serving the file, only allowing `GET` and `HEAD` requests by default.
    /// See [`Files::guard`] for routing guards.
    pub fn method_guard<G: Guard + 'static>(mut self, guard: G) -> Self {
        panic!("STUB: not implemented");
    }
    /// See [`Files::method_guard`].
    #[doc(hidden)]
    #[deprecated(since = "0.6.0", note = "Renamed to `method_guard`.")]
    pub fn use_guards<G: Guard + 'static>(self, guard: G) -> Self {
        panic!("STUB: not implemented");
    }
    /// Disable `Content-Disposition` header.
    ///
    /// By default Content-Disposition` header is enabled.
    pub fn disable_content_disposition(mut self) -> Self {
        panic!("STUB: not implemented");
    }
    /// Sets default handler which is used when no matched file could be found.
    ///
    /// # Examples
    /// Setting a fallback static file handler:
    /// ```
    /// use actix_files::{Files, NamedFile};
    /// use actix_web::dev::{ServiceRequest, ServiceResponse, fn_service};
    ///
    /// # fn run() -> Result<(), actix_web::Error> {
    /// let files = Files::new("/", "./static")
    ///     .index_file("index.html")
    ///     .default_handler(fn_service(|req: ServiceRequest| async {
    ///         let (req, _) = req.into_parts();
    ///         let file = NamedFile::open_async("./static/404.html").await?;
    ///         let res = file.into_response(&req);
    ///         Ok(ServiceResponse::new(req, res))
    ///     }));
    /// # Ok(())
    /// # }
    /// ```
    pub fn default_handler<F, U>(mut self, f: F) -> Self
    where
        F: IntoServiceFactory<U, ServiceRequest>,
        U: ServiceFactory<
                ServiceRequest,
                Config = (),
                Response = ServiceResponse,
                Error = Error,
            > + 'static,
    {
        panic!("STUB: not implemented");
    }
    /// Enables serving hidden files and directories, allowing a leading dots in url fragments.
    pub fn use_hidden_files(mut self) -> Self {
        panic!("STUB: not implemented");
    }
    /// Attempts to search for a suitable pre-compressed version of a file on disk before falling
    /// back to the uncompressed version.
    ///
    /// Currently, `.gz`, `.br`, and `.zst` files are supported.
    pub fn try_compressed(mut self) -> Self {
        panic!("STUB: not implemented");
    }
}
impl HttpServiceFactory for Files {
    fn register(mut self, config: &mut AppService) {
        panic!("STUB: not implemented");
    }
}
impl ServiceFactory<ServiceRequest> for Files {
    type Response = ServiceResponse;
    type Error = Error;
    type Config = ();
    type Service = FilesService;
    type InitError = ();
    type Future = LocalBoxFuture<'static, Result<Self::Service, Self::InitError>>;
    fn new_service(&self, _: ()) -> Self::Future {
        panic!("STUB: not implemented");
    }
}
#[cfg(test)]
mod tests {
    use actix_web::{
        http::StatusCode, test::{self, TestRequest},
        App, HttpResponse,
    };
    use super::*;
    #[actix_web::test]
    async fn custom_files_listing_renderer() {
        let srv = test::init_service(
                App::new()
                    .service(
                        Files::new("/", "./tests")
                            .show_files_listing()
                            .files_listing_renderer(|dir, req| {
                                Ok(
                                    ServiceResponse::new(
                                        req.clone(),
                                        HttpResponse::Ok()
                                            .body(dir.path.to_str().unwrap().to_owned()),
                                    ),
                                )
                            }),
                    ),
            )
            .await;
        let req = TestRequest::with_uri("/").to_request();
        let res = test::call_service(&srv, req).await;
        assert_eq!(res.status(), StatusCode::OK);
        let body = test::read_body(res).await;
        let body_str = std::str::from_utf8(&body).unwrap();
        let actual_path = Path::new(&body_str);
        let expected_path = Path::new("actix-files/tests");
        assert!(
            actual_path.ends_with(expected_path), "body {:?} does not end with {:?}",
            actual_path, expected_path
        );
    }
}
