//!OS data map to translate generic osinfo values to OS-specific data
use crate::{Error, Result, ToXml};
use std::str::FromStr;
pub mod entry;
use entry::Entry;
///`<datamap/>` element
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Datamap {
    ///Unique identifier for the datamap
    pub id: crate::ConstrainedString<
        0usize,
        18446744073709551615usize,
        crate::RegexPattern0,
    >,
    ///A mapping entry from input value to output value
    pub entries: Vec<Entry>,
}
impl ToXml for Datamap {
    type Builder = DatamapBuilder;
    fn to_xml<W>(&self, writer: &mut quick_xml::Writer<W>) -> Result<()>
    where
        W: std::io::Write,
    {
        use quick_xml::events::{Event, BytesStart, BytesEnd, BytesText};
        let mut xml_start = BytesStart::new("datamap");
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
                    let elem = &self.entries;
                    elem.iter().all(|elem| false)
                })
        };
        if empty {
            writer.write_event(Event::Empty(xml_start))?;
        } else {
            writer.write_event(Event::Start(xml_start))?;
            {
                let elem = &self.entries;
                for elem in elem {
                    elem.to_xml(writer)?;
                }
            }
            writer.write_event(Event::End(BytesEnd::new("datamap")))?;
        }
        Ok(())
    }
}
impl Datamap {
    pub fn from_xml(node: &roxmltree::Node) -> Result<Self> {
        let mut builder = Self::builder();
        if let Some(val) = node.attribute("id") {
            builder
                .id(
                    val
                        .parse::<
                            crate::ConstrainedString<
                                0usize,
                                18446744073709551615usize,
                                crate::RegexPattern0,
                            >,
                        >()
                        .map_err(|e| Error::ParseError("id", Box::new(e)))?,
                )?;
        }
        for child in node.children() {
            match child.tag_name().name() {
                "entry" if Entry::from_xml(&child).is_ok() => {
                    builder.entry(Entry::from_xml(&child)?)?;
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
impl core::fmt::Display for Datamap {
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
///`<datamap/>` builder
#[derive(Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct DatamapBuilder {
    ///Unique identifier for the datamap
    pub id: Option<
        crate::ConstrainedString<0usize, 18446744073709551615usize, crate::RegexPattern0>,
    >,
    ///A mapping entry from input value to output value
    pub entries: Vec<Entry>,
}
impl DatamapBuilder {
    ///Unique identifier for the datamap
    pub fn id<T>(&mut self, id: T) -> Result<&mut Self>
    where
        T: TryInto<
            crate::ConstrainedString<
                0usize,
                18446744073709551615usize,
                crate::RegexPattern0,
            >,
        >,
        Error: From<
            <T as TryInto<
                crate::ConstrainedString<
                    0usize,
                    18446744073709551615usize,
                    crate::RegexPattern0,
                >,
            >>::Error,
        >,
    {
        self.id = Some(id.try_into()?);
        Ok(self)
    }
    ///A mapping entry from input value to output value
    pub fn entry<T>(&mut self, entry: T) -> Result<&mut Self>
    where
        T: TryInto<Entry>,
        Error: From<<T as TryInto<Entry>>::Error>,
    {
        self.entries.push(entry.try_into()?);
        Ok(self)
    }
    /**
            Attempt to build [`Datamap`].

            If the element is not valid, an error is returned.
            */
    pub fn build(&self) -> Result<Datamap> {
        let id = Clone::clone(
            self.id.as_ref().ok_or(Error::BuilderMissingField("datamap", "id"))?,
        );
        let entries = if self.entries.is_empty() {
            return Err(Error::BuilderMissingField("datamap", "entries"));
        } else {
            Clone::clone(&self.entries)
        };
        Ok(Datamap { id, entries })
    }
}
