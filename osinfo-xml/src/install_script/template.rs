//!The installation script template
use crate::{Error, Result, ToXml};
use std::str::FromStr;
pub mod template_choice;
use template_choice::TemplateChoice;
///`<template/>` element
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Template {
    ///Template source
    pub template_choice: TemplateChoice,
}
impl ToXml for Template {
    type Builder = TemplateBuilder;
    fn to_xml<W>(&self, writer: &mut quick_xml::Writer<W>) -> Result<()>
    where
        W: std::io::Write,
    {
        use quick_xml::events::{Event, BytesStart, BytesEnd, BytesText};
        let mut xml_start = BytesStart::new("template");
        {
            let elem = &self.template_choice;
            elem.to_xml_attr(&mut xml_start)?;
        }
        let empty = {
            true
                && ({
                    let elem = &self.template_choice;
                    elem.is_empty()
                })
        };
        if empty {
            writer.write_event(Event::Empty(xml_start))?;
        } else {
            writer.write_event(Event::Start(xml_start))?;
            {
                let elem = &self.template_choice;
                elem.to_xml(writer)?;
            }
            writer.write_event(Event::End(BytesEnd::new("template")))?;
        }
        Ok(())
    }
}
impl Template {
    pub fn from_xml(node: &roxmltree::Node) -> Result<Self> {
        let mut builder = Self::builder();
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
        let child = &mut node.first_child();
        if let Ok(val) = TemplateChoice::from_xml(node, child) {
            builder.template_choice(val)?;
        }
        builder.build()
    }
}
impl core::fmt::Display for Template {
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
///`<template/>` builder
#[derive(Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct TemplateBuilder {
    ///Template source
    pub template_choice: Option<TemplateChoice>,
}
impl TemplateBuilder {
    ///Template source
    pub fn template_choice<T>(&mut self, template_choice: T) -> Result<&mut Self>
    where
        T: TryInto<TemplateChoice>,
        Error: From<<T as TryInto<TemplateChoice>>::Error>,
    {
        self.template_choice = Some(template_choice.try_into()?);
        Ok(self)
    }
    /**
            Attempt to build [`Template`].

            If the element is not valid, an error is returned.
            */
    pub fn build(&self) -> Result<Template> {
        let template_choice = Clone::clone(
            self
                .template_choice
                .as_ref()
                .ok_or(Error::BuilderMissingField("template", "template_choice"))?,
        );
        Ok(Template { template_choice })
    }
}
