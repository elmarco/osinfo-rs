//!Root element for osinfo database files
use crate::{Error, Result, ToXml};
use std::str::FromStr;
pub mod choice1;
use choice1::Choice1;
///`<libosinfo/>` element
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Libosinfo {
    ///Database entries (os, platform, device, etc.)
    pub choice1s: Vec<Choice1>,
}
impl ToXml for Libosinfo {
    type Builder = LibosinfoBuilder;
    fn to_xml<W>(&self, writer: &mut quick_xml::Writer<W>) -> Result<()>
    where
        W: std::io::Write,
    {
        use quick_xml::events::{Event, BytesStart, BytesEnd, BytesText};
        let mut xml_start = BytesStart::new("libosinfo");
        xml_start
            .push_attribute((
                &b"version"[..],
                quick_xml::escape::escape("0.0.1").as_bytes(),
            ));
        {
            let elem = &self.choice1s;
            for elem in elem {
                elem.to_xml_attr(&mut xml_start)?;
            }
        }
        let empty = {
            true
                && ({
                    let elem = &self.choice1s;
                    elem.iter().all(|elem| elem.is_empty())
                })
        };
        if empty {
            writer.write_event(Event::Empty(xml_start))?;
        } else {
            writer.write_event(Event::Start(xml_start))?;
            {
                let elem = &self.choice1s;
                for elem in elem {
                    elem.to_xml(writer)?;
                }
            }
            writer.write_event(Event::End(BytesEnd::new("libosinfo")))?;
        }
        Ok(())
    }
}
impl Libosinfo {
    pub fn from_xml(node: &roxmltree::Node) -> Result<Self> {
        let mut builder = Self::builder();
        if matches!(node.attribute("version"), Some("0.0.1")) {
            builder.version()?;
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
        let child = &mut node.first_child();
        loop {
            if let Ok(elem) = Choice1::from_xml(node, child) {
                builder.choice1(elem)?;
            } else {
                break;
            }
        }
        builder.build()
    }
}
impl core::fmt::Display for Libosinfo {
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
///`<libosinfo/>` builder
#[derive(Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct LibosinfoBuilder {
    ///Database format version
    pub version: Option<()>,
    ///Database entries (os, platform, device, etc.)
    pub choice1s: Vec<Choice1>,
}
impl LibosinfoBuilder {
    ///Database format version
    pub fn version(&mut self) -> Result<&mut Self> {
        self.version = Some(());
        Ok(self)
    }
    ///Database entries (os, platform, device, etc.)
    pub fn choice1<T>(&mut self, choice1: T) -> Result<&mut Self>
    where
        T: TryInto<Choice1>,
        Error: From<<T as TryInto<Choice1>>::Error>,
    {
        self.choice1s.push(choice1.try_into()?);
        Ok(self)
    }
    /**
            Attempt to build [`Libosinfo`].

            If the element is not valid, an error is returned.
            */
    pub fn build(&self) -> Result<Libosinfo> {
        let version = Clone::clone(
            self
                .version
                .as_ref()
                .ok_or(Error::BuilderMissingField("libosinfo", "version"))?,
        );
        let choice1s = Clone::clone(&self.choice1s);
        Ok(Libosinfo { choice1s })
    }
}
