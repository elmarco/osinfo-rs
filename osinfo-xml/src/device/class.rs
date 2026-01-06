//!The device class
use crate::{Error, Result, ToXml};
use std::str::FromStr;
pub mod class_choice;
use class_choice::ClassChoice;
///`<class/>` element
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Class {
    ///Device class value
    pub class_choice: ClassChoice,
}
impl ToXml for Class {
    type Builder = ClassBuilder;
    fn to_xml<W>(&self, writer: &mut quick_xml::Writer<W>) -> Result<()>
    where
        W: std::io::Write,
    {
        use quick_xml::events::{Event, BytesStart, BytesEnd, BytesText};
        let mut xml_start = BytesStart::new("class");
        {
            let elem = &self.class_choice;
            elem.to_xml_attr(&mut xml_start)?;
        }
        let empty = {
            true
                && ({
                    let elem = &self.class_choice;
                    elem.is_empty()
                })
        };
        if empty {
            writer.write_event(Event::Empty(xml_start))?;
        } else {
            writer.write_event(Event::Start(xml_start))?;
            {
                let elem = &self.class_choice;
                elem.to_xml(writer)?;
            }
            writer.write_event(Event::End(BytesEnd::new("class")))?;
        }
        Ok(())
    }
}
impl Class {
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
        if let Ok(val) = ClassChoice::from_xml(node, child) {
            builder.class_choice(val)?;
        }
        builder.build()
    }
}
impl core::fmt::Display for Class {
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
///`<class/>` builder
#[derive(Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct ClassBuilder {
    ///Device class value
    pub class_choice: Option<ClassChoice>,
}
impl ClassBuilder {
    ///Device class value
    pub fn class_choice<T>(&mut self, class_choice: T) -> Result<&mut Self>
    where
        T: TryInto<ClassChoice>,
        Error: From<<T as TryInto<ClassChoice>>::Error>,
    {
        self.class_choice = Some(class_choice.try_into()?);
        Ok(self)
    }
    /**
            Attempt to build [`Class`].

            If the element is not valid, an error is returned.
            */
    pub fn build(&self) -> Result<Class> {
        let class_choice = Clone::clone(
            self
                .class_choice
                .as_ref()
                .ok_or(Error::BuilderMissingField("class", "class_choice"))?,
        );
        Ok(Class { class_choice })
    }
}
