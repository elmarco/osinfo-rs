use crate::{Error, Result, ToXml};
use std::str::FromStr;
use crate::archnames::Archnames;
///CPU architecture name or 'all' for any architecture
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Archnamesorall {
    ///Applies to all architectures
    All,
    ///CPU architecture name
    Archnames(Archnames),
}
impl ToXml for Archnamesorall {
    type Builder = ArchnamesorallBuilder;
    fn to_xml<W>(&self, writer: &mut quick_xml::Writer<W>) -> Result<()>
    where
        W: std::io::Write,
    {
        use quick_xml::events::{BytesEnd, BytesStart, BytesText, Event};
        match self {
            Self::All => {
                writer.write_event(Event::Text(BytesText::new("all")))?;
            }
            Self::Archnames(archnames) => {
                let elem = archnames;
                {
                    let elem = archnames;
                    elem.to_xml(writer)?;
                }
            }
        }
        Ok(())
    }
}
impl core::fmt::Display for Archnamesorall {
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
impl Archnamesorall {
    pub fn from_xml(
        node: &roxmltree::Node,
        from_child: &mut Option<roxmltree::Node>,
    ) -> Result<Archnamesorall> {
        let mut builder = Archnamesorall::builder();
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
                            "all" => {
                                builder.all()?;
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
        let child = &mut node.first_child();
        if let Ok(val) = Archnames::from_xml(node, child) {
            builder.archnames(val)?;
        }
        builder.build()
    }
    pub fn to_xml_attr(
        &self,
        xml_start: &mut quick_xml::events::BytesStart<'_>,
    ) -> Result<()> {
        match self {
            Self::All => {}
            Self::Archnames(archnames) => {
                let elem = archnames;
                {
                    let elem = archnames;
                    elem.to_xml_attr(xml_start)?;
                }
            }
        }
        Ok(())
    }
    pub fn is_empty(&self) -> bool {
        self.to_string().is_empty()
    }
}
impl FromStr for Archnamesorall {
    type Err = Error;
    fn from_str(s: &str) -> Result<Self> {
        let mut builder = Self::builder();
        match s {
            "all" => {
                builder.all()?;
            }
            val if Archnames::from_str(val).is_ok() => {
                let val: Archnames = Archnames::from_str(val).unwrap();
                builder.archnames(val)?;
            }
            other => {
                dbg!(other);
            }
        }
        builder.build()
    }
}
#[derive(Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct ArchnamesorallBuilder {
    ///Applies to all architectures
    all: Option<()>,
    ///CPU architecture name
    archnames: Option<Archnames>,
}
impl ArchnamesorallBuilder {
    ///Applies to all architectures
    pub fn all(&mut self) -> Result<&mut Self> {
        self.all = Some(());
        Ok(self)
    }
    ///CPU architecture name
    pub fn archnames<T>(&mut self, archnames: T) -> Result<&mut Self>
    where
        T: TryInto<Archnames>,
        Error: From<<T as TryInto<Archnames>>::Error>,
    {
        self.archnames = Some(archnames.try_into()?);
        Ok(self)
    }
    pub fn build(&self) -> Result<Archnamesorall> {
        if self.all.is_some() {
            return Ok(Archnamesorall::All);
        }
        if self.archnames.is_some() {
            return Ok(
                Archnamesorall::Archnames(
                    Clone::clone(&self.archnames.as_ref().unwrap()),
                ),
            );
        }
        Err(Error::BuilderVariant("Archnamesorall"))
    }
}
