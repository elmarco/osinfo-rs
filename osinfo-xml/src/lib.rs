#![doc = concat!(
    "Generated from ", "'/home/elmarco/src/libosinfo/osinfo-rs/data/osinfo.rng'",
    " schema."
)]
#![allow(dead_code)]
#![allow(unused_mut)]
#![allow(unused_variables)]
#![allow(unused_imports)]
use thiserror::Error;
pub mod archnames;
pub mod archnamesorall;
pub mod avatar_format;
pub mod bool;
pub mod clones;
pub mod codename;
pub mod cpu;
pub mod datamap;
pub mod deployment;
pub mod derives_from;
pub mod device;
pub mod devices;
pub mod distro;
pub mod driver;
pub mod eol_date;
pub mod family;
pub mod firmware;
pub mod firmware_types;
pub mod image;
pub mod imageformats;
pub mod injection_method;
pub mod install_script;
pub mod installer;
pub mod iso;
pub mod l10n_language;
pub mod libosinfo;
pub mod media;
pub mod n_cpus;
pub mod name;
pub mod os;
pub mod platform;
pub mod ram;
pub mod release_date;
pub mod release_status;
pub mod resources;
pub mod short_id;
pub mod storage;
pub mod tree;
pub mod treeinfo;
pub mod upgrades;
pub mod variant;
pub mod vendor;
pub mod version;
pub use libosinfo::*;
/// The error type used by this crate.
#[derive(Error, Debug)]
pub enum Error {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("From UTF-8 error: {0}")]
    FromUtf8Error(#[from] std::string::FromUtf8Error),
    #[error("{0} builder is missing mandatory field: {1}")]
    BuilderMissingField(&'static str, &'static str),
    #[error("{0} builder cannot build a variant")]
    BuilderVariant(&'static str),
    #[error("String too short, expected at least {0} characters, got {1}")]
    TooShort(usize, usize),
    #[error("String too long, expected at most {0} characters, got {1}")]
    TooLong(usize, usize),
    #[error("String '{1}' does not match pattern '{0}'")]
    PatternMismatch(&'static str, String),
    #[error("Failed to compile regex: {0}")]
    RegexError(#[from] regex::Error),
    #[error("Failed to parse '{0}': {1}")]
    ParseError(
        &'static str,
        #[source]
        Box<dyn std::error::Error + Send + Sync + 'static>,
    ),
}
impl From<std::convert::Infallible> for Error {
    fn from(_: std::convert::Infallible) -> Self {
        unreachable!("Infallible error should not occur")
    }
}
/// Helper trait for this crate XML types.
pub trait ToXml {
    /// The associated builder type.
    type Builder: Default;
    /// Creates a new builder for this type.
    fn builder() -> Self::Builder {
        Self::Builder::default()
    }
    /// Writes Events to a XML writer.
    fn to_xml<W>(&self, writer: &mut quick_xml::Writer<W>) -> Result<()>
    where
        W: std::io::Write;
}
#[doc(hidden)]
pub trait RegexPattern {
    const REGEX: &'static str;
}
#[doc(hidden)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NoPattern;
impl RegexPattern for NoPattern {
    const REGEX: &'static str = "";
}
#[doc(hidden)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RegexPattern6;
impl RegexPattern for RegexPattern6 {
    const REGEX: &'static str = "[0-9]+";
}
#[doc(hidden)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RegexPattern3;
impl RegexPattern for RegexPattern3 {
    const REGEX: &'static str = "[0-9]{4}-[0-9]{2}-[0-9]{2}";
}
#[doc(hidden)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RegexPattern1;
impl RegexPattern for RegexPattern1 {
    const REGEX: &'static str = "[0-9a-fA-F]+";
}
#[doc(hidden)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RegexPattern2;
impl RegexPattern for RegexPattern2 {
    const REGEX: &'static str = "[a-zA-Z]+";
}
#[doc(hidden)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RegexPattern0;
impl RegexPattern for RegexPattern0 {
    const REGEX: &'static str = "\\w+://.*";
}
#[doc(hidden)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RegexPattern10;
impl RegexPattern for RegexPattern10 {
    const REGEX: &'static str = "cdrom|disk|floppy|initrd|web";
}
#[doc(hidden)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RegexPattern7;
impl RegexPattern for RegexPattern7 {
    const REGEX: &'static str = "dos|unix";
}
#[doc(hidden)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RegexPattern8;
impl RegexPattern for RegexPattern8 {
    const REGEX: &'static str = "required|optional";
}
#[doc(hidden)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RegexPattern5;
impl RegexPattern for RegexPattern5 {
    const REGEX: &'static str = "snapshot|prerelease|released|rolling";
}
#[doc(hidden)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RegexPattern9;
impl RegexPattern for RegexPattern9 {
    const REGEX: &'static str = "strict|warn|none";
}
#[doc(hidden)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RegexPattern4;
impl RegexPattern for RegexPattern4 {
    const REGEX: &'static str = "true|false";
}
/// A string type with length constraints and optional runtime regex validation.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ConstrainedString<
    const MIN_LEN: usize,
    const MAX_LEN: usize,
    P: RegexPattern = NoPattern,
> {
    value: String,
    _phantom: std::marker::PhantomData<P>,
}
impl<
    const MIN: usize,
    const MAX: usize,
    P: RegexPattern,
> ConstrainedString<MIN, MAX, P> {
    pub const NO_MIN_CONSTRAINT: usize = 0;
    pub const NO_MAX_CONSTRAINT: usize = usize::MAX;
    pub fn try_new(value: impl Into<String>) -> Result<Self> {
        let s = value.into();
        Self::validate(&s)?;
        Ok(Self {
            value: s,
            _phantom: std::marker::PhantomData,
        })
    }
    fn validate(s: &str) -> Result<()> {
        /// Registry for compiled regex patterns - avoids recompilation
        static REGEX_REGISTRY: std::sync::OnceLock<
            std::sync::RwLock<std::collections::HashMap<&'static str, regex::Regex>>,
        > = std::sync::OnceLock::new();

        if MIN > Self::NO_MIN_CONSTRAINT && s.len() < MIN {
            return Err(Error::TooShort(MIN, s.len()));
        }
        if MAX < Self::NO_MAX_CONSTRAINT && s.len() > MAX {
            return Err(Error::TooLong(MAX, s.len()));
        }
        if P::REGEX.is_empty() {
            return Ok(());
        }

        let registry = REGEX_REGISTRY
            .get_or_init(|| std::sync::RwLock::new(std::collections::HashMap::new()));

        // Try read-only access first (fast path for cached regexes)
        {
            let map = registry.read().unwrap();
            if let Some(regex) = map.get(P::REGEX) {
                if !regex.is_match(s) {
                    return Err(Error::PatternMismatch(P::REGEX, s.to_string()));
                }
                return Ok(());
            }
        }

        // Compile and cache the regex (slow path, only happens once per pattern)
        let regex = regex::Regex::new(P::REGEX).map_err(Error::RegexError)?;
        let matches = regex.is_match(s);

        // Insert into cache
        {
            let mut map = registry.write().unwrap();
            map.insert(P::REGEX, regex);
        }

        if !matches {
            return Err(Error::PatternMismatch(P::REGEX, s.to_string()));
        }
        Ok(())
    }
    /// Returns the string as a `&str`.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.value
    }
    /// Converts the constrained string into a `String`, consuming it.
    #[must_use]
    pub fn into_string(self) -> String {
        self.value
    }
}
impl<const MIN: usize, const MAX: usize, P: RegexPattern> std::ops::Deref
for ConstrainedString<MIN, MAX, P> {
    type Target = str;
    fn deref(&self) -> &Self::Target {
        &self.value
    }
}
impl<const MIN: usize, const MAX: usize, P: RegexPattern> std::fmt::Display
for ConstrainedString<MIN, MAX, P> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.value)
    }
}
impl<const MIN: usize, const MAX: usize, P: RegexPattern> AsRef<str>
for ConstrainedString<MIN, MAX, P> {
    fn as_ref(&self) -> &str {
        &self.value
    }
}
impl<const MIN: usize, const MAX: usize, P: RegexPattern> std::str::FromStr
for ConstrainedString<MIN, MAX, P> {
    type Err = Error;
    fn from_str(s: &str) -> Result<Self> {
        Self::try_new(s)
    }
}
impl<const MIN: usize, const MAX: usize, P: RegexPattern> TryFrom<&str>
for ConstrainedString<MIN, MAX, P> {
    type Error = Error;
    fn try_from(s: &str) -> Result<Self> {
        Self::try_new(s)
    }
}
/// Content that can appear inside an [`AnyElement`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AnyContent {
    /// A child element
    Element(AnyElement),
    /// Text content
    Text(String),
}
/// Represents an arbitrary XML element (for `anyName` patterns).
///
/// This type captures elements with any name, any attributes, and any content,
/// used when the schema allows arbitrary XML structure.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AnyElement {
    /// The element's local name
    pub name: String,
    /// The element's namespace URI, if any
    pub namespace: Option<String>,
    /// Attributes as (name, value) pairs
    pub attributes: Vec<(String, String)>,
    /// Child content: elements and text nodes
    pub children: Vec<AnyContent>,
}
impl AnyElement {
    /// Parse any XML node into an AnyElement
    pub fn from_xml(node: &roxmltree::Node) -> Result<Self> {
        let name = node.tag_name().name().to_string();
        let namespace = node.tag_name().namespace().map(|s| s.to_string());
        let attributes: Vec<_> = node
            .attributes()
            .map(|a| (a.name().to_string(), a.value().to_string()))
            .collect();
        let mut children = Vec::new();
        for child in node.children() {
            if child.is_element() {
                children.push(AnyContent::Element(AnyElement::from_xml(&child)?));
            } else if child.is_text() {
                if let Some(text) = child.text() {
                    if !text.trim().is_empty() {
                        children.push(AnyContent::Text(text.to_string()));
                    }
                }
            }
        }
        Ok(AnyElement {
            name,
            namespace,
            attributes,
            children,
        })
    }
}
impl ToXml for AnyElement {
    type Builder = AnyElementBuilder;
    fn to_xml<W>(&self, writer: &mut quick_xml::Writer<W>) -> Result<()>
    where
        W: std::io::Write,
    {
        use quick_xml::events::{Event, BytesStart, BytesEnd, BytesText};
        let mut start = BytesStart::new(&self.name);
        if let Some(ns) = &self.namespace {
            start.push_attribute(("xmlns", ns.as_str()));
        }
        for (key, value) in &self.attributes {
            start.push_attribute((key.as_str(), value.as_str()));
        }
        if self.children.is_empty() {
            writer.write_event(Event::Empty(start))?;
        } else {
            writer.write_event(Event::Start(start))?;
            for child in &self.children {
                match child {
                    AnyContent::Element(elem) => elem.to_xml(writer)?,
                    AnyContent::Text(text) => {
                        writer.write_event(Event::Text(BytesText::new(text)))?;
                    }
                }
            }
            writer.write_event(Event::End(BytesEnd::new(&self.name)))?;
        }
        Ok(())
    }
}
/// Builder for [`AnyElement`].
#[derive(Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct AnyElementBuilder {
    name: Option<String>,
    namespace: Option<String>,
    attributes: Vec<(String, String)>,
    children: Vec<AnyContent>,
}
impl AnyElementBuilder {
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }
    pub fn namespace(mut self, namespace: impl Into<String>) -> Self {
        self.namespace = Some(namespace.into());
        self
    }
    pub fn attribute(
        mut self,
        name: impl Into<String>,
        value: impl Into<String>,
    ) -> Self {
        self.attributes.push((name.into(), value.into()));
        self
    }
    pub fn child(mut self, child: AnyContent) -> Self {
        self.children.push(child);
        self
    }
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.children.push(AnyContent::Text(text.into()));
        self
    }
    pub fn element(mut self, element: AnyElement) -> Self {
        self.children.push(AnyContent::Element(element));
        self
    }
    pub fn build(self) -> Result<AnyElement> {
        Ok(AnyElement {
            name: self.name.ok_or(Error::BuilderMissingField("AnyElement", "name"))?,
            namespace: self.namespace,
            attributes: self.attributes,
            children: self.children,
        })
    }
}
/// A specialized Result type where the error is hard-wired to [`enum@Error`].
pub type Result<T, E = Error> = std::result::Result<T, E>;
