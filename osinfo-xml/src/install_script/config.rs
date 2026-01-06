//!Configuration parameters for the install script
use crate::{Error, Result, ToXml};
use std::str::FromStr;
pub mod param;
use param::Param;
///`<config/>` element
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Config {
    ///A configuration parameter
    pub params: Vec<Param>,
}
impl ToXml for Config {
    type Builder = ConfigBuilder;
    fn to_xml<W>(&self, writer: &mut quick_xml::Writer<W>) -> Result<()>
    where
        W: std::io::Write,
    {
        use quick_xml::events::{Event, BytesStart, BytesEnd, BytesText};
        let mut xml_start = BytesStart::new("config");
        let empty = {
            true
                && ({
                    let elem = &self.params;
                    elem.iter().all(|elem| false)
                })
        };
        if empty {
            writer.write_event(Event::Empty(xml_start))?;
        } else {
            writer.write_event(Event::Start(xml_start))?;
            {
                let elem = &self.params;
                for elem in elem {
                    elem.to_xml(writer)?;
                }
            }
            writer.write_event(Event::End(BytesEnd::new("config")))?;
        }
        Ok(())
    }
}
impl Config {
    pub fn from_xml(node: &roxmltree::Node) -> Result<Self> {
        let mut builder = Self::builder();
        for child in node.children() {
            match child.tag_name().name() {
                "param" if Param::from_xml(&child).is_ok() => {
                    builder.param(Param::from_xml(&child)?)?;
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
impl core::fmt::Display for Config {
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
///`<config/>` builder
#[derive(Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct ConfigBuilder {
    ///A configuration parameter
    pub params: Vec<Param>,
}
impl ConfigBuilder {
    ///A configuration parameter
    pub fn param<T>(&mut self, param: T) -> Result<&mut Self>
    where
        T: TryInto<Param>,
        Error: From<<T as TryInto<Param>>::Error>,
    {
        self.params.push(param.try_into()?);
        Ok(self)
    }
    /**
            Attempt to build [`Config`].

            If the element is not valid, an error is returned.
            */
    pub fn build(&self) -> Result<Config> {
        let params = if self.params.is_empty() {
            return Err(Error::BuilderMissingField("config", "params"));
        } else {
            Clone::clone(&self.params)
        };
        Ok(Config { params })
    }
}
