//!The bus type of the device
use crate::{Error, Result, ToXml};
use std::str::FromStr;
pub mod bus_type_choice;
use bus_type_choice::BusTypeChoice;
///`<bus-type/>` element
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BusType {
    ///Bus type value
    pub bus_type_choice: BusTypeChoice,
}
impl ToXml for BusType {
    type Builder = BusTypeBuilder;
    fn to_xml<W>(&self, writer: &mut quick_xml::Writer<W>) -> Result<()>
    where
        W: std::io::Write,
    {
        use quick_xml::events::{Event, BytesStart, BytesEnd, BytesText};
        let mut xml_start = BytesStart::new("bus-type");
        {
            let elem = &self.bus_type_choice;
            elem.to_xml_attr(&mut xml_start)?;
        }
        let empty = {
            true
                && ({
                    let elem = &self.bus_type_choice;
                    elem.is_empty()
                })
        };
        if empty {
            writer.write_event(Event::Empty(xml_start))?;
        } else {
            writer.write_event(Event::Start(xml_start))?;
            {
                let elem = &self.bus_type_choice;
                elem.to_xml(writer)?;
            }
            writer.write_event(Event::End(BytesEnd::new("bus-type")))?;
        }
        Ok(())
    }
}
impl BusType {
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
        if let Ok(val) = BusTypeChoice::from_xml(node, child) {
            builder.bus_type_choice(val)?;
        }
        builder.build()
    }
}
impl core::fmt::Display for BusType {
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
///`<bus-type/>` builder
#[derive(Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct BusTypeBuilder {
    ///Bus type value
    pub bus_type_choice: Option<BusTypeChoice>,
}
impl BusTypeBuilder {
    ///Bus type value
    pub fn bus_type_choice<T>(&mut self, bus_type_choice: T) -> Result<&mut Self>
    where
        T: TryInto<BusTypeChoice>,
        Error: From<<T as TryInto<BusTypeChoice>>::Error>,
    {
        self.bus_type_choice = Some(bus_type_choice.try_into()?);
        Ok(self)
    }
    /**
            Attempt to build [`BusType`].

            If the element is not valid, an error is returned.
            */
    pub fn build(&self) -> Result<BusType> {
        let bus_type_choice = Clone::clone(
            self
                .bus_type_choice
                .as_ref()
                .ok_or(Error::BuilderMissingField("bus-type", "bus_type_choice"))?,
        );
        Ok(BusType { bus_type_choice })
    }
}
