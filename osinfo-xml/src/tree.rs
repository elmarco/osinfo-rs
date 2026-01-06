//!An installation tree for network-based installation of a guest OS
use crate::{Error, Result, ToXml};
use std::str::FromStr;
pub mod boot_iso;
use boot_iso::BootIso;
pub mod initrd;
use initrd::Initrd;
pub mod kernel;
use kernel::Kernel;
pub mod url;
use url::Url;
pub mod variant;
use variant::Variant;
use crate::archnamesorall::Archnamesorall;
use crate::treeinfo::Treeinfo;
///`<tree/>` element
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Tree {
    ///The target hardware architecture of this tree
    pub arch: Archnamesorall,
    ///The OS variant for this tree
    pub variant: Option<Variant>,
    ///The URL to this installation tree
    pub url: Option<Url>,
    ///Treeinfo metadata for tree identification
    pub treeinfo: Option<Treeinfo>,
    ///Path to the initrd within the tree
    pub initrd: Option<Initrd>,
    ///Path to the kernel within the tree
    pub kernel: Option<Kernel>,
    ///Path to the boot ISO within the tree
    pub boot_iso: Option<BootIso>,
}
impl ToXml for Tree {
    type Builder = TreeBuilder;
    fn to_xml<W>(&self, writer: &mut quick_xml::Writer<W>) -> Result<()>
    where
        W: std::io::Write,
    {
        use quick_xml::events::{Event, BytesStart, BytesEnd, BytesText};
        let mut xml_start = BytesStart::new("tree");
        {
            let elem = &self.arch;
            xml_start
                .push_attribute((
                    &b"arch"[..],
                    quick_xml::escape::escape(&elem.to_string()).as_bytes(),
                ));
        }
        let empty = {
            true
                && ({
                    let elem = &self.variant;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
                && ({
                    let elem = &self.url;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
                && ({
                    let elem = &self.treeinfo;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
                && ({
                    let elem = &self.initrd;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
                && ({
                    let elem = &self.kernel;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
                && ({
                    let elem = &self.boot_iso;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
        };
        if empty {
            writer.write_event(Event::Empty(xml_start))?;
        } else {
            writer.write_event(Event::Start(xml_start))?;
            {
                let elem = &self.variant;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.url;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.treeinfo;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.initrd;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.kernel;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.boot_iso;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            writer.write_event(Event::End(BytesEnd::new("tree")))?;
        }
        Ok(())
    }
}
impl Tree {
    pub fn from_xml(node: &roxmltree::Node) -> Result<Self> {
        let mut builder = Self::builder();
        if let Some(val) = node.attribute("arch") {
            builder.arch(Archnamesorall::from_str(val)?)?;
        }
        for child in node.children() {
            match child.tag_name().name() {
                "variant" if Variant::from_xml(&child).is_ok() => {
                    builder.variant(Some(Variant::from_xml(&child)?))?;
                }
                "url" if Url::from_xml(&child).is_ok() => {
                    builder.url(Some(Url::from_xml(&child)?))?;
                }
                "treeinfo" if Treeinfo::from_xml(&child).is_ok() => {
                    builder.treeinfo(Some(Treeinfo::from_xml(&child)?))?;
                }
                "initrd" if Initrd::from_xml(&child).is_ok() => {
                    builder.initrd(Some(Initrd::from_xml(&child)?))?;
                }
                "kernel" if Kernel::from_xml(&child).is_ok() => {
                    builder.kernel(Some(Kernel::from_xml(&child)?))?;
                }
                "boot-iso" if BootIso::from_xml(&child).is_ok() => {
                    builder.boot_iso(Some(BootIso::from_xml(&child)?))?;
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
impl core::fmt::Display for Tree {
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
///`<tree/>` builder
#[derive(Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct TreeBuilder {
    ///The target hardware architecture of this tree
    pub arch: Option<Archnamesorall>,
    ///The OS variant for this tree
    pub variant: Option<Variant>,
    ///The URL to this installation tree
    pub url: Option<Url>,
    ///Treeinfo metadata for tree identification
    pub treeinfo: Option<Treeinfo>,
    ///Path to the initrd within the tree
    pub initrd: Option<Initrd>,
    ///Path to the kernel within the tree
    pub kernel: Option<Kernel>,
    ///Path to the boot ISO within the tree
    pub boot_iso: Option<BootIso>,
}
impl TreeBuilder {
    ///The target hardware architecture of this tree
    pub fn arch<T>(&mut self, arch: T) -> Result<&mut Self>
    where
        T: TryInto<Archnamesorall>,
        Error: From<<T as TryInto<Archnamesorall>>::Error>,
    {
        self.arch = Some(arch.try_into()?);
        Ok(self)
    }
    ///The OS variant for this tree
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
    ///The URL to this installation tree
    pub fn url<T>(&mut self, url: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<Url>,
        Error: From<<T as TryInto<Url>>::Error>,
    {
        self.url = if let Some(url) = url { Some(url.try_into()?) } else { None };
        Ok(self)
    }
    ///Treeinfo metadata for tree identification
    pub fn treeinfo<T>(&mut self, treeinfo: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<Treeinfo>,
        Error: From<<T as TryInto<Treeinfo>>::Error>,
    {
        self.treeinfo = if let Some(treeinfo) = treeinfo {
            Some(treeinfo.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///Path to the initrd within the tree
    pub fn initrd<T>(&mut self, initrd: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<Initrd>,
        Error: From<<T as TryInto<Initrd>>::Error>,
    {
        self.initrd = if let Some(initrd) = initrd {
            Some(initrd.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///Path to the kernel within the tree
    pub fn kernel<T>(&mut self, kernel: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<Kernel>,
        Error: From<<T as TryInto<Kernel>>::Error>,
    {
        self.kernel = if let Some(kernel) = kernel {
            Some(kernel.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///Path to the boot ISO within the tree
    pub fn boot_iso<T>(&mut self, boot_iso: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<BootIso>,
        Error: From<<T as TryInto<BootIso>>::Error>,
    {
        self.boot_iso = if let Some(boot_iso) = boot_iso {
            Some(boot_iso.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    /**
            Attempt to build [`Tree`].

            If the element is not valid, an error is returned.
            */
    pub fn build(&self) -> Result<Tree> {
        let arch = Clone::clone(
            self.arch.as_ref().ok_or(Error::BuilderMissingField("tree", "arch"))?,
        );
        let variant = Clone::clone(&self.variant);
        let url = Clone::clone(&self.url);
        let treeinfo = Clone::clone(&self.treeinfo);
        let initrd = Clone::clone(&self.initrd);
        let kernel = Clone::clone(&self.kernel);
        let boot_iso = Clone::clone(&self.boot_iso);
        Ok(Tree {
            arch,
            variant,
            url,
            treeinfo,
            initrd,
            kernel,
            boot_iso,
        })
    }
}
