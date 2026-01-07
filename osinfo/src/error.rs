//! Error types for the osinfo crate.

use thiserror::Error;

/// Error type for osinfo operations.
#[derive(Error, Debug)]
pub enum Error {
    /// IO error
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    /// XML parsing error from osinfo_xml
    #[error("XML error: {0}")]
    Xml(#[from] osinfo_xml::Error),

    /// Entity not found
    #[error("Entity not found: {0}")]
    NotFound(String),

    /// Path error
    #[error("Path error: {0}")]
    Path(String),

    /// XML document parsing error
    #[error("XML document parse error: {0}")]
    XmlParse(String),

    /// Directory traversal error
    #[error("Directory traversal error: {0}")]
    WalkDir(#[from] walkdir::Error),
}

/// Result type alias for osinfo operations.
pub type Result<T> = std::result::Result<T, Error>;
