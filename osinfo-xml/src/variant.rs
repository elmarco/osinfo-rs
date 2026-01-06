//!A variant of an operating system (e.g. Server, Workstation)
use crate::{Error, Result, ToXml};
use std::str::FromStr;
pub mod name;
use name::Name;
///`<variant/>` element
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Variant {
    ///Unique identifier for the variant
    pub id: String,
    ///The name of this variant
    pub names: Vec<Name>,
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
        let empty = {
            true
                && ({
                    let elem = &self.names;
                    elem.iter().all(|elem| false)
                })
        };
        if empty {
            writer.write_event(Event::Empty(xml_start))?;
        } else {
            writer.write_event(Event::Start(xml_start))?;
            {
                let elem = &self.names;
                for elem in elem {
                    elem.to_xml(writer)?;
                }
            }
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
                "name" if Name::from_xml(&child).is_ok() => {
                    builder.name(Name::from_xml(&child)?)?;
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
    ///Unique identifier for the variant
    pub id: Option<String>,
    ///The name of this variant
    pub names: Vec<Name>,
}
impl VariantBuilder {
    ///Unique identifier for the variant
    pub fn id<T>(&mut self, id: T) -> Result<&mut Self>
    where
        T: TryInto<String>,
        Error: From<<T as TryInto<String>>::Error>,
    {
        self.id = Some(id.try_into()?);
        Ok(self)
    }
    ///The name of this variant
    pub fn name<T>(&mut self, name: T) -> Result<&mut Self>
    where
        T: TryInto<Name>,
        Error: From<<T as TryInto<Name>>::Error>,
    {
        self.names.push(name.try_into()?);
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
        let names = if self.names.is_empty() {
            return Err(Error::BuilderMissingField("variant", "names"));
        } else {
            Clone::clone(&self.names)
        };
        Ok(Variant { id, names })
    }
}
