//!The OS variant for this media
use crate::{Error, Result, ToXml};
use std::str::FromStr;
///`<variant/>` element
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Variant {
    ///Reference to the variant identifier
    pub id: String,
}
impl ToXml for Variant {
    type Builder = VariantBuilder;
    fn to_xml<W>(&self, writer: &mut quick_xml::Writer<W>) -> Result<()>
    where
        W: std::io::Write,
    {
        use quick_xml::events::{Event, BytesStart, BytesEnd, BytesText};
        let mut xml_start = BytesStart::new("variant");
        {
            let elem = &self.id;
            xml_start
                .push_attribute((
                    &b"id"[..],
                    quick_xml::escape::escape(&elem.to_string()).as_bytes(),
                ));
        }
        let empty = { true };
        if empty {
            writer.write_event(Event::Empty(xml_start))?;
        } else {
            writer.write_event(Event::Start(xml_start))?;
            writer.write_event(Event::End(BytesEnd::new("variant")))?;
        }
        Ok(())
    }
}
impl Variant {
    pub fn from_xml(node: &roxmltree::Node) -> Result<Self> {
        let mut builder = Self::builder();
        if let Some(val) = node.attribute("id") {
            builder.id(val)?;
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
impl core::fmt::Display for Variant {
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
///`<variant/>` builder
#[derive(Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct VariantBuilder {
    ///Reference to the variant identifier
    pub id: Option<String>,
}
impl VariantBuilder {
    ///Reference to the variant identifier
    pub fn id<T>(&mut self, id: T) -> Result<&mut Self>
    where
        T: TryInto<String>,
        Error: From<<T as TryInto<String>>::Error>,
    {
        self.id = Some(id.try_into()?);
        Ok(self)
    }
    /**
            Attempt to build [`Variant`].

            If the element is not valid, an error is returned.
            */
    pub fn build(&self) -> Result<Variant> {
        let id = Clone::clone(
            self.id.as_ref().ok_or(Error::BuilderMissingField("variant", "id"))?,
        );
        Ok(Variant { id })
    }
}
