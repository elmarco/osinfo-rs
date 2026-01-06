//!A mapping entry from input value to output value
use crate::{Error, Result, ToXml};
use std::str::FromStr;
///`<entry/>` element
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Entry {
    ///The input value to be mapped
    pub inval: String,
    ///The output value after mapping
    pub outval: String,
}
impl ToXml for Entry {
    type Builder = EntryBuilder;
    fn to_xml<W>(&self, writer: &mut quick_xml::Writer<W>) -> Result<()>
    where
        W: std::io::Write,
    {
        use quick_xml::events::{Event, BytesStart, BytesEnd, BytesText};
        let mut xml_start = BytesStart::new("entry");
        {
            let elem = &self.inval;
            xml_start
                .push_attribute((
                    &b"inval"[..],
                    quick_xml::escape::escape(&elem.to_string()).as_bytes(),
                ));
        }
        {
            let elem = &self.outval;
            xml_start
                .push_attribute((
                    &b"outval"[..],
                    quick_xml::escape::escape(&elem.to_string()).as_bytes(),
                ));
        }
        let empty = { true };
        if empty {
            writer.write_event(Event::Empty(xml_start))?;
        } else {
            writer.write_event(Event::Start(xml_start))?;
            writer.write_event(Event::End(BytesEnd::new("entry")))?;
        }
        Ok(())
    }
}
impl Entry {
    pub fn from_xml(node: &roxmltree::Node) -> Result<Self> {
        let mut builder = Self::builder();
        if let Some(val) = node.attribute("inval") {
            builder.inval(val)?;
        }
        if let Some(val) = node.attribute("outval") {
            builder.outval(val)?;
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
impl core::fmt::Display for Entry {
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
///`<entry/>` builder
#[derive(Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct EntryBuilder {
    ///The input value to be mapped
    pub inval: Option<String>,
    ///The output value after mapping
    pub outval: Option<String>,
}
impl EntryBuilder {
    ///The input value to be mapped
    pub fn inval<T>(&mut self, inval: T) -> Result<&mut Self>
    where
        T: TryInto<String>,
        Error: From<<T as TryInto<String>>::Error>,
    {
        self.inval = Some(inval.try_into()?);
        Ok(self)
    }
    ///The output value after mapping
    pub fn outval<T>(&mut self, outval: T) -> Result<&mut Self>
    where
        T: TryInto<String>,
        Error: From<<T as TryInto<String>>::Error>,
    {
        self.outval = Some(outval.try_into()?);
        Ok(self)
    }
    /**
            Attempt to build [`Entry`].

            If the element is not valid, an error is returned.
            */
    pub fn build(&self) -> Result<Entry> {
        let inval = Clone::clone(
            self.inval.as_ref().ok_or(Error::BuilderMissingField("entry", "inval"))?,
        );
        let outval = Clone::clone(
            self.outval.as_ref().ok_or(Error::BuilderMissingField("entry", "outval"))?,
        );
        Ok(Entry { inval, outval })
    }
}
