//!Required or recommended resources for a guest OS
use crate::{Error, Result, ToXml};
use std::str::FromStr;
pub mod maximum;
use maximum::Maximum;
pub mod minimum;
use minimum::Minimum;
pub mod network_install;
use network_install::NetworkInstall;
pub mod recommended;
use recommended::Recommended;
use crate::archnamesorall::Archnamesorall;
use crate::bool::Bool;
///`<resources/>` element
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Resources {
    ///The target hardware architecture these resources apply to
    pub arch: Archnamesorall,
    ///Whether to inherit resources from derived OS
    pub inherit: Option<Bool>,
    ///Resources needed for network-based installation
    pub network_install: Option<NetworkInstall>,
    ///Minimum resources required to run the OS
    pub minimum: Option<Minimum>,
    ///Recommended resources for optimal performance
    pub recommended: Option<Recommended>,
    ///Maximum resources supported by the OS
    pub maximum: Option<Maximum>,
}
impl ToXml for Resources {
    type Builder = ResourcesBuilder;
    fn to_xml<W>(&self, writer: &mut quick_xml::Writer<W>) -> Result<()>
    where
        W: std::io::Write,
    {
        use quick_xml::events::{Event, BytesStart, BytesEnd, BytesText};
        let mut xml_start = BytesStart::new("resources");
        {
            let elem = &self.arch;
            xml_start
                .push_attribute((
                    &b"arch"[..],
                    quick_xml::escape::escape(&elem.to_string()).as_bytes(),
                ));
        }
        {
            let elem = &self.inherit;
            if let Some(elem) = elem {
                xml_start
                    .push_attribute((
                        &b"inherit"[..],
                        quick_xml::escape::escape(&elem.to_string()).as_bytes(),
                    ));
            }
        }
        let empty = {
            true
                && ({
                    let elem = &self.network_install;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
                && ({
                    let elem = &self.minimum;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
                && ({
                    let elem = &self.recommended;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
                && ({
                    let elem = &self.maximum;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
        };
        if empty {
            writer.write_event(Event::Empty(xml_start))?;
        } else {
            writer.write_event(Event::Start(xml_start))?;
            {
                let elem = &self.network_install;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.minimum;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.recommended;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.maximum;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            writer.write_event(Event::End(BytesEnd::new("resources")))?;
        }
        Ok(())
    }
}
impl Resources {
    pub fn from_xml(node: &roxmltree::Node) -> Result<Self> {
        let mut builder = Self::builder();
        if let Some(val) = node.attribute("arch") {
            builder.arch(Archnamesorall::from_str(val)?)?;
        }
        if let Some(val) = node.attribute("inherit") {
            builder.inherit(Some(Bool::from_str(val)?))?;
        }
        for child in node.children() {
            match child.tag_name().name() {
                "network-install" if NetworkInstall::from_xml(&child).is_ok() => {
                    builder.network_install(Some(NetworkInstall::from_xml(&child)?))?;
                }
                "minimum" if Minimum::from_xml(&child).is_ok() => {
                    builder.minimum(Some(Minimum::from_xml(&child)?))?;
                }
                "recommended" if Recommended::from_xml(&child).is_ok() => {
                    builder.recommended(Some(Recommended::from_xml(&child)?))?;
                }
                "maximum" if Maximum::from_xml(&child).is_ok() => {
                    builder.maximum(Some(Maximum::from_xml(&child)?))?;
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
impl core::fmt::Display for Resources {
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
///`<resources/>` builder
#[derive(Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct ResourcesBuilder {
    ///The target hardware architecture these resources apply to
    pub arch: Option<Archnamesorall>,
    ///Whether to inherit resources from derived OS
    pub inherit: Option<Bool>,
    ///Resources needed for network-based installation
    pub network_install: Option<NetworkInstall>,
    ///Minimum resources required to run the OS
    pub minimum: Option<Minimum>,
    ///Recommended resources for optimal performance
    pub recommended: Option<Recommended>,
    ///Maximum resources supported by the OS
    pub maximum: Option<Maximum>,
}
impl ResourcesBuilder {
    ///The target hardware architecture these resources apply to
    pub fn arch<T>(&mut self, arch: T) -> Result<&mut Self>
    where
        T: TryInto<Archnamesorall>,
        Error: From<<T as TryInto<Archnamesorall>>::Error>,
    {
        self.arch = Some(arch.try_into()?);
        Ok(self)
    }
    ///Whether to inherit resources from derived OS
    pub fn inherit<T>(&mut self, inherit: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<Bool>,
        Error: From<<T as TryInto<Bool>>::Error>,
    {
        self.inherit = if let Some(inherit) = inherit {
            Some(inherit.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///Resources needed for network-based installation
    pub fn network_install<T>(&mut self, network_install: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<NetworkInstall>,
        Error: From<<T as TryInto<NetworkInstall>>::Error>,
    {
        self.network_install = if let Some(network_install) = network_install {
            Some(network_install.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///Minimum resources required to run the OS
    pub fn minimum<T>(&mut self, minimum: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<Minimum>,
        Error: From<<T as TryInto<Minimum>>::Error>,
    {
        self.minimum = if let Some(minimum) = minimum {
            Some(minimum.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///Recommended resources for optimal performance
    pub fn recommended<T>(&mut self, recommended: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<Recommended>,
        Error: From<<T as TryInto<Recommended>>::Error>,
    {
        self.recommended = if let Some(recommended) = recommended {
            Some(recommended.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///Maximum resources supported by the OS
    pub fn maximum<T>(&mut self, maximum: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<Maximum>,
        Error: From<<T as TryInto<Maximum>>::Error>,
    {
        self.maximum = if let Some(maximum) = maximum {
            Some(maximum.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    /**
            Attempt to build [`Resources`].

            If the element is not valid, an error is returned.
            */
    pub fn build(&self) -> Result<Resources> {
        let arch = Clone::clone(
            self.arch.as_ref().ok_or(Error::BuilderMissingField("resources", "arch"))?,
        );
        let inherit = Clone::clone(&self.inherit);
        let network_install = Clone::clone(&self.network_install);
        let minimum = Clone::clone(&self.minimum);
        let recommended = Clone::clone(&self.recommended);
        let maximum = Clone::clone(&self.maximum);
        Ok(Resources {
            arch,
            inherit,
            network_install,
            minimum,
            recommended,
            maximum,
        })
    }
}
