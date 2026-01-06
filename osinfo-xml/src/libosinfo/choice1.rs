use crate::{Error, Result, ToXml};
use std::str::FromStr;
use crate::datamap::Datamap;
use crate::deployment::Deployment;
use crate::device::Device;
use crate::install_script::InstallScript;
use crate::os::Os;
use crate::platform::Platform;
///Database entries (os, platform, device, etc.)
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Choice1 {
    ///OS data map to translate generic osinfo values to OS-specific data
    Datamap(Datamap),
    ///A hardware device that can be associated with operating systems and platforms
    Device(Device),
    ///An operating system with supported devices and relationships
    Os(Os),
    ///A virtualization platform with supported devices
    Platform(Platform),
    ///A virtualization deployment representing an OS running on a platform
    Deployment(Deployment),
    ///OS installation script for automated installation
    InstallScript(InstallScript),
}
impl ToXml for Choice1 {
    type Builder = Choice1Builder;
    fn to_xml<W>(&self, writer: &mut quick_xml::Writer<W>) -> Result<()>
    where
        W: std::io::Write,
    {
        use quick_xml::events::{BytesEnd, BytesStart, BytesText, Event};
        match self {
            Self::Datamap(datamap) => {
                let elem = datamap;
                {
                    let elem = datamap;
                    elem.to_xml(writer)?;
                }
            }
            Self::Device(device) => {
                let elem = device;
                {
                    let elem = device;
                    elem.to_xml(writer)?;
                }
            }
            Self::Os(os) => {
                let elem = os;
                {
                    let elem = os;
                    elem.to_xml(writer)?;
                }
            }
            Self::Platform(platform) => {
                let elem = platform;
                {
                    let elem = platform;
                    elem.to_xml(writer)?;
                }
            }
            Self::Deployment(deployment) => {
                let elem = deployment;
                {
                    let elem = deployment;
                    elem.to_xml(writer)?;
                }
            }
            Self::InstallScript(install_script) => {
                let elem = install_script;
                {
                    let elem = install_script;
                    elem.to_xml(writer)?;
                }
            }
        }
        Ok(())
    }
}
impl core::fmt::Display for Choice1 {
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
impl Choice1 {
    pub fn from_xml(
        node: &roxmltree::Node,
        from_child: &mut Option<roxmltree::Node>,
    ) -> Result<Choice1> {
        let mut builder = Choice1::builder();
        loop {
            let Some(child) = from_child else {
                break;
            };
            match child.node_type() {
                roxmltree::NodeType::Element => {
                    match child.tag_name().name() {
                        "datamap" if Datamap::from_xml(&child).is_ok() => {
                            builder.datamap(Datamap::from_xml(&child)?)?;
                        }
                        "deployment" if Deployment::from_xml(&child).is_ok() => {
                            builder.deployment(Deployment::from_xml(&child)?)?;
                        }
                        "device" if Device::from_xml(&child).is_ok() => {
                            builder.device(Device::from_xml(&child)?)?;
                        }
                        "install-script" if InstallScript::from_xml(&child).is_ok() => {
                            builder.install_script(InstallScript::from_xml(&child)?)?;
                        }
                        "os" if Os::from_xml(&child).is_ok() => {
                            builder.os(Os::from_xml(&child)?)?;
                        }
                        "platform" if Platform::from_xml(&child).is_ok() => {
                            builder.platform(Platform::from_xml(&child)?)?;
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
            Self::Datamap(datamap) => {
                let elem = datamap;
            }
            Self::Device(device) => {
                let elem = device;
            }
            Self::Os(os) => {
                let elem = os;
            }
            Self::Platform(platform) => {
                let elem = platform;
            }
            Self::Deployment(deployment) => {
                let elem = deployment;
            }
            Self::InstallScript(install_script) => {
                let elem = install_script;
            }
        }
        Ok(())
    }
    pub fn is_empty(&self) -> bool {
        self.to_string().is_empty()
    }
}
#[derive(Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct Choice1Builder {
    ///OS data map to translate generic osinfo values to OS-specific data
    datamap: Option<Datamap>,
    ///A hardware device that can be associated with operating systems and platforms
    device: Option<Device>,
    ///An operating system with supported devices and relationships
    os: Option<Os>,
    ///A virtualization platform with supported devices
    platform: Option<Platform>,
    ///A virtualization deployment representing an OS running on a platform
    deployment: Option<Deployment>,
    ///OS installation script for automated installation
    install_script: Option<InstallScript>,
}
impl Choice1Builder {
    ///OS data map to translate generic osinfo values to OS-specific data
    pub fn datamap<T>(&mut self, datamap: T) -> Result<&mut Self>
    where
        T: TryInto<Datamap>,
        Error: From<<T as TryInto<Datamap>>::Error>,
    {
        self.datamap = Some(datamap.try_into()?);
        Ok(self)
    }
    ///A hardware device that can be associated with operating systems and platforms
    pub fn device<T>(&mut self, device: T) -> Result<&mut Self>
    where
        T: TryInto<Device>,
        Error: From<<T as TryInto<Device>>::Error>,
    {
        self.device = Some(device.try_into()?);
        Ok(self)
    }
    ///An operating system with supported devices and relationships
    pub fn os<T>(&mut self, os: T) -> Result<&mut Self>
    where
        T: TryInto<Os>,
        Error: From<<T as TryInto<Os>>::Error>,
    {
        self.os = Some(os.try_into()?);
        Ok(self)
    }
    ///A virtualization platform with supported devices
    pub fn platform<T>(&mut self, platform: T) -> Result<&mut Self>
    where
        T: TryInto<Platform>,
        Error: From<<T as TryInto<Platform>>::Error>,
    {
        self.platform = Some(platform.try_into()?);
        Ok(self)
    }
    ///A virtualization deployment representing an OS running on a platform
    pub fn deployment<T>(&mut self, deployment: T) -> Result<&mut Self>
    where
        T: TryInto<Deployment>,
        Error: From<<T as TryInto<Deployment>>::Error>,
    {
        self.deployment = Some(deployment.try_into()?);
        Ok(self)
    }
    ///OS installation script for automated installation
    pub fn install_script<T>(&mut self, install_script: T) -> Result<&mut Self>
    where
        T: TryInto<InstallScript>,
        Error: From<<T as TryInto<InstallScript>>::Error>,
    {
        self.install_script = Some(install_script.try_into()?);
        Ok(self)
    }
    pub fn build(&self) -> Result<Choice1> {
        if self.datamap.is_some() {
            return Ok(Choice1::Datamap(Clone::clone(&self.datamap.as_ref().unwrap())));
        }
        if self.device.is_some() {
            return Ok(Choice1::Device(Clone::clone(&self.device.as_ref().unwrap())));
        }
        if self.os.is_some() {
            return Ok(Choice1::Os(Clone::clone(&self.os.as_ref().unwrap())));
        }
        if self.platform.is_some() {
            return Ok(Choice1::Platform(Clone::clone(&self.platform.as_ref().unwrap())));
        }
        if self.deployment.is_some() {
            return Ok(
                Choice1::Deployment(Clone::clone(&self.deployment.as_ref().unwrap())),
            );
        }
        if self.install_script.is_some() {
            return Ok(
                Choice1::InstallScript(
                    Clone::clone(&self.install_script.as_ref().unwrap()),
                ),
            );
        }
        Err(Error::BuilderVariant("Choice1"))
    }
}
