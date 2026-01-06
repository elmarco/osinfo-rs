//!A firmware representation used to boot a guest operating system
use crate::{Error, Result, ToXml};
use std::str::FromStr;
use crate::archnames::Archnames;
use crate::bool::Bool;
use crate::firmware_types::FirmwareTypes;
///`<firmware/>` element
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Firmware {
    ///The target hardware architecture of this firmware
    pub arch: Archnames,
    ///The firmware type
    pub r#type: FirmwareTypes,
    ///Whether this firmware type is supported
    pub supported: Option<Bool>,
}
impl ToXml for Firmware {
    type Builder = FirmwareBuilder;
    fn to_xml<W>(&self, writer: &mut quick_xml::Writer<W>) -> Result<()>
    where
        W: std::io::Write,
    {
        use quick_xml::events::{Event, BytesStart, BytesEnd, BytesText};
        let mut xml_start = BytesStart::new("firmware");
        {
            let elem = &self.arch;
            xml_start
                .push_attribute((
                    &b"arch"[..],
                    quick_xml::escape::escape(&elem.to_string()).as_bytes(),
                ));
        }
        {
            let elem = &self.r#type;
            xml_start
                .push_attribute((
                    &b"type"[..],
                    quick_xml::escape::escape(&elem.to_string()).as_bytes(),
                ));
        }
        {
            let elem = &self.supported;
            if let Some(elem) = elem {
                xml_start
                    .push_attribute((
                        &b"supported"[..],
                        quick_xml::escape::escape(&elem.to_string()).as_bytes(),
                    ));
            }
        }
        let empty = { true };
        if empty {
            writer.write_event(Event::Empty(xml_start))?;
        } else {
            writer.write_event(Event::Start(xml_start))?;
            writer.write_event(Event::End(BytesEnd::new("firmware")))?;
        }
        Ok(())
    }
}
impl Firmware {
    pub fn from_xml(node: &roxmltree::Node) -> Result<Self> {
        let mut builder = Self::builder();
        if let Some(val) = node.attribute("arch") {
            builder.arch(Archnames::from_str(val)?)?;
        }
        if let Some(val) = node.attribute("type") {
            builder.r#type(FirmwareTypes::from_str(val)?)?;
        }
        if let Some(val) = node.attribute("supported") {
            builder.supported(Some(Bool::from_str(val)?))?;
        }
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
        builder.build()
    }
}
impl core::fmt::Display for Firmware {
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
///`<firmware/>` builder
#[derive(Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct FirmwareBuilder {
    ///The target hardware architecture of this firmware
    pub arch: Option<Archnames>,
    ///The firmware type
    pub r#type: Option<FirmwareTypes>,
    ///Whether this firmware type is supported
    pub supported: Option<Bool>,
}
impl FirmwareBuilder {
    ///The target hardware architecture of this firmware
    pub fn arch<T>(&mut self, arch: T) -> Result<&mut Self>
    where
        T: TryInto<Archnames>,
        Error: From<<T as TryInto<Archnames>>::Error>,
    {
        self.arch = Some(arch.try_into()?);
        Ok(self)
    }
    ///The firmware type
    pub fn r#type<T>(&mut self, r#type: T) -> Result<&mut Self>
    where
        T: TryInto<FirmwareTypes>,
        Error: From<<T as TryInto<FirmwareTypes>>::Error>,
    {
        self.r#type = Some(r#type.try_into()?);
        Ok(self)
    }
    ///Whether this firmware type is supported
    pub fn supported<T>(&mut self, supported: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<Bool>,
        Error: From<<T as TryInto<Bool>>::Error>,
    {
        self.supported = if let Some(supported) = supported {
            Some(supported.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    /**
            Attempt to build [`Firmware`].

            If the element is not valid, an error is returned.
            */
    pub fn build(&self) -> Result<Firmware> {
        let arch = Clone::clone(
            self.arch.as_ref().ok_or(Error::BuilderMissingField("firmware", "arch"))?,
        );
        let r#type = Clone::clone(
            self.r#type.as_ref().ok_or(Error::BuilderMissingField("firmware", "r#type"))?,
        );
        let supported = Clone::clone(&self.supported);
        Ok(Firmware {
            arch,
            r#type,
            supported,
        })
    }
}
