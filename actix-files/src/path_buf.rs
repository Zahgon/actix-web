use std::{
    borrow::Cow, path::{Component, Path, PathBuf},
    str::FromStr,
};
use actix_utils::future::{ready, Ready};
use actix_web::{dev::Payload, FromRequest, HttpRequest};
use crate::error::UriSegmentError;
/// Secure Path Traversal Guard
///
/// This struct parses a request-uri [`PathBuf`](std::path::PathBuf)
#[derive(Debug, PartialEq, Eq)]
pub struct PathBufWrap(PathBuf);
impl FromStr for PathBufWrap {
    type Err = UriSegmentError;
    fn from_str(path: &str) -> Result<Self, Self::Err> {
        panic!("STUB: not implemented");
    }
}
impl PathBufWrap {
    /// Parse a safe path from the unprocessed tail of a supplied
    /// [`HttpRequest`](actix_web::HttpRequest), given the choice of allowing hidden files to be
    /// considered valid segments.
    ///
    /// This uses [`HttpRequest::match_info`](actix_web::HttpRequest::match_info) and
    /// [`Path::unprocessed`](actix_web::dev::Path::unprocessed), which returns the part of the
    /// path not matched by route patterns. This is useful for mounted services (eg. `Files`),
    /// where only the tail should be parsed.
    ///
    /// Path traversal is guarded by this method.
    #[inline]
    pub fn parse_unprocessed_req(
        req: &HttpRequest,
        hidden_files: bool,
    ) -> Result<Self, UriSegmentError> {
        panic!("STUB: not implemented");
    }
    /// Parse a safe path from the full request path of a supplied
    /// [`HttpRequest`](actix_web::HttpRequest), given the choice of allowing hidden files to be
    /// considered valid segments.
    ///
    /// This uses [`HttpRequest::path`](actix_web::HttpRequest::path), and is more appropriate
    /// for non-mounted handlers that want the entire request path.
    ///
    /// Path traversal is guarded by this method.
    #[inline]
    pub fn parse_req_path(
        req: &HttpRequest,
        hidden_files: bool,
    ) -> Result<Self, UriSegmentError> {
        panic!("STUB: not implemented");
    }
    /// Parse a path, giving the choice of allowing hidden files to be considered valid segments.
    ///
    /// Path traversal is guarded by this method.
    pub fn parse_path(path: &str, hidden_files: bool) -> Result<Self, UriSegmentError> {
        panic!("STUB: not implemented");
    }
}
impl AsRef<Path> for PathBufWrap {
    fn as_ref(&self) -> &Path {
        panic!("STUB: not implemented");
    }
}
impl FromRequest for PathBufWrap {
    type Error = UriSegmentError;
    type Future = Ready<Result<Self, Self::Error>>;
    fn from_request(req: &HttpRequest, _: &mut Payload) -> Self::Future {
        panic!("STUB: not implemented");
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_path_buf() {
        assert_eq!(
            PathBufWrap::from_str("/test/.tt").map(| t | t.0),
            Err(UriSegmentError::BadStart('.'))
        );
        assert_eq!(
            PathBufWrap::from_str("/test/*tt").map(| t | t.0),
            Err(UriSegmentError::BadStart('*'))
        );
        assert_eq!(
            PathBufWrap::from_str("/test/tt:").map(| t | t.0),
            Err(UriSegmentError::BadEnd(':'))
        );
        assert_eq!(
            PathBufWrap::from_str("/test/tt<").map(| t | t.0),
            Err(UriSegmentError::BadEnd('<'))
        );
        assert_eq!(
            PathBufWrap::from_str("/test/tt>").map(| t | t.0),
            Err(UriSegmentError::BadEnd('>'))
        );
        assert_eq!(
            PathBufWrap::from_str("/seg1/seg2/").unwrap().0,
            PathBuf::from_iter(vec!["seg1", "seg2"])
        );
        assert_eq!(
            PathBufWrap::from_str("/seg1/../seg2/").unwrap().0,
            PathBuf::from_iter(vec!["seg2"])
        );
    }
    #[test]
    fn test_parse_path() {
        assert_eq!(
            PathBufWrap::parse_path("/test/.tt", false).map(| t | t.0),
            Err(UriSegmentError::BadStart('.'))
        );
        assert_eq!(
            PathBufWrap::parse_path("/test/.tt", true).unwrap().0,
            PathBuf::from_iter(vec!["test", ".tt"])
        );
        assert_eq!(
            PathBufWrap::parse_path("/test/./file.txt", true).map(| t | t.0),
            Err(UriSegmentError::BadStart('.'))
        );
    }
    #[test]
    fn path_traversal() {
        assert_eq!(
            PathBufWrap::parse_path("/../README.md", false).unwrap().0,
            PathBuf::from_iter(vec!["README.md"])
        );
        assert_eq!(
            PathBufWrap::parse_path("/../README.md", true).unwrap().0,
            PathBuf::from_iter(vec!["README.md"])
        );
        assert_eq!(
            PathBufWrap::parse_path("/../../../../../../../../../../etc/passwd", false)
            .unwrap().0, PathBuf::from_iter(vec!["etc/passwd"])
        );
    }
    #[test]
    fn encoded_slash_is_rejected() {
        assert_eq!(
            PathBufWrap::parse_path("/test%2Ffile.txt", false),
            Err(UriSegmentError::BadChar('/'))
        );
    }
    #[test]
    #[cfg_attr(windows, should_panic)]
    fn windows_drive_traversal() {
        assert_eq!(
            PathBufWrap::parse_path("C:test.txt", false).unwrap().0,
            PathBuf::from_iter(vec!["C:test.txt"])
        );
        assert_eq!(
            PathBufWrap::parse_path("C:../whatever", false).unwrap().0,
            PathBuf::from_iter(vec!["C:../whatever"])
        );
        assert_eq!(
            PathBufWrap::parse_path(":test.txt", false).unwrap().0,
            PathBuf::from_iter(vec![":test.txt"])
        );
    }
}
