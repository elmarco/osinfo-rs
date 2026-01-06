//!The required height (in pixels) of the avatar
use crate::{Error, Result, ToXml};
use std::str::FromStr;
///`<height/>` element
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Height {
    ///Numeric value
    pub value: crate::ConstrainedString<
        0usize,
        18446744073709551615usize,
        crate::RegexPattern6,
    >,
}
impl ToXml for Height {
    type Builder = HeightBuilder;
    fn to_xml<W>(&self, writer: &mut quick_xml::Writer<W>) -> Result<()>
    where
        W: std::io::Write,
    {
        use quick_xml::events::{Event, BytesStart, BytesEnd, BytesText};
        let mut xml_start = BytesStart::new("height");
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
            writer.write_event(Event::End(BytesEnd::new("height")))?;
        }
        Ok(())
    }
}
impl Height {
    pub fn from_xml(node: &roxmltree::Node) -> Result<Self> {
        let mut builder = Self::builder();
        for child in node.children() {
            match child.tag_name().name() {
                _ => continue,
            }
        }
        if let Some(val) = node.text() {
            match val {
                val if val
                    .parse::<
                        crate::ConstrainedString<
                            0usize,
                            18446744073709551615usize,
                            crate::RegexPattern6,
                        >,
                    >()
                    .is_ok() => {
                    builder
                        .value(
                            val
                                .parse::<
                                    crate::ConstrainedString<
                                        0usize,
                                        18446744073709551615usize,
                                        crate::RegexPattern6,
                                    >,
                                >()
                                .map_err(|e| Error::ParseError("value", Box::new(e)))?,
                        )?;
                }
                _ => {}
            }
        }
        builder.build()
    }
}
impl core::fmt::Display for Height {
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
///`<height/>` builder
#[derive(Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct HeightBuilder {
    ///Numeric value
    pub value: Option<
        crate::ConstrainedString<0usize, 18446744073709551615usize, crate::RegexPattern6>,
    >,
}
impl HeightBuilder {
    ///Numeric value
    pub fn value<T>(&mut self, value: T) -> Result<&mut Self>
    where
        T: TryInto<
            crate::ConstrainedString<
                0usize,
                18446744073709551615usize,
                crate::RegexPattern6,
            >,
        >,
        Error: From<
            <T as TryInto<
                crate::ConstrainedString<
                    0usize,
                    18446744073709551615usize,
                    crate::RegexPattern6,
                >,
            >>::Error,
        >,
    {
        self.value = Some(value.try_into()?);
        Ok(self)
    }
    /**
            Attempt to build [`Height`].

            If the element is not valid, an error is returned.
            */
    pub fn build(&self) -> Result<Height> {
        let value = Clone::clone(
            self.value.as_ref().ok_or(Error::BuilderMissingField("height", "value"))?,
        );
        Ok(Height { value })
    }
}
