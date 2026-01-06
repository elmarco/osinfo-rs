use crate::{Error, Result, ToXml};
use std::str::FromStr;
///Disk image format
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Imageformats {
    ///QEMU Copy-On-Write version 2 format
    Qcow2,
    ///Raw disk image format
    Raw,
    ///Hyper-V virtual hard disk format
    Vhdx,
    ///VMware virtual disk format
    Vmdk,
    ///Container disk format
    Containerdisk,
}
impl ToXml for Imageformats {
    type Builder = ImageformatsBuilder;
    fn to_xml<W>(&self, writer: &mut quick_xml::Writer<W>) -> Result<()>
    where
        W: std::io::Write,
    {
        use quick_xml::events::{BytesEnd, BytesStart, BytesText, Event};
        match self {
            Self::Qcow2 => {
                writer.write_event(Event::Text(BytesText::new("qcow2")))?;
            }
            Self::Raw => {
                writer.write_event(Event::Text(BytesText::new("raw")))?;
            }
            Self::Vhdx => {
                writer.write_event(Event::Text(BytesText::new("vhdx")))?;
            }
            Self::Vmdk => {
                writer.write_event(Event::Text(BytesText::new("vmdk")))?;
            }
            Self::Containerdisk => {
                writer.write_event(Event::Text(BytesText::new("containerdisk")))?;
            }
        }
        Ok(())
    }
}
impl core::fmt::Display for Imageformats {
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
impl Imageformats {
    pub fn from_xml(
        node: &roxmltree::Node,
        from_child: &mut Option<roxmltree::Node>,
    ) -> Result<Imageformats> {
        let mut builder = Imageformats::builder();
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
                            "containerdisk" => {
                                builder.containerdisk()?;
                            }
                            "qcow2" => {
                                builder.qcow2()?;
                            }
                            "raw" => {
                                builder.raw()?;
                            }
                            "vhdx" => {
                                builder.vhdx()?;
                            }
                            "vmdk" => {
                                builder.vmdk()?;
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
            Self::Qcow2 => {}
            Self::Raw => {}
            Self::Vhdx => {}
            Self::Vmdk => {}
            Self::Containerdisk => {}
        }
        Ok(())
    }
    pub fn is_empty(&self) -> bool {
        self.to_string().is_empty()
    }
}
impl FromStr for Imageformats {
    type Err = Error;
    fn from_str(s: &str) -> Result<Self> {
        let mut builder = Self::builder();
        match s {
            "containerdisk" => {
                builder.containerdisk()?;
            }
            "qcow2" => {
                builder.qcow2()?;
            }
            "raw" => {
                builder.raw()?;
            }
            "vhdx" => {
                builder.vhdx()?;
            }
            "vmdk" => {
                builder.vmdk()?;
            }
            other => {
                dbg!(other);
            }
        }
        builder.build()
    }
}
#[derive(Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct ImageformatsBuilder {
    ///QEMU Copy-On-Write version 2 format
    qcow2: Option<()>,
    ///Raw disk image format
    raw: Option<()>,
    ///Hyper-V virtual hard disk format
    vhdx: Option<()>,
    ///VMware virtual disk format
    vmdk: Option<()>,
    ///Container disk format
    containerdisk: Option<()>,
}
impl ImageformatsBuilder {
    ///QEMU Copy-On-Write version 2 format
    pub fn qcow2(&mut self) -> Result<&mut Self> {
        self.qcow2 = Some(());
        Ok(self)
    }
    ///Raw disk image format
    pub fn raw(&mut self) -> Result<&mut Self> {
        self.raw = Some(());
        Ok(self)
    }
    ///Hyper-V virtual hard disk format
    pub fn vhdx(&mut self) -> Result<&mut Self> {
        self.vhdx = Some(());
        Ok(self)
    }
    ///VMware virtual disk format
    pub fn vmdk(&mut self) -> Result<&mut Self> {
        self.vmdk = Some(());
        Ok(self)
    }
    ///Container disk format
    pub fn containerdisk(&mut self) -> Result<&mut Self> {
        self.containerdisk = Some(());
        Ok(self)
    }
    pub fn build(&self) -> Result<Imageformats> {
        if self.qcow2.is_some() {
            return Ok(Imageformats::Qcow2);
        }
        if self.raw.is_some() {
            return Ok(Imageformats::Raw);
        }
        if self.vhdx.is_some() {
            return Ok(Imageformats::Vhdx);
        }
        if self.vmdk.is_some() {
            return Ok(Imageformats::Vmdk);
        }
        if self.containerdisk.is_some() {
            return Ok(Imageformats::Containerdisk);
        }
        Err(Error::BuilderVariant("Imageformats"))
    }
}
