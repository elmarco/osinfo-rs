//!Resources needed for network-based installation
use crate::{Error, Result, ToXml};
use std::str::FromStr;
use crate::cpu::Cpu;
use crate::n_cpus::NCpus;
use crate::ram::Ram;
use crate::storage::Storage;
///`<network-install/>` element
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct NetworkInstall {
    ///The CPU frequency in hertz (Hz)
    pub cpu: Option<Cpu>,
    ///The number of CPUs
    pub n_cpus: Option<NCpus>,
    ///The amount of RAM in bytes
    pub ram: Option<Ram>,
    ///The amount of storage in bytes
    pub storage: Option<Storage>,
}
impl ToXml for NetworkInstall {
    type Builder = NetworkInstallBuilder;
    fn to_xml<W>(&self, writer: &mut quick_xml::Writer<W>) -> Result<()>
    where
        W: std::io::Write,
    {
        use quick_xml::events::{Event, BytesStart, BytesEnd, BytesText};
        let mut xml_start = BytesStart::new("network-install");
        let empty = {
            true
                && ({
                    let elem = &self.cpu;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
                && ({
                    let elem = &self.n_cpus;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
                && ({
                    let elem = &self.ram;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
                && ({
                    let elem = &self.storage;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
        };
        if empty {
            writer.write_event(Event::Empty(xml_start))?;
        } else {
            writer.write_event(Event::Start(xml_start))?;
            {
                let elem = &self.cpu;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.n_cpus;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.ram;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.storage;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            writer.write_event(Event::End(BytesEnd::new("network-install")))?;
        }
        Ok(())
    }
}
impl NetworkInstall {
    pub fn from_xml(node: &roxmltree::Node) -> Result<Self> {
        let mut builder = Self::builder();
        for child in node.children() {
            match child.tag_name().name() {
                "cpu" if Cpu::from_xml(&child).is_ok() => {
                    builder.cpu(Some(Cpu::from_xml(&child)?))?;
                }
                "n-cpus" if NCpus::from_xml(&child).is_ok() => {
                    builder.n_cpus(Some(NCpus::from_xml(&child)?))?;
                }
                "ram" if Ram::from_xml(&child).is_ok() => {
                    builder.ram(Some(Ram::from_xml(&child)?))?;
                }
                "storage" if Storage::from_xml(&child).is_ok() => {
                    builder.storage(Some(Storage::from_xml(&child)?))?;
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
impl core::fmt::Display for NetworkInstall {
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
///`<network-install/>` builder
#[derive(Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct NetworkInstallBuilder {
    ///The CPU frequency in hertz (Hz)
    pub cpu: Option<Cpu>,
    ///The number of CPUs
    pub n_cpus: Option<NCpus>,
    ///The amount of RAM in bytes
    pub ram: Option<Ram>,
    ///The amount of storage in bytes
    pub storage: Option<Storage>,
}
impl NetworkInstallBuilder {
    ///The CPU frequency in hertz (Hz)
    pub fn cpu<T>(&mut self, cpu: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<Cpu>,
        Error: From<<T as TryInto<Cpu>>::Error>,
    {
        self.cpu = if let Some(cpu) = cpu { Some(cpu.try_into()?) } else { None };
        Ok(self)
    }
    ///The number of CPUs
    pub fn n_cpus<T>(&mut self, n_cpus: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<NCpus>,
        Error: From<<T as TryInto<NCpus>>::Error>,
    {
        self.n_cpus = if let Some(n_cpus) = n_cpus {
            Some(n_cpus.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///The amount of RAM in bytes
    pub fn ram<T>(&mut self, ram: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<Ram>,
        Error: From<<T as TryInto<Ram>>::Error>,
    {
        self.ram = if let Some(ram) = ram { Some(ram.try_into()?) } else { None };
        Ok(self)
    }
    ///The amount of storage in bytes
    pub fn storage<T>(&mut self, storage: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<Storage>,
        Error: From<<T as TryInto<Storage>>::Error>,
    {
        self.storage = if let Some(storage) = storage {
            Some(storage.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    /**
            Attempt to build [`NetworkInstall`].

            If the element is not valid, an error is returned.
            */
    pub fn build(&self) -> Result<NetworkInstall> {
        let cpu = Clone::clone(&self.cpu);
        let n_cpus = Clone::clone(&self.n_cpus);
        let ram = Clone::clone(&self.ram);
        let storage = Clone::clone(&self.storage);
        Ok(NetworkInstall {
            cpu,
            n_cpus,
            ram,
            storage,
        })
    }
}
