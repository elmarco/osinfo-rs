//!A virtualization platform with supported devices
use crate::{Error, Result, ToXml};
use std::str::FromStr;
use crate::clones::Clones;
use crate::codename::Codename;
use crate::derives_from::DerivesFrom;
use crate::devices::Devices;
use crate::distro::Distro;
use crate::eol_date::EolDate;
use crate::family::Family;
use crate::name::Name;
use crate::release_date::ReleaseDate;
use crate::short_id::ShortId;
use crate::upgrades::Upgrades;
use crate::vendor::Vendor;
use crate::version::Version;
///`<platform/>` element
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Platform {
    ///Unique identifier for the product
    pub id: crate::ConstrainedString<
        0usize,
        18446744073709551615usize,
        crate::RegexPattern0,
    >,
    ///The vendor of this product
    pub vendors: Vec<Vendor>,
    ///The name of this product
    pub names: Vec<Name>,
    ///The short ID of this product
    pub short_ids: Vec<ShortId>,
    ///The version of the product
    pub version: Option<Version>,
    ///The codename of this product
    pub codename: Option<Codename>,
    ///The generic family this OS belongs to (e.g. linux, winnt, solaris)
    pub family: Option<Family>,
    ///The generic distro this OS belongs to (e.g. fedora, windows, freebsd)
    pub distro: Option<Distro>,
    ///The release date of this product
    pub release_date: Option<ReleaseDate>,
    ///The end-of-life date of this product
    pub eol_date: Option<EolDate>,
    ///This product is an upgrade of another (e.g. RHEL 7 upgrades RHEL 6)
    pub upgrades: Vec<Upgrades>,
    ///This product derives from another (e.g. RHEL derives from Fedora)
    pub derives_froms: Vec<DerivesFrom>,
    ///This product is a perfect clone of another (e.g. CentOS clones RHEL)
    pub clones: Option<Clones>,
    ///List of devices associated with an OS or platform
    pub devices: Option<Devices>,
}
impl ToXml for Platform {
    type Builder = PlatformBuilder;
    fn to_xml<W>(&self, writer: &mut quick_xml::Writer<W>) -> Result<()>
    where
        W: std::io::Write,
    {
        use quick_xml::events::{Event, BytesStart, BytesEnd, BytesText};
        let mut xml_start = BytesStart::new("platform");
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
                    let elem = &self.vendors;
                    elem.iter().all(|elem| false)
                })
                && ({
                    let elem = &self.names;
                    elem.iter().all(|elem| false)
                })
                && ({
                    let elem = &self.short_ids;
                    elem.iter().all(|elem| false)
                })
                && ({
                    let elem = &self.version;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
                && ({
                    let elem = &self.codename;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
                && ({
                    let elem = &self.family;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
                && ({
                    let elem = &self.distro;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
                && ({
                    let elem = &self.release_date;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
                && ({
                    let elem = &self.eol_date;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
                && ({
                    let elem = &self.upgrades;
                    elem.iter().all(|elem| false)
                })
                && ({
                    let elem = &self.derives_froms;
                    elem.iter().all(|elem| false)
                })
                && ({
                    let elem = &self.clones;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
                && ({
                    let elem = &self.devices;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
        };
        if empty {
            writer.write_event(Event::Empty(xml_start))?;
        } else {
            writer.write_event(Event::Start(xml_start))?;
            {
                let elem = &self.vendors;
                for elem in elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.names;
                for elem in elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.short_ids;
                for elem in elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.version;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.codename;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.family;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.distro;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.release_date;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.eol_date;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.upgrades;
                for elem in elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.derives_froms;
                for elem in elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.clones;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.devices;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            writer.write_event(Event::End(BytesEnd::new("platform")))?;
        }
        Ok(())
    }
}
impl Platform {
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
                "vendor" if Vendor::from_xml(&child).is_ok() => {
                    builder.vendor(Vendor::from_xml(&child)?)?;
                }
                "name" if Name::from_xml(&child).is_ok() => {
                    builder.name(Name::from_xml(&child)?)?;
                }
                "short-id" if ShortId::from_xml(&child).is_ok() => {
                    builder.short_id(ShortId::from_xml(&child)?)?;
                }
                "version" if Version::from_xml(&child).is_ok() => {
                    builder.version(Some(Version::from_xml(&child)?))?;
                }
                "codename" if Codename::from_xml(&child).is_ok() => {
                    builder.codename(Some(Codename::from_xml(&child)?))?;
                }
                "family" if Family::from_xml(&child).is_ok() => {
                    builder.family(Some(Family::from_xml(&child)?))?;
                }
                "distro" if Distro::from_xml(&child).is_ok() => {
                    builder.distro(Some(Distro::from_xml(&child)?))?;
                }
                "release-date" if ReleaseDate::from_xml(&child).is_ok() => {
                    builder.release_date(Some(ReleaseDate::from_xml(&child)?))?;
                }
                "eol-date" if EolDate::from_xml(&child).is_ok() => {
                    builder.eol_date(Some(EolDate::from_xml(&child)?))?;
                }
                "upgrades" if Upgrades::from_xml(&child).is_ok() => {
                    builder.upgrades(Upgrades::from_xml(&child)?)?;
                }
                "derives-from" if DerivesFrom::from_xml(&child).is_ok() => {
                    builder.derives_from(DerivesFrom::from_xml(&child)?)?;
                }
                "clones" if Clones::from_xml(&child).is_ok() => {
                    builder.clones(Some(Clones::from_xml(&child)?))?;
                }
                "devices" if Devices::from_xml(&child).is_ok() => {
                    builder.devices(Some(Devices::from_xml(&child)?))?;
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
impl core::fmt::Display for Platform {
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
///`<platform/>` builder
#[derive(Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct PlatformBuilder {
    ///Unique identifier for the product
    pub id: Option<
        crate::ConstrainedString<0usize, 18446744073709551615usize, crate::RegexPattern0>,
    >,
    ///The vendor of this product
    pub vendors: Vec<Vendor>,
    ///The name of this product
    pub names: Vec<Name>,
    ///The short ID of this product
    pub short_ids: Vec<ShortId>,
    ///The version of the product
    pub version: Option<Version>,
    ///The codename of this product
    pub codename: Option<Codename>,
    ///The generic family this OS belongs to (e.g. linux, winnt, solaris)
    pub family: Option<Family>,
    ///The generic distro this OS belongs to (e.g. fedora, windows, freebsd)
    pub distro: Option<Distro>,
    ///The release date of this product
    pub release_date: Option<ReleaseDate>,
    ///The end-of-life date of this product
    pub eol_date: Option<EolDate>,
    ///This product is an upgrade of another (e.g. RHEL 7 upgrades RHEL 6)
    pub upgrades: Vec<Upgrades>,
    ///This product derives from another (e.g. RHEL derives from Fedora)
    pub derives_froms: Vec<DerivesFrom>,
    ///This product is a perfect clone of another (e.g. CentOS clones RHEL)
    pub clones: Option<Clones>,
    ///List of devices associated with an OS or platform
    pub devices: Option<Devices>,
}
impl PlatformBuilder {
    ///Unique identifier for the product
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
    ///The vendor of this product
    pub fn vendor<T>(&mut self, vendor: T) -> Result<&mut Self>
    where
        T: TryInto<Vendor>,
        Error: From<<T as TryInto<Vendor>>::Error>,
    {
        self.vendors.push(vendor.try_into()?);
        Ok(self)
    }
    ///The name of this product
    pub fn name<T>(&mut self, name: T) -> Result<&mut Self>
    where
        T: TryInto<Name>,
        Error: From<<T as TryInto<Name>>::Error>,
    {
        self.names.push(name.try_into()?);
        Ok(self)
    }
    ///The short ID of this product
    pub fn short_id<T>(&mut self, short_id: T) -> Result<&mut Self>
    where
        T: TryInto<ShortId>,
        Error: From<<T as TryInto<ShortId>>::Error>,
    {
        self.short_ids.push(short_id.try_into()?);
        Ok(self)
    }
    ///The version of the product
    pub fn version<T>(&mut self, version: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<Version>,
        Error: From<<T as TryInto<Version>>::Error>,
    {
        self.version = if let Some(version) = version {
            Some(version.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///The codename of this product
    pub fn codename<T>(&mut self, codename: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<Codename>,
        Error: From<<T as TryInto<Codename>>::Error>,
    {
        self.codename = if let Some(codename) = codename {
            Some(codename.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///The generic family this OS belongs to (e.g. linux, winnt, solaris)
    pub fn family<T>(&mut self, family: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<Family>,
        Error: From<<T as TryInto<Family>>::Error>,
    {
        self.family = if let Some(family) = family {
            Some(family.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///The generic distro this OS belongs to (e.g. fedora, windows, freebsd)
    pub fn distro<T>(&mut self, distro: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<Distro>,
        Error: From<<T as TryInto<Distro>>::Error>,
    {
        self.distro = if let Some(distro) = distro {
            Some(distro.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///The release date of this product
    pub fn release_date<T>(&mut self, release_date: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<ReleaseDate>,
        Error: From<<T as TryInto<ReleaseDate>>::Error>,
    {
        self.release_date = if let Some(release_date) = release_date {
            Some(release_date.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///The end-of-life date of this product
    pub fn eol_date<T>(&mut self, eol_date: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<EolDate>,
        Error: From<<T as TryInto<EolDate>>::Error>,
    {
        self.eol_date = if let Some(eol_date) = eol_date {
            Some(eol_date.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///This product is an upgrade of another (e.g. RHEL 7 upgrades RHEL 6)
    pub fn upgrades<T>(&mut self, upgrades: T) -> Result<&mut Self>
    where
        T: TryInto<Upgrades>,
        Error: From<<T as TryInto<Upgrades>>::Error>,
    {
        self.upgrades.push(upgrades.try_into()?);
        Ok(self)
    }
    ///This product derives from another (e.g. RHEL derives from Fedora)
    pub fn derives_from<T>(&mut self, derives_from: T) -> Result<&mut Self>
    where
        T: TryInto<DerivesFrom>,
        Error: From<<T as TryInto<DerivesFrom>>::Error>,
    {
        self.derives_froms.push(derives_from.try_into()?);
        Ok(self)
    }
    ///This product is a perfect clone of another (e.g. CentOS clones RHEL)
    pub fn clones<T>(&mut self, clones: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<Clones>,
        Error: From<<T as TryInto<Clones>>::Error>,
    {
        self.clones = if let Some(clones) = clones {
            Some(clones.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///List of devices associated with an OS or platform
    pub fn devices<T>(&mut self, devices: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<Devices>,
        Error: From<<T as TryInto<Devices>>::Error>,
    {
        self.devices = if let Some(devices) = devices {
            Some(devices.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    /**
            Attempt to build [`Platform`].

            If the element is not valid, an error is returned.
            */
    pub fn build(&self) -> Result<Platform> {
        let id = Clone::clone(
            self.id.as_ref().ok_or(Error::BuilderMissingField("platform", "id"))?,
        );
        let vendors = if self.vendors.is_empty() {
            return Err(Error::BuilderMissingField("platform", "vendors"));
        } else {
            Clone::clone(&self.vendors)
        };
        let names = if self.names.is_empty() {
            return Err(Error::BuilderMissingField("platform", "names"));
        } else {
            Clone::clone(&self.names)
        };
        let short_ids = if self.short_ids.is_empty() {
            return Err(Error::BuilderMissingField("platform", "short_ids"));
        } else {
            Clone::clone(&self.short_ids)
        };
        let version = Clone::clone(&self.version);
        let codename = Clone::clone(&self.codename);
        let family = Clone::clone(&self.family);
        let distro = Clone::clone(&self.distro);
        let release_date = Clone::clone(&self.release_date);
        let eol_date = Clone::clone(&self.eol_date);
        let upgrades = Clone::clone(&self.upgrades);
        let derives_froms = Clone::clone(&self.derives_froms);
        let clones = Clone::clone(&self.clones);
        let devices = Clone::clone(&self.devices);
        Ok(Platform {
            id,
            vendors,
            names,
            short_ids,
            version,
            codename,
            family,
            distro,
            release_date,
            eol_date,
            upgrades,
            derives_froms,
            clones,
            devices,
        })
    }
}
