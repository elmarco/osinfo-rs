//!List of devices associated with an OS or platform
use crate::{Error, Result, ToXml};
use std::str::FromStr;
pub mod device;
use device::Device;
///`<devices/>` element
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Devices {
    ///Reference to a device
    pub devices: Vec<Device>,
}
impl ToXml for Devices {
    type Builder = DevicesBuilder;
    fn to_xml<W>(&self, writer: &mut quick_xml::Writer<W>) -> Result<()>
    where
        W: std::io::Write,
    {
        use quick_xml::events::{Event, BytesStart, BytesEnd, BytesText};
        let mut xml_start = BytesStart::new("devices");
        let empty = {
            true
                && ({
                    let elem = &self.devices;
                    elem.iter().all(|elem| false)
                })
        };
        if empty {
            writer.write_event(Event::Empty(xml_start))?;
        } else {
            writer.write_event(Event::Start(xml_start))?;
            {
                let elem = &self.devices;
                for elem in elem {
                    elem.to_xml(writer)?;
                }
            }
            writer.write_event(Event::End(BytesEnd::new("devices")))?;
        }
        Ok(())
    }
}
impl Devices {
    pub fn from_xml(node: &roxmltree::Node) -> Result<Self> {
        let mut builder = Self::builder();
        for child in node.children() {
            match child.tag_name().name() {
                "device" if Device::from_xml(&child).is_ok() => {
                    builder.device(Device::from_xml(&child)?)?;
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
impl core::fmt::Display for Devices {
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
///`<devices/>` builder
#[derive(Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct DevicesBuilder {
    ///Reference to a device
    pub devices: Vec<Device>,
}
impl DevicesBuilder {
    ///Reference to a device
    pub fn device<T>(&mut self, device: T) -> Result<&mut Self>
    where
        T: TryInto<Device>,
        Error: From<<T as TryInto<Device>>::Error>,
    {
        self.devices.push(device.try_into()?);
        Ok(self)
    }
    /**
            Attempt to build [`Devices`].

            If the element is not valid, an error is returned.
            */
    pub fn build(&self) -> Result<Devices> {
        let devices = Clone::clone(&self.devices);
        Ok(Devices { devices })
    }
}
