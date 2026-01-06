//!Reference to an install script
use crate::{Error, Result, ToXml};
use std::str::FromStr;
///`<script/>` element
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Script {
    ///Reference to the install script identifier
    pub id: crate::ConstrainedString<
        0usize,
        18446744073709551615usize,
        crate::RegexPattern0,
    >,
}
impl ToXml for Script {
    type Builder = ScriptBuilder;
    fn to_xml<W>(&self, writer: &mut quick_xml::Writer<W>) -> Result<()>
    where
        W: std::io::Write,
    {
        use quick_xml::events::{Event, BytesStart, BytesEnd, BytesText};
        let mut xml_start = BytesStart::new("script");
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
            writer.write_event(Event::End(BytesEnd::new("script")))?;
        }
        Ok(())
    }
}
impl Script {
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
impl core::fmt::Display for Script {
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
///`<script/>` builder
#[derive(Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct ScriptBuilder {
    ///Reference to the install script identifier
    pub id: Option<
        crate::ConstrainedString<0usize, 18446744073709551615usize, crate::RegexPattern0>,
    >,
}
impl ScriptBuilder {
    ///Reference to the install script identifier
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
    /**
            Attempt to build [`Script`].

            If the element is not valid, an error is returned.
            */
    pub fn build(&self) -> Result<Script> {
        let id = Clone::clone(
            self.id.as_ref().ok_or(Error::BuilderMissingField("script", "id"))?,
        );
        Ok(Script { id })
    }
}
