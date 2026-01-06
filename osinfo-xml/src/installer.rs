//!Installer configuration
use crate::{Error, Result, ToXml};
use std::str::FromStr;
pub mod script;
use script::Script;
///`<installer/>` element
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Installer {
    ///Reference to an install script
    pub scripts: Vec<Script>,
}
impl ToXml for Installer {
    type Builder = InstallerBuilder;
    fn to_xml<W>(&self, writer: &mut quick_xml::Writer<W>) -> Result<()>
    where
        W: std::io::Write,
    {
        use quick_xml::events::{Event, BytesStart, BytesEnd, BytesText};
        let mut xml_start = BytesStart::new("installer");
        let empty = {
            true
                && ({
                    let elem = &self.scripts;
                    elem.iter().all(|elem| false)
                })
        };
        if empty {
            writer.write_event(Event::Empty(xml_start))?;
        } else {
            writer.write_event(Event::Start(xml_start))?;
            {
                let elem = &self.scripts;
                for elem in elem {
                    elem.to_xml(writer)?;
                }
            }
            writer.write_event(Event::End(BytesEnd::new("installer")))?;
        }
        Ok(())
    }
}
impl Installer {
    pub fn from_xml(node: &roxmltree::Node) -> Result<Self> {
        let mut builder = Self::builder();
        for child in node.children() {
            match child.tag_name().name() {
                "script" if Script::from_xml(&child).is_ok() => {
                    builder.script(Script::from_xml(&child)?)?;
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
impl core::fmt::Display for Installer {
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
///`<installer/>` builder
#[derive(Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct InstallerBuilder {
    ///Reference to an install script
    pub scripts: Vec<Script>,
}
impl InstallerBuilder {
    ///Reference to an install script
    pub fn script<T>(&mut self, script: T) -> Result<&mut Self>
    where
        T: TryInto<Script>,
        Error: From<<T as TryInto<Script>>::Error>,
    {
        self.scripts.push(script.try_into()?);
        Ok(self)
    }
    /**
            Attempt to build [`Installer`].

            If the element is not valid, an error is returned.
            */
    pub fn build(&self) -> Result<Installer> {
        let scripts = Clone::clone(&self.scripts);
        Ok(Installer { scripts })
    }
}
