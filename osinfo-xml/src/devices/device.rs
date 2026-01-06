//!Reference to a device
use crate::{Error, Result, ToXml};
use std::str::FromStr;
pub mod driver;
use driver::Driver;
use crate::bool::Bool;
///`<device/>` element
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Device {
    ///Reference to the device identifier
    pub id: crate::ConstrainedString<
        0usize,
        18446744073709551615usize,
        crate::RegexPattern0,
    >,
    ///Whether the device is supported
    pub supported: Option<Bool>,
    ///Driver name for the device
    pub driver: Option<Driver>,
}
impl ToXml for Device {
    type Builder = DeviceBuilder;
    fn to_xml<W>(&self, writer: &mut quick_xml::Writer<W>) -> Result<()>
    where
        W: std::io::Write,
    {
        use quick_xml::events::{Event, BytesStart, BytesEnd, BytesText};
        let mut xml_start = BytesStart::new("device");
        {
            let elem = &self.id;
            xml_start
                .push_attribute((
                    &b"id"[..],
                    quick_xml::escape::escape(&elem.to_string()).as_bytes(),
                ));
        }
        {
            let elem = &self.supported;
            if let Some(elem) = elem {
                xml_start
                    .push_attribute((
                        &b"supported"[..],
                        quick_xml::escape::escape(&elem.to_string()).as_bytes(),
                    ));
            }
        }
        let empty = {
            true
                && ({
                    let elem = &self.driver;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
        };
        if empty {
            writer.write_event(Event::Empty(xml_start))?;
        } else {
            writer.write_event(Event::Start(xml_start))?;
            {
                let elem = &self.driver;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            writer.write_event(Event::End(BytesEnd::new("device")))?;
        }
        Ok(())
    }
}
impl Device {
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
        if let Some(val) = node.attribute("supported") {
            builder.supported(Some(Bool::from_str(val)?))?;
        }
        for child in node.children() {
            match child.tag_name().name() {
                "driver" if Driver::from_xml(&child).is_ok() => {
                    builder.driver(Some(Driver::from_xml(&child)?))?;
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
impl core::fmt::Display for Device {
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
///`<device/>` builder
#[derive(Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct DeviceBuilder {
    ///Reference to the device identifier
    pub id: Option<
        crate::ConstrainedString<0usize, 18446744073709551615usize, crate::RegexPattern0>,
    >,
    ///Whether the device is supported
    pub supported: Option<Bool>,
    ///Driver name for the device
    pub driver: Option<Driver>,
}
impl DeviceBuilder {
    ///Reference to the device identifier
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
    ///Whether the device is supported
    pub fn supported<T>(&mut self, supported: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<Bool>,
        Error: From<<T as TryInto<Bool>>::Error>,
    {
        self.supported = if let Some(supported) = supported {
            Some(supported.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///Driver name for the device
    pub fn driver<T>(&mut self, driver: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<Driver>,
        Error: From<<T as TryInto<Driver>>::Error>,
    {
        self.driver = if let Some(driver) = driver {
            Some(driver.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    /**
            Attempt to build [`Device`].

            If the element is not valid, an error is returned.
            */
    pub fn build(&self) -> Result<Device> {
        let id = Clone::clone(
            self.id.as_ref().ok_or(Error::BuilderMissingField("device", "id"))?,
        );
        let supported = Clone::clone(&self.supported);
        let driver = Clone::clone(&self.driver);
        Ok(Device { id, supported, driver })
    }
}
