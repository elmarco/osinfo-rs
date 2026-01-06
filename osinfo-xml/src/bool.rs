use crate::{Error, Result, ToXml};
use std::str::FromStr;
///Boolean value
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Bool {
    ///Boolean data (true or false)
    Value(
        crate::ConstrainedString<0usize, 18446744073709551615usize, crate::RegexPattern4>,
    ),
    Empty,
}
impl ToXml for Bool {
    type Builder = BoolBuilder;
    fn to_xml<W>(&self, writer: &mut quick_xml::Writer<W>) -> Result<()>
    where
        W: std::io::Write,
    {
        use quick_xml::events::{BytesEnd, BytesStart, BytesText, Event};
        match self {
            Self::Value(value) => {
                let elem = value;
                {
                    let elem = value;
                    writer.write_event(Event::Text(BytesText::new(&elem.to_string())))?;
                }
            }
            Self::Empty => {}
        }
        Ok(())
    }
}
impl core::fmt::Display for Bool {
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
impl Bool {
    pub fn from_xml(
        node: &roxmltree::Node,
        from_child: &mut Option<roxmltree::Node>,
    ) -> Result<Bool> {
        let mut builder = Bool::builder();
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
                            val if val
                                .parse::<
                                    crate::ConstrainedString<
                                        0usize,
                                        18446744073709551615usize,
                                        crate::RegexPattern4,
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
                                                    crate::RegexPattern4,
                                                >,
                                            >()
                                            .map_err(|e| Error::ParseError("value", Box::new(e)))?,
                                    )?;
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
        builder.build()
    }
    pub fn to_xml_attr(
        &self,
        xml_start: &mut quick_xml::events::BytesStart<'_>,
    ) -> Result<()> {
        match self {
            Self::Value(value) => {
                let elem = value;
            }
            Self::Empty => {}
        }
        Ok(())
    }
    pub fn is_empty(&self) -> bool {
        self.to_string().is_empty()
    }
}
impl FromStr for Bool {
    type Err = Error;
    fn from_str(s: &str) -> Result<Self> {
        let mut builder = Self::builder();
        match s {
            "" => {
                builder.empty()?;
            }
            val if val
                .parse::<
                    crate::ConstrainedString<
                        0usize,
                        18446744073709551615usize,
                        crate::RegexPattern4,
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
                                    crate::RegexPattern4,
                                >,
                            >()
                            .map_err(|e| Error::ParseError("value", Box::new(e)))?,
                    )?;
            }
            other => {
                dbg!(other);
            }
        }
        builder.build()
    }
}
#[derive(Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct BoolBuilder {
    ///Boolean data (true or false)
    value: Option<
        crate::ConstrainedString<0usize, 18446744073709551615usize, crate::RegexPattern4>,
    >,
    empty: Option<()>,
}
impl BoolBuilder {
    ///Boolean data (true or false)
    pub fn value<T>(&mut self, value: T) -> Result<&mut Self>
    where
        T: TryInto<
            crate::ConstrainedString<
                0usize,
                18446744073709551615usize,
                crate::RegexPattern4,
            >,
        >,
        Error: From<
            <T as TryInto<
                crate::ConstrainedString<
                    0usize,
                    18446744073709551615usize,
                    crate::RegexPattern4,
                >,
            >>::Error,
        >,
    {
        self.value = Some(value.try_into()?);
        Ok(self)
    }
    pub fn empty(&mut self) -> Result<&mut Self> {
        self.empty = Some(());
        Ok(self)
    }
    pub fn build(&self) -> Result<Bool> {
        if self.value.is_some() {
            return Ok(Bool::Value(Clone::clone(&self.value.as_ref().unwrap())));
        }
        if self.empty.is_some() {
            return Ok(Bool::Empty);
        }
        Ok(Bool::Empty)
    }
}
