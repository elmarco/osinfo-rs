//!A virtualization deployment representing an OS running on a platform
use crate::{Error, Result, ToXml};
use std::str::FromStr;
pub mod os;
use os::Os;
pub mod platform;
use platform::Platform;
use crate::devices::Devices;
///`<deployment/>` element
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Deployment {
    ///Unique identifier for the deployment
    pub id: crate::ConstrainedString<
        0usize,
        18446744073709551615usize,
        crate::RegexPattern0,
    >,
    ///The operating system to be deployed
    pub os: Os,
    ///The platform to deploy on
    pub platform: Platform,
    ///List of devices associated with an OS or platform
    pub devices: Devices,
}
impl ToXml for Deployment {
    type Builder = DeploymentBuilder;
    fn to_xml<W>(&self, writer: &mut quick_xml::Writer<W>) -> Result<()>
    where
        W: std::io::Write,
    {
        use quick_xml::events::{Event, BytesStart, BytesEnd, BytesText};
        let mut xml_start = BytesStart::new("deployment");
        {
            let elem = &self.id;
            xml_start
                .push_attribute((
                    &b"id"[..],
                    quick_xml::escape::escape(&elem.to_string()).as_bytes(),
                ));
        }
        let empty = {
            true
                && ({
                    let elem = &self.os;
                    false
                })
                && ({
                    let elem = &self.platform;
                    false
                })
                && ({
                    let elem = &self.devices;
                    false
                })
        };
        if empty {
            writer.write_event(Event::Empty(xml_start))?;
        } else {
            writer.write_event(Event::Start(xml_start))?;
            {
                let elem = &self.os;
                elem.to_xml(writer)?;
            }
            {
                let elem = &self.platform;
                elem.to_xml(writer)?;
            }
            {
                let elem = &self.devices;
                elem.to_xml(writer)?;
            }
            writer.write_event(Event::End(BytesEnd::new("deployment")))?;
        }
        Ok(())
    }
}
impl Deployment {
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
        for child in node.children() {
            match child.tag_name().name() {
                "os" if Os::from_xml(&child).is_ok() => {
                    builder.os(Os::from_xml(&child)?)?;
                }
                "platform" if Platform::from_xml(&child).is_ok() => {
                    builder.platform(Platform::from_xml(&child)?)?;
                }
                "devices" if Devices::from_xml(&child).is_ok() => {
                    builder.devices(Devices::from_xml(&child)?)?;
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
impl core::fmt::Display for Deployment {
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
///`<deployment/>` builder
#[derive(Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct DeploymentBuilder {
    ///Unique identifier for the deployment
    pub id: Option<
        crate::ConstrainedString<0usize, 18446744073709551615usize, crate::RegexPattern0>,
    >,
    ///The operating system to be deployed
    pub os: Option<Os>,
    ///The platform to deploy on
    pub platform: Option<Platform>,
    ///List of devices associated with an OS or platform
    pub devices: Option<Devices>,
}
impl DeploymentBuilder {
    ///Unique identifier for the deployment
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
    ///The operating system to be deployed
    pub fn os<T>(&mut self, os: T) -> Result<&mut Self>
    where
        T: TryInto<Os>,
        Error: From<<T as TryInto<Os>>::Error>,
    {
        self.os = Some(os.try_into()?);
        Ok(self)
    }
    ///The platform to deploy on
    pub fn platform<T>(&mut self, platform: T) -> Result<&mut Self>
    where
        T: TryInto<Platform>,
        Error: From<<T as TryInto<Platform>>::Error>,
    {
        self.platform = Some(platform.try_into()?);
        Ok(self)
    }
    ///List of devices associated with an OS or platform
    pub fn devices<T>(&mut self, devices: T) -> Result<&mut Self>
    where
        T: TryInto<Devices>,
        Error: From<<T as TryInto<Devices>>::Error>,
    {
        self.devices = Some(devices.try_into()?);
        Ok(self)
    }
    /**
            Attempt to build [`Deployment`].

            If the element is not valid, an error is returned.
            */
    pub fn build(&self) -> Result<Deployment> {
        let id = Clone::clone(
            self.id.as_ref().ok_or(Error::BuilderMissingField("deployment", "id"))?,
        );
        let os = Clone::clone(
            self.os.as_ref().ok_or(Error::BuilderMissingField("deployment", "os"))?,
        );
        let platform = Clone::clone(
            self
                .platform
                .as_ref()
                .ok_or(Error::BuilderMissingField("deployment", "platform"))?,
        );
        let devices = Clone::clone(
            self
                .devices
                .as_ref()
                .ok_or(Error::BuilderMissingField("deployment", "devices"))?,
        );
        Ok(Deployment {
            id,
            os,
            platform,
            devices,
        })
    }
}
