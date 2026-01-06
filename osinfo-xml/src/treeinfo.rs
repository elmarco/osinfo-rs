//!Treeinfo metadata for tree identification
use crate::{Error, Result, ToXml};
use std::str::FromStr;
pub mod arch;
use arch::Arch;
pub mod family;
use family::Family;
pub mod variant;
use variant::Variant;
pub mod version;
use version::Version;
///`<treeinfo/>` element
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Treeinfo {
    ///Family from treeinfo
    pub family: Option<Family>,
    ///Variant from treeinfo
    pub variant: Option<Variant>,
    ///Version from treeinfo
    pub version: Option<Version>,
    ///Architecture from treeinfo
    pub arch: Option<Arch>,
}
impl ToXml for Treeinfo {
    type Builder = TreeinfoBuilder;
    fn to_xml<W>(&self, writer: &mut quick_xml::Writer<W>) -> Result<()>
    where
        W: std::io::Write,
    {
        use quick_xml::events::{Event, BytesStart, BytesEnd, BytesText};
        let mut xml_start = BytesStart::new("treeinfo");
        let empty = {
            true
                && ({
                    let elem = &self.family;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
                && ({
                    let elem = &self.variant;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
                && ({
                    let elem = &self.version;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
                && ({
                    let elem = &self.arch;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
        };
        if empty {
            writer.write_event(Event::Empty(xml_start))?;
        } else {
            writer.write_event(Event::Start(xml_start))?;
            {
                let elem = &self.family;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.variant;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.version;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.arch;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            writer.write_event(Event::End(BytesEnd::new("treeinfo")))?;
        }
        Ok(())
    }
}
impl Treeinfo {
    pub fn from_xml(node: &roxmltree::Node) -> Result<Self> {
        let mut builder = Self::builder();
        for child in node.children() {
            match child.tag_name().name() {
                "family" if Family::from_xml(&child).is_ok() => {
                    builder.family(Some(Family::from_xml(&child)?))?;
                }
                "variant" if Variant::from_xml(&child).is_ok() => {
                    builder.variant(Some(Variant::from_xml(&child)?))?;
                }
                "version" if Version::from_xml(&child).is_ok() => {
                    builder.version(Some(Version::from_xml(&child)?))?;
                }
                "arch" if Arch::from_xml(&child).is_ok() => {
                    builder.arch(Some(Arch::from_xml(&child)?))?;
                }
                _ => continue,
            }
        }
        if let Some(val) = node.text() {
            match val {
                _ => {}
            }
        }
        builder.build()
    }
}
impl core::fmt::Display for Treeinfo {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut writer = quick_xml::Writer::new_with_indent(
            std::io::Cursor::new(Vec::new()),
            b' ',
            2,
        );
        self.to_xml(&mut writer).expect("Failed to generate XML");
        let res = writer.into_inner().into_inner();
        let str = String::from_utf8(res).expect("Failed to convert bytes to string");
        f.write_str(&str)
    }
}
///`<treeinfo/>` builder
#[derive(Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct TreeinfoBuilder {
    ///Family from treeinfo
    pub family: Option<Family>,
    ///Variant from treeinfo
    pub variant: Option<Variant>,
    ///Version from treeinfo
    pub version: Option<Version>,
    ///Architecture from treeinfo
    pub arch: Option<Arch>,
}
impl TreeinfoBuilder {
    ///Family from treeinfo
    pub fn family<T>(&mut self, family: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<Family>,
        Error: From<<T as TryInto<Family>>::Error>,
    {
        self.family = if let Some(family) = family {
            Some(family.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///Variant from treeinfo
    pub fn variant<T>(&mut self, variant: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<Variant>,
        Error: From<<T as TryInto<Variant>>::Error>,
    {
        self.variant = if let Some(variant) = variant {
            Some(variant.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///Version from treeinfo
    pub fn version<T>(&mut self, version: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<Version>,
        Error: From<<T as TryInto<Version>>::Error>,
    {
        self.version = if let Some(version) = version {
            Some(version.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///Architecture from treeinfo
    pub fn arch<T>(&mut self, arch: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<Arch>,
        Error: From<<T as TryInto<Arch>>::Error>,
    {
        self.arch = if let Some(arch) = arch { Some(arch.try_into()?) } else { None };
        Ok(self)
    }
    /**
            Attempt to build [`Treeinfo`].

            If the element is not valid, an error is returned.
            */
    pub fn build(&self) -> Result<Treeinfo> {
        let family = Clone::clone(&self.family);
        let variant = Clone::clone(&self.variant);
        let version = Clone::clone(&self.version);
        let arch = Clone::clone(&self.arch);
        Ok(Treeinfo {
            family,
            variant,
            version,
            arch,
        })
    }
}
