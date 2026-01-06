use crate::{Error, Result, ToXml};
use std::str::FromStr;
///Template source
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TemplateChoice {
    AnyElement(crate::AnyElement),
    ///Template from URI
    Variant0 {
        ///URI for install script template
        uri: String,
    },
}
impl ToXml for TemplateChoice {
    type Builder = TemplateChoiceBuilder;
    fn to_xml<W>(&self, writer: &mut quick_xml::Writer<W>) -> Result<()>
    where
        W: std::io::Write,
    {
        use quick_xml::events::{BytesEnd, BytesStart, BytesText, Event};
        match self {
            Self::AnyElement(any_element) => {
                let elem = any_element;
                {
                    let elem = any_element;
                    elem.to_xml(writer)?;
                }
            }
            Self::Variant0 { uri } => {}
        }
        Ok(())
    }
}
impl core::fmt::Display for TemplateChoice {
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
impl TemplateChoice {
    pub fn from_xml(
        node: &roxmltree::Node,
        from_child: &mut Option<roxmltree::Node>,
    ) -> Result<TemplateChoice> {
        let mut builder = TemplateChoice::builder();
        if let Some(val) = node.attribute("uri") {
            builder.uri(val)?;
        }
        loop {
            let Some(child) = from_child else {
                break;
            };
            match child.node_type() {
                roxmltree::NodeType::Element => {
                    match child.tag_name().name() {
                        _ if child.is_element() => {
                            builder.any_element(crate::AnyElement::from_xml(&child)?)?;
                        }
                        _ => {}
                    }
                }
                roxmltree::NodeType::Text => {
                    if let Some(val) = child.text() {
                        match val {
                            _ => {}
                        }
                    }
                }
                _ => {}
            }
            *from_child = child.next_sibling();
        }
        builder.build()
    }
    pub fn to_xml_attr(
        &self,
        xml_start: &mut quick_xml::events::BytesStart<'_>,
    ) -> Result<()> {
        match self {
            Self::AnyElement(any_element) => {
                let elem = any_element;
            }
            Self::Variant0 { uri } => {
                let elem = uri;
                {
                    let elem = uri;
                    xml_start
                        .push_attribute((
                            &b"uri"[..],
                            quick_xml::escape::escape(&elem.to_string()).as_bytes(),
                        ));
                }
            }
        }
        Ok(())
    }
    pub fn is_empty(&self) -> bool {
        self.to_string().is_empty()
    }
}
#[derive(Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct TemplateChoiceBuilder {
    ///URI for install script template
    uri: Option<String>,
    empty: Option<()>,
    any_element: Option<crate::AnyElement>,
}
impl TemplateChoiceBuilder {
    ///URI for install script template
    pub fn uri<T>(&mut self, uri: T) -> Result<&mut Self>
    where
        T: TryInto<String>,
        Error: From<<T as TryInto<String>>::Error>,
    {
        self.uri = Some(uri.try_into()?);
        Ok(self)
    }
    pub fn empty(&mut self) -> Result<&mut Self> {
        self.empty = Some(());
        Ok(self)
    }
    pub fn any_element<T>(&mut self, any_element: T) -> Result<&mut Self>
    where
        T: TryInto<crate::AnyElement>,
        Error: From<<T as TryInto<crate::AnyElement>>::Error>,
    {
        self.any_element = Some(any_element.try_into()?);
        Ok(self)
    }
    pub fn build(&self) -> Result<TemplateChoice> {
        if self.uri.is_some() && self.empty.is_some() {
            return Ok(TemplateChoice::Variant0 {
                uri: Clone::clone(self.uri.as_ref().unwrap()).into(),
            });
        }
        if self.any_element.is_some() {
            return Ok(
                TemplateChoice::AnyElement(
                    Clone::clone(&self.any_element.as_ref().unwrap()),
                ),
            );
        }
        Err(Error::BuilderVariant("TemplateChoice"))
    }
}
