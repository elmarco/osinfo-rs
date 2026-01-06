//!The codename of this product
use crate::{Error, Result, ToXml};
use std::str::FromStr;
///`<codename/>` element
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Codename {
    ///Codename string
    pub value: String,
}
impl ToXml for Codename {
    type Builder = CodenameBuilder;
    fn to_xml<W>(&self, writer: &mut quick_xml::Writer<W>) -> Result<()>
    where
        W: std::io::Write,
    {
        use quick_xml::events::{Event, BytesStart, BytesEnd, BytesText};
        let mut xml_start = BytesStart::new("codename");
        let empty = {
            true
                && ({
                    let elem = &self.value;
                    false
                })
        };
        if empty {
            writer.write_event(Event::Empty(xml_start))?;
        } else {
            writer.write_event(Event::Start(xml_start))?;
            {
                let elem = &self.value;
                writer.write_event(Event::Text(BytesText::new(&elem.to_string())))?;
            }
            writer.write_event(Event::End(BytesEnd::new("codename")))?;
        }
        Ok(())
    }
}
impl Codename {
    pub fn from_xml(node: &roxmltree::Node) -> Result<Self> {
        let mut builder = Self::builder();
        for child in node.children() {
            match child.tag_name().name() {
                _ => continue,
            }
        }
        if let Some(val) = node.text() {
            match val {
                _ => {
                    builder.value(val)?;
                }
            }
        }
        builder.build()
    }
}
impl core::fmt::Display for Codename {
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
///`<codename/>` builder
#[derive(Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct CodenameBuilder {
    ///Codename string
    pub value: Option<String>,
}
impl CodenameBuilder {
    ///Codename string
    pub fn value<T>(&mut self, value: T) -> Result<&mut Self>
    where
        T: TryInto<String>,
        Error: From<<T as TryInto<String>>::Error>,
    {
        self.value = Some(value.try_into()?);
        Ok(self)
    }
    /**
            Attempt to build [`Codename`].

            If the element is not valid, an error is returned.
            */
    pub fn build(&self) -> Result<Codename> {
        let value = Clone::clone(
            self.value.as_ref().ok_or(Error::BuilderMissingField("codename", "value"))?,
        );
        Ok(Codename { value })
    }
}
