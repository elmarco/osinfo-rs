//!Device driver for an operating system
use crate::{Error, Result, ToXml};
use std::str::FromStr;
pub mod device;
use device::Device;
pub mod file;
use file::File;
use crate::archnames::Archnames;
use crate::bool::Bool;
///`<driver/>` element
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Driver {
    ///The target hardware architecture of the driver
    pub arch: Archnames,
    ///The location of the driver as a URL
    pub location: String,
    ///Whether the driver can be pre-installed during OS installation
    pub pre_installable: Option<Bool>,
    ///Whether the driver is digitally signed
    pub signed: Option<Bool>,
    ///Priority of the driver (higher values preferred)
    pub priority: Option<
        crate::ConstrainedString<0usize, 18446744073709551615usize, crate::RegexPattern6>,
    >,
    ///Driver file under the location
    pub files: Vec<File>,
    ///Device supported by this driver
    pub devices: Vec<Device>,
}
impl ToXml for Driver {
    type Builder = DriverBuilder;
    fn to_xml<W>(&self, writer: &mut quick_xml::Writer<W>) -> Result<()>
    where
        W: std::io::Write,
    {
        use quick_xml::events::{Event, BytesStart, BytesEnd, BytesText};
        let mut xml_start = BytesStart::new("driver");
        {
            let elem = &self.arch;
            xml_start
                .push_attribute((
                    &b"arch"[..],
                    quick_xml::escape::escape(&elem.to_string()).as_bytes(),
                ));
        }
        {
            let elem = &self.location;
            xml_start
                .push_attribute((
                    &b"location"[..],
                    quick_xml::escape::escape(&elem.to_string()).as_bytes(),
                ));
        }
        {
            let elem = &self.pre_installable;
            if let Some(elem) = elem {
                xml_start
                    .push_attribute((
                        &b"pre-installable"[..],
                        quick_xml::escape::escape(&elem.to_string()).as_bytes(),
                    ));
            }
        }
        {
            let elem = &self.signed;
            if let Some(elem) = elem {
                xml_start
                    .push_attribute((
                        &b"signed"[..],
                        quick_xml::escape::escape(&elem.to_string()).as_bytes(),
                    ));
            }
        }
        {
            let elem = &self.priority;
            if let Some(elem) = elem {
                xml_start
                    .push_attribute((
                        &b"priority"[..],
                        quick_xml::escape::escape(&elem.to_string()).as_bytes(),
                    ));
            }
        }
        let empty = {
            true
                && ({
                    let elem = &self.files;
                    elem.iter().all(|elem| false)
                })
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
                let elem = &self.files;
                for elem in elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.devices;
                for elem in elem {
                    elem.to_xml(writer)?;
                }
            }
            writer.write_event(Event::End(BytesEnd::new("driver")))?;
        }
        Ok(())
    }
}
impl Driver {
    pub fn from_xml(node: &roxmltree::Node) -> Result<Self> {
        let mut builder = Self::builder();
        if let Some(val) = node.attribute("arch") {
            builder.arch(Archnames::from_str(val)?)?;
        }
        if let Some(val) = node.attribute("location") {
            builder.location(val)?;
        }
        if let Some(val) = node.attribute("pre-installable") {
            builder.pre_installable(Some(Bool::from_str(val)?))?;
        }
        if let Some(val) = node.attribute("signed") {
            builder.signed(Some(Bool::from_str(val)?))?;
        }
        if let Some(val) = node.attribute("priority") {
            builder
                .priority(
                    Some(
                        val
                            .parse::<
                                crate::ConstrainedString<
                                    0usize,
                                    18446744073709551615usize,
                                    crate::RegexPattern6,
                                >,
                            >()
                            .map_err(|e| Error::ParseError("priority", Box::new(e)))?,
                    ),
                )?;
        }
        for child in node.children() {
            match child.tag_name().name() {
                "file" if File::from_xml(&child).is_ok() => {
                    builder.file(File::from_xml(&child)?)?;
                }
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
impl core::fmt::Display for Driver {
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
///`<driver/>` builder
#[derive(Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct DriverBuilder {
    ///The target hardware architecture of the driver
    pub arch: Option<Archnames>,
    ///The location of the driver as a URL
    pub location: Option<String>,
    ///Whether the driver can be pre-installed during OS installation
    pub pre_installable: Option<Bool>,
    ///Whether the driver is digitally signed
    pub signed: Option<Bool>,
    ///Priority of the driver (higher values preferred)
    pub priority: Option<
        crate::ConstrainedString<0usize, 18446744073709551615usize, crate::RegexPattern6>,
    >,
    ///Driver file under the location
    pub files: Vec<File>,
    ///Device supported by this driver
    pub devices: Vec<Device>,
}
impl DriverBuilder {
    ///The target hardware architecture of the driver
    pub fn arch<T>(&mut self, arch: T) -> Result<&mut Self>
    where
        T: TryInto<Archnames>,
        Error: From<<T as TryInto<Archnames>>::Error>,
    {
        self.arch = Some(arch.try_into()?);
        Ok(self)
    }
    ///The location of the driver as a URL
    pub fn location<T>(&mut self, location: T) -> Result<&mut Self>
    where
        T: TryInto<String>,
        Error: From<<T as TryInto<String>>::Error>,
    {
        self.location = Some(location.try_into()?);
        Ok(self)
    }
    ///Whether the driver can be pre-installed during OS installation
    pub fn pre_installable<T>(&mut self, pre_installable: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<Bool>,
        Error: From<<T as TryInto<Bool>>::Error>,
    {
        self.pre_installable = if let Some(pre_installable) = pre_installable {
            Some(pre_installable.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///Whether the driver is digitally signed
    pub fn signed<T>(&mut self, signed: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<Bool>,
        Error: From<<T as TryInto<Bool>>::Error>,
    {
        self.signed = if let Some(signed) = signed {
            Some(signed.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///Priority of the driver (higher values preferred)
    pub fn priority<T>(&mut self, priority: Option<T>) -> Result<&mut Self>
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
        self.priority = if let Some(priority) = priority {
            Some(priority.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///Driver file under the location
    pub fn file<T>(&mut self, file: T) -> Result<&mut Self>
    where
        T: TryInto<File>,
        Error: From<<T as TryInto<File>>::Error>,
    {
        self.files.push(file.try_into()?);
        Ok(self)
    }
    ///Device supported by this driver
    pub fn device<T>(&mut self, device: T) -> Result<&mut Self>
    where
        T: TryInto<Device>,
        Error: From<<T as TryInto<Device>>::Error>,
    {
        self.devices.push(device.try_into()?);
        Ok(self)
    }
    /**
            Attempt to build [`Driver`].

            If the element is not valid, an error is returned.
            */
    pub fn build(&self) -> Result<Driver> {
        let arch = Clone::clone(
            self.arch.as_ref().ok_or(Error::BuilderMissingField("driver", "arch"))?,
        );
        let location = Clone::clone(
            self
                .location
                .as_ref()
                .ok_or(Error::BuilderMissingField("driver", "location"))?,
        );
        let pre_installable = Clone::clone(&self.pre_installable);
        let signed = Clone::clone(&self.signed);
        let priority = Clone::clone(&self.priority);
        let files = Clone::clone(&self.files);
        let devices = if self.devices.is_empty() {
            return Err(Error::BuilderMissingField("driver", "devices"));
        } else {
            Clone::clone(&self.devices)
        };
        Ok(Driver {
            arch,
            location,
            pre_installable,
            signed,
            priority,
            files,
            devices,
        })
    }
}
