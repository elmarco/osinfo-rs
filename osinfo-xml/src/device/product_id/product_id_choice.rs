use crate::{Error, Result, ToXml};
use std::str::FromStr;
///Product ID value (hexadecimal)
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ProductIdChoice {
    ///Hexadecimal identifier
    Value(String),
}
impl ToXml for ProductIdChoice {
    type Builder = ProductIdChoiceBuilder;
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
        }
        Ok(())
    }
}
impl core::fmt::Display for ProductIdChoice {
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
impl ProductIdChoice {
    pub fn from_xml(
        node: &roxmltree::Node,
        from_child: &mut Option<roxmltree::Node>,
    ) -> Result<ProductIdChoice> {
        let mut builder = ProductIdChoice::builder();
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
                            _ => {
                                builder.value(val)?;
                            }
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
        }
        Ok(())
    }
    pub fn is_empty(&self) -> bool {
        self.to_string().is_empty()
    }
}
impl FromStr for ProductIdChoice {
    type Err = Error;
    fn from_str(s: &str) -> Result<Self> {
        let mut builder = Self::builder();
        match s {
            val => {
                builder.value(val)?;
            }
        }
        builder.build()
    }
}
#[derive(Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct ProductIdChoiceBuilder {
    ///Hexadecimal identifier
    value: Option<String>,
}
impl ProductIdChoiceBuilder {
    ///Hexadecimal identifier
    pub fn value<T>(&mut self, value: T) -> Result<&mut Self>
    where
        T: TryInto<String>,
        Error: From<<T as TryInto<String>>::Error>,
    {
        self.value = Some(value.try_into()?);
        Ok(self)
    }
    pub fn build(&self) -> Result<ProductIdChoice> {
        if self.value.is_some() {
            return Ok(
                ProductIdChoice::Value(Clone::clone(&self.value.as_ref().unwrap())),
            );
        }
        Err(Error::BuilderVariant("ProductIdChoice"))
    }
}
