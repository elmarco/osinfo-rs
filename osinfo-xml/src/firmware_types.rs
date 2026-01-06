use crate::{Error, Result, ToXml};
use std::str::FromStr;
///Firmware type choice
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum FirmwareTypes {
    ///Traditional BIOS firmware
    Bios,
    ///UEFI firmware
    Efi,
}
impl ToXml for FirmwareTypes {
    type Builder = FirmwareTypesBuilder;
    fn to_xml<W>(&self, writer: &mut quick_xml::Writer<W>) -> Result<()>
    where
        W: std::io::Write,
    {
        use quick_xml::events::{BytesEnd, BytesStart, BytesText, Event};
        match self {
            Self::Bios => {
                writer.write_event(Event::Text(BytesText::new("bios")))?;
            }
            Self::Efi => {
                writer.write_event(Event::Text(BytesText::new("efi")))?;
            }
        }
        Ok(())
    }
}
impl core::fmt::Display for FirmwareTypes {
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
impl FirmwareTypes {
    pub fn from_xml(
        node: &roxmltree::Node,
        from_child: &mut Option<roxmltree::Node>,
    ) -> Result<FirmwareTypes> {
        let mut builder = FirmwareTypes::builder();
        loop {
            let Some(child) = from_child else {
                break;
            };
            match child.node_type() {
                roxmltree::NodeType::Element => {
                    match child.tag_name().name() {
                        _ => {}
                    }
                }
                roxmltree::NodeType::Text => {
                    if let Some(val) = child.text() {
                        match val {
                            "bios" => {
                                builder.bios()?;
                            }
                            "efi" => {
                                builder.efi()?;
                            }
                            _ => {}
                        }
                    }
                }
                _ => {}
            }
            *from_child = child.next_sibling();
            if let Ok(build) = builder.build() {
                return Ok(build);
            }
        }
        builder.build()
    }
    pub fn to_xml_attr(
        &self,
        xml_start: &mut quick_xml::events::BytesStart<'_>,
    ) -> Result<()> {
        match self {
            Self::Bios => {}
            Self::Efi => {}
        }
        Ok(())
    }
    pub fn is_empty(&self) -> bool {
        self.to_string().is_empty()
    }
}
impl FromStr for FirmwareTypes {
    type Err = Error;
    fn from_str(s: &str) -> Result<Self> {
        let mut builder = Self::builder();
        match s {
            "bios" => {
                builder.bios()?;
            }
            "efi" => {
                builder.efi()?;
            }
            other => {
                dbg!(other);
            }
        }
        builder.build()
    }
}
#[derive(Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct FirmwareTypesBuilder {
    ///Traditional BIOS firmware
    bios: Option<()>,
    ///UEFI firmware
    efi: Option<()>,
}
impl FirmwareTypesBuilder {
    ///Traditional BIOS firmware
    pub fn bios(&mut self) -> Result<&mut Self> {
        self.bios = Some(());
        Ok(self)
    }
    ///UEFI firmware
    pub fn efi(&mut self) -> Result<&mut Self> {
        self.efi = Some(());
        Ok(self)
    }
    pub fn build(&self) -> Result<FirmwareTypes> {
        if self.bios.is_some() {
            return Ok(FirmwareTypes::Bios);
        }
        if self.efi.is_some() {
            return Ok(FirmwareTypes::Efi);
        }
        Err(Error::BuilderVariant("FirmwareTypes"))
    }
}
