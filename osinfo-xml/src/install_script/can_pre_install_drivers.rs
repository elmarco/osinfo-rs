//!Whether drivers can be pre-installed during installation
use crate::{Error, Result, ToXml};
use std::str::FromStr;
use crate::bool::Bool;
///`<can-pre-install-drivers/>` element
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CanPreInstallDrivers {
    ///Boolean value
    pub bool: Bool,
}
impl ToXml for CanPreInstallDrivers {
    type Builder = CanPreInstallDriversBuilder;
    fn to_xml<W>(&self, writer: &mut quick_xml::Writer<W>) -> Result<()>
    where
        W: std::io::Write,
    {
        use quick_xml::events::{Event, BytesStart, BytesEnd, BytesText};
        let mut xml_start = BytesStart::new("can-pre-install-drivers");
        {
            let elem = &self.bool;
            elem.to_xml_attr(&mut xml_start)?;
        }
        let empty = {
            true
                && ({
                    let elem = &self.bool;
                    elem.is_empty()
                })
        };
        if empty {
            writer.write_event(Event::Empty(xml_start))?;
        } else {
            writer.write_event(Event::Start(xml_start))?;
            {
                let elem = &self.bool;
                elem.to_xml(writer)?;
            }
            writer.write_event(Event::End(BytesEnd::new("can-pre-install-drivers")))?;
        }
        Ok(())
    }
}
impl CanPreInstallDrivers {
    pub fn from_xml(node: &roxmltree::Node) -> Result<Self> {
        let mut builder = Self::builder();
        for child in node.children() {
            match child.tag_name().name() {
                _ => continue,
            }
        }
        if let Some(val) = node.text() {
            match val {
                _ => {}
            }
        }
        let child = &mut node.first_child();
        if let Ok(val) = Bool::from_xml(node, child) {
            builder.bool(val)?;
        }
        builder.build()
    }
}
impl core::fmt::Display for CanPreInstallDrivers {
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
///`<can-pre-install-drivers/>` builder
#[derive(Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct CanPreInstallDriversBuilder {
    ///Boolean value
    pub bool: Option<Bool>,
}
impl CanPreInstallDriversBuilder {
    ///Boolean value
    pub fn bool<T>(&mut self, bool: T) -> Result<&mut Self>
    where
        T: TryInto<Bool>,
        Error: From<<T as TryInto<Bool>>::Error>,
    {
        self.bool = Some(bool.try_into()?);
        Ok(self)
    }
    /**
            Attempt to build [`CanPreInstallDrivers`].

            If the element is not valid, an error is returned.
            */
    pub fn build(&self) -> Result<CanPreInstallDrivers> {
        let bool = Clone::clone(
            self
                .bool
                .as_ref()
                .ok_or(Error::BuilderMissingField("can-pre-install-drivers", "bool"))?,
        );
        Ok(CanPreInstallDrivers { bool })
    }
}
