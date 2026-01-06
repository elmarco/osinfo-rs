use crate::{Error, Result, ToXml};
use std::str::FromStr;
///Bus type value
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum BusTypeChoice {
    ///ISA bus
    Isa,
    ///PCI bus
    Pci,
    ///USB bus
    Usb,
    ///Xen paravirtualized bus
    Xen,
    ///PS/2 bus
    Ps2,
}
impl ToXml for BusTypeChoice {
    type Builder = BusTypeChoiceBuilder;
    fn to_xml<W>(&self, writer: &mut quick_xml::Writer<W>) -> Result<()>
    where
        W: std::io::Write,
    {
        use quick_xml::events::{BytesEnd, BytesStart, BytesText, Event};
        match self {
            Self::Isa => {
                writer.write_event(Event::Text(BytesText::new("isa")))?;
            }
            Self::Pci => {
                writer.write_event(Event::Text(BytesText::new("pci")))?;
            }
            Self::Usb => {
                writer.write_event(Event::Text(BytesText::new("usb")))?;
            }
            Self::Xen => {
                writer.write_event(Event::Text(BytesText::new("xen")))?;
            }
            Self::Ps2 => {
                writer.write_event(Event::Text(BytesText::new("ps2")))?;
            }
        }
        Ok(())
    }
}
impl core::fmt::Display for BusTypeChoice {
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
impl BusTypeChoice {
    pub fn from_xml(
        node: &roxmltree::Node,
        from_child: &mut Option<roxmltree::Node>,
    ) -> Result<BusTypeChoice> {
        let mut builder = BusTypeChoice::builder();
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
                            "isa" => {
                                builder.isa()?;
                            }
                            "pci" => {
                                builder.pci()?;
                            }
                            "ps2" => {
                                builder.ps2()?;
                            }
                            "usb" => {
                                builder.usb()?;
                            }
                            "xen" => {
                                builder.xen()?;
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
            Self::Isa => {}
            Self::Pci => {}
            Self::Usb => {}
            Self::Xen => {}
            Self::Ps2 => {}
        }
        Ok(())
    }
    pub fn is_empty(&self) -> bool {
        self.to_string().is_empty()
    }
}
impl FromStr for BusTypeChoice {
    type Err = Error;
    fn from_str(s: &str) -> Result<Self> {
        let mut builder = Self::builder();
        match s {
            "isa" => {
                builder.isa()?;
            }
            "pci" => {
                builder.pci()?;
            }
            "ps2" => {
                builder.ps2()?;
            }
            "usb" => {
                builder.usb()?;
            }
            "xen" => {
                builder.xen()?;
            }
            other => {
                dbg!(other);
            }
        }
        builder.build()
    }
}
#[derive(Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct BusTypeChoiceBuilder {
    ///ISA bus
    isa: Option<()>,
    ///PCI bus
    pci: Option<()>,
    ///USB bus
    usb: Option<()>,
    ///Xen paravirtualized bus
    xen: Option<()>,
    ///PS/2 bus
    ps2: Option<()>,
}
impl BusTypeChoiceBuilder {
    ///ISA bus
    pub fn isa(&mut self) -> Result<&mut Self> {
        self.isa = Some(());
        Ok(self)
    }
    ///PCI bus
    pub fn pci(&mut self) -> Result<&mut Self> {
        self.pci = Some(());
        Ok(self)
    }
    ///USB bus
    pub fn usb(&mut self) -> Result<&mut Self> {
        self.usb = Some(());
        Ok(self)
    }
    ///Xen paravirtualized bus
    pub fn xen(&mut self) -> Result<&mut Self> {
        self.xen = Some(());
        Ok(self)
    }
    ///PS/2 bus
    pub fn ps2(&mut self) -> Result<&mut Self> {
        self.ps2 = Some(());
        Ok(self)
    }
    pub fn build(&self) -> Result<BusTypeChoice> {
        if self.isa.is_some() {
            return Ok(BusTypeChoice::Isa);
        }
        if self.pci.is_some() {
            return Ok(BusTypeChoice::Pci);
        }
        if self.usb.is_some() {
            return Ok(BusTypeChoice::Usb);
        }
        if self.xen.is_some() {
            return Ok(BusTypeChoice::Xen);
        }
        if self.ps2.is_some() {
            return Ok(BusTypeChoice::Ps2);
        }
        Err(Error::BuilderVariant("BusTypeChoice"))
    }
}
