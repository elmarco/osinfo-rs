//!OS installation script for automated installation
use crate::{Error, Result, ToXml};
use std::str::FromStr;
pub mod can_post_install_drivers;
use can_post_install_drivers::CanPostInstallDrivers;
pub mod can_pre_install_drivers;
use can_pre_install_drivers::CanPreInstallDrivers;
pub mod config;
use config::Config;
pub mod expected_filename;
use expected_filename::ExpectedFilename;
pub mod needs_internet;
use needs_internet::NeedsInternet;
pub mod path_format;
use path_format::PathFormat;
pub mod post_install_drivers_signing_req;
use post_install_drivers_signing_req::PostInstallDriversSigningReq;
pub mod pre_install_drivers_signing_req;
use pre_install_drivers_signing_req::PreInstallDriversSigningReq;
pub mod product_key_format;
use product_key_format::ProductKeyFormat;
pub mod profile;
use profile::Profile;
pub mod template;
use template::Template;
use crate::avatar_format::AvatarFormat;
use crate::clones::Clones;
use crate::derives_from::DerivesFrom;
use crate::injection_method::InjectionMethod;
use crate::upgrades::Upgrades;
///`<install-script/>` element
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct InstallScript {
    ///Install script profile name (e.g. jeos, desktop)
    pub profile: Profile,
    ///Expected path format (unix or dos)
    pub path_format: Option<PathFormat>,
    ///Expected filename for the generated script
    pub expected_filename: Option<ExpectedFilename>,
    ///The required format of avatar for an install script
    pub avatar_format: Option<AvatarFormat>,
    ///Configuration parameters for the install script
    pub config: Option<Config>,
    ///Product key format mask
    pub product_key_format: Option<ProductKeyFormat>,
    ///Whether the installation requires internet access
    pub needs_internet: Option<NeedsInternet>,
    ///Whether drivers can be pre-installed during installation
    pub can_pre_install_drivers: Option<CanPreInstallDrivers>,
    ///Signing requirement for pre-install drivers
    pub pre_install_drivers_signing_req: Option<PreInstallDriversSigningReq>,
    ///Whether drivers can be installed after OS installation
    pub can_post_install_drivers: Option<CanPostInstallDrivers>,
    ///Signing requirement for post-install drivers
    pub post_install_drivers_signing_req: Option<PostInstallDriversSigningReq>,
    ///Method for injecting installation script
    pub injection_methods: Vec<InjectionMethod>,
    ///The installation script template
    pub template: Template,
    ///Unique identifier for the product
    pub id: crate::ConstrainedString<
        0usize,
        18446744073709551615usize,
        crate::RegexPattern0,
    >,
    ///This product is an upgrade of another (e.g. RHEL 7 upgrades RHEL 6)
    pub upgrades: Vec<Upgrades>,
    ///This product derives from another (e.g. RHEL derives from Fedora)
    pub derives_froms: Vec<DerivesFrom>,
    ///This product is a perfect clone of another (e.g. CentOS clones RHEL)
    pub clones: Option<Clones>,
}
impl ToXml for InstallScript {
    type Builder = InstallScriptBuilder;
    fn to_xml<W>(&self, writer: &mut quick_xml::Writer<W>) -> Result<()>
    where
        W: std::io::Write,
    {
        use quick_xml::events::{Event, BytesStart, BytesEnd, BytesText};
        let mut xml_start = BytesStart::new("install-script");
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
                    let elem = &self.profile;
                    false
                })
                && ({
                    let elem = &self.path_format;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
                && ({
                    let elem = &self.expected_filename;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
                && ({
                    let elem = &self.avatar_format;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
                && ({
                    let elem = &self.config;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
                && ({
                    let elem = &self.product_key_format;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
                && ({
                    let elem = &self.needs_internet;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
                && ({
                    let elem = &self.can_pre_install_drivers;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
                && ({
                    let elem = &self.pre_install_drivers_signing_req;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
                && ({
                    let elem = &self.can_post_install_drivers;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
                && ({
                    let elem = &self.post_install_drivers_signing_req;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
                && ({
                    let elem = &self.injection_methods;
                    elem.iter().all(|elem| false)
                })
                && ({
                    let elem = &self.template;
                    false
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
        };
        if empty {
            writer.write_event(Event::Empty(xml_start))?;
        } else {
            writer.write_event(Event::Start(xml_start))?;
            {
                let elem = &self.profile;
                elem.to_xml(writer)?;
            }
            {
                let elem = &self.path_format;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.expected_filename;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.avatar_format;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.config;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.product_key_format;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.needs_internet;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.can_pre_install_drivers;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.pre_install_drivers_signing_req;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.can_post_install_drivers;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.post_install_drivers_signing_req;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.injection_methods;
                for elem in elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.template;
                elem.to_xml(writer)?;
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
            writer.write_event(Event::End(BytesEnd::new("install-script")))?;
        }
        Ok(())
    }
}
impl InstallScript {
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
                "profile" if Profile::from_xml(&child).is_ok() => {
                    builder.profile(Profile::from_xml(&child)?)?;
                }
                "path-format" if PathFormat::from_xml(&child).is_ok() => {
                    builder.path_format(Some(PathFormat::from_xml(&child)?))?;
                }
                "expected-filename" if ExpectedFilename::from_xml(&child).is_ok() => {
                    builder
                        .expected_filename(Some(ExpectedFilename::from_xml(&child)?))?;
                }
                "avatar-format" if AvatarFormat::from_xml(&child).is_ok() => {
                    builder.avatar_format(Some(AvatarFormat::from_xml(&child)?))?;
                }
                "config" if Config::from_xml(&child).is_ok() => {
                    builder.config(Some(Config::from_xml(&child)?))?;
                }
                "product-key-format" if ProductKeyFormat::from_xml(&child).is_ok() => {
                    builder
                        .product_key_format(Some(ProductKeyFormat::from_xml(&child)?))?;
                }
                "needs-internet" if NeedsInternet::from_xml(&child).is_ok() => {
                    builder.needs_internet(Some(NeedsInternet::from_xml(&child)?))?;
                }
                "can-pre-install-drivers" if CanPreInstallDrivers::from_xml(&child)
                    .is_ok() => {
                    builder
                        .can_pre_install_drivers(
                            Some(CanPreInstallDrivers::from_xml(&child)?),
                        )?;
                }
                "pre-install-drivers-signing-req" if PreInstallDriversSigningReq::from_xml(
                        &child,
                    )
                    .is_ok() => {
                    builder
                        .pre_install_drivers_signing_req(
                            Some(PreInstallDriversSigningReq::from_xml(&child)?),
                        )?;
                }
                "can-post-install-drivers" if CanPostInstallDrivers::from_xml(&child)
                    .is_ok() => {
                    builder
                        .can_post_install_drivers(
                            Some(CanPostInstallDrivers::from_xml(&child)?),
                        )?;
                }
                "post-install-drivers-signing-req" if PostInstallDriversSigningReq::from_xml(
                        &child,
                    )
                    .is_ok() => {
                    builder
                        .post_install_drivers_signing_req(
                            Some(PostInstallDriversSigningReq::from_xml(&child)?),
                        )?;
                }
                "injection-method" if InjectionMethod::from_xml(&child).is_ok() => {
                    builder.injection_method(InjectionMethod::from_xml(&child)?)?;
                }
                "template" if Template::from_xml(&child).is_ok() => {
                    builder.template(Template::from_xml(&child)?)?;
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
impl core::fmt::Display for InstallScript {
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
///`<install-script/>` builder
#[derive(Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct InstallScriptBuilder {
    ///Install script profile name (e.g. jeos, desktop)
    pub profile: Option<Profile>,
    ///Expected path format (unix or dos)
    pub path_format: Option<PathFormat>,
    ///Expected filename for the generated script
    pub expected_filename: Option<ExpectedFilename>,
    ///The required format of avatar for an install script
    pub avatar_format: Option<AvatarFormat>,
    ///Configuration parameters for the install script
    pub config: Option<Config>,
    ///Product key format mask
    pub product_key_format: Option<ProductKeyFormat>,
    ///Whether the installation requires internet access
    pub needs_internet: Option<NeedsInternet>,
    ///Whether drivers can be pre-installed during installation
    pub can_pre_install_drivers: Option<CanPreInstallDrivers>,
    ///Signing requirement for pre-install drivers
    pub pre_install_drivers_signing_req: Option<PreInstallDriversSigningReq>,
    ///Whether drivers can be installed after OS installation
    pub can_post_install_drivers: Option<CanPostInstallDrivers>,
    ///Signing requirement for post-install drivers
    pub post_install_drivers_signing_req: Option<PostInstallDriversSigningReq>,
    ///Method for injecting installation script
    pub injection_methods: Vec<InjectionMethod>,
    ///The installation script template
    pub template: Option<Template>,
    ///Unique identifier for the product
    pub id: Option<
        crate::ConstrainedString<0usize, 18446744073709551615usize, crate::RegexPattern0>,
    >,
    ///This product is an upgrade of another (e.g. RHEL 7 upgrades RHEL 6)
    pub upgrades: Vec<Upgrades>,
    ///This product derives from another (e.g. RHEL derives from Fedora)
    pub derives_froms: Vec<DerivesFrom>,
    ///This product is a perfect clone of another (e.g. CentOS clones RHEL)
    pub clones: Option<Clones>,
}
impl InstallScriptBuilder {
    ///Install script profile name (e.g. jeos, desktop)
    pub fn profile<T>(&mut self, profile: T) -> Result<&mut Self>
    where
        T: TryInto<Profile>,
        Error: From<<T as TryInto<Profile>>::Error>,
    {
        self.profile = Some(profile.try_into()?);
        Ok(self)
    }
    ///Expected path format (unix or dos)
    pub fn path_format<T>(&mut self, path_format: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<PathFormat>,
        Error: From<<T as TryInto<PathFormat>>::Error>,
    {
        self.path_format = if let Some(path_format) = path_format {
            Some(path_format.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///Expected filename for the generated script
    pub fn expected_filename<T>(
        &mut self,
        expected_filename: Option<T>,
    ) -> Result<&mut Self>
    where
        T: TryInto<ExpectedFilename>,
        Error: From<<T as TryInto<ExpectedFilename>>::Error>,
    {
        self.expected_filename = if let Some(expected_filename) = expected_filename {
            Some(expected_filename.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///The required format of avatar for an install script
    pub fn avatar_format<T>(&mut self, avatar_format: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<AvatarFormat>,
        Error: From<<T as TryInto<AvatarFormat>>::Error>,
    {
        self.avatar_format = if let Some(avatar_format) = avatar_format {
            Some(avatar_format.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///Configuration parameters for the install script
    pub fn config<T>(&mut self, config: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<Config>,
        Error: From<<T as TryInto<Config>>::Error>,
    {
        self.config = if let Some(config) = config {
            Some(config.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///Product key format mask
    pub fn product_key_format<T>(
        &mut self,
        product_key_format: Option<T>,
    ) -> Result<&mut Self>
    where
        T: TryInto<ProductKeyFormat>,
        Error: From<<T as TryInto<ProductKeyFormat>>::Error>,
    {
        self.product_key_format = if let Some(product_key_format) = product_key_format {
            Some(product_key_format.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///Whether the installation requires internet access
    pub fn needs_internet<T>(&mut self, needs_internet: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<NeedsInternet>,
        Error: From<<T as TryInto<NeedsInternet>>::Error>,
    {
        self.needs_internet = if let Some(needs_internet) = needs_internet {
            Some(needs_internet.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///Whether drivers can be pre-installed during installation
    pub fn can_pre_install_drivers<T>(
        &mut self,
        can_pre_install_drivers: Option<T>,
    ) -> Result<&mut Self>
    where
        T: TryInto<CanPreInstallDrivers>,
        Error: From<<T as TryInto<CanPreInstallDrivers>>::Error>,
    {
        self.can_pre_install_drivers = if let Some(can_pre_install_drivers) = can_pre_install_drivers {
            Some(can_pre_install_drivers.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///Signing requirement for pre-install drivers
    pub fn pre_install_drivers_signing_req<T>(
        &mut self,
        pre_install_drivers_signing_req: Option<T>,
    ) -> Result<&mut Self>
    where
        T: TryInto<PreInstallDriversSigningReq>,
        Error: From<<T as TryInto<PreInstallDriversSigningReq>>::Error>,
    {
        self.pre_install_drivers_signing_req = if let Some(
            pre_install_drivers_signing_req,
        ) = pre_install_drivers_signing_req {
            Some(pre_install_drivers_signing_req.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///Whether drivers can be installed after OS installation
    pub fn can_post_install_drivers<T>(
        &mut self,
        can_post_install_drivers: Option<T>,
    ) -> Result<&mut Self>
    where
        T: TryInto<CanPostInstallDrivers>,
        Error: From<<T as TryInto<CanPostInstallDrivers>>::Error>,
    {
        self.can_post_install_drivers = if let Some(can_post_install_drivers) = can_post_install_drivers {
            Some(can_post_install_drivers.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///Signing requirement for post-install drivers
    pub fn post_install_drivers_signing_req<T>(
        &mut self,
        post_install_drivers_signing_req: Option<T>,
    ) -> Result<&mut Self>
    where
        T: TryInto<PostInstallDriversSigningReq>,
        Error: From<<T as TryInto<PostInstallDriversSigningReq>>::Error>,
    {
        self.post_install_drivers_signing_req = if let Some(
            post_install_drivers_signing_req,
        ) = post_install_drivers_signing_req {
            Some(post_install_drivers_signing_req.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///Method for injecting installation script
    pub fn injection_method<T>(&mut self, injection_method: T) -> Result<&mut Self>
    where
        T: TryInto<InjectionMethod>,
        Error: From<<T as TryInto<InjectionMethod>>::Error>,
    {
        self.injection_methods.push(injection_method.try_into()?);
        Ok(self)
    }
    ///The installation script template
    pub fn template<T>(&mut self, template: T) -> Result<&mut Self>
    where
        T: TryInto<Template>,
        Error: From<<T as TryInto<Template>>::Error>,
    {
        self.template = Some(template.try_into()?);
        Ok(self)
    }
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
    /**
            Attempt to build [`InstallScript`].

            If the element is not valid, an error is returned.
            */
    pub fn build(&self) -> Result<InstallScript> {
        let profile = Clone::clone(
            self
                .profile
                .as_ref()
                .ok_or(Error::BuilderMissingField("install-script", "profile"))?,
        );
        let path_format = Clone::clone(&self.path_format);
        let expected_filename = Clone::clone(&self.expected_filename);
        let avatar_format = Clone::clone(&self.avatar_format);
        let config = Clone::clone(&self.config);
        let product_key_format = Clone::clone(&self.product_key_format);
        let needs_internet = Clone::clone(&self.needs_internet);
        let can_pre_install_drivers = Clone::clone(&self.can_pre_install_drivers);
        let pre_install_drivers_signing_req = Clone::clone(
            &self.pre_install_drivers_signing_req,
        );
        let can_post_install_drivers = Clone::clone(&self.can_post_install_drivers);
        let post_install_drivers_signing_req = Clone::clone(
            &self.post_install_drivers_signing_req,
        );
        let injection_methods = Clone::clone(&self.injection_methods);
        let template = Clone::clone(
            self
                .template
                .as_ref()
                .ok_or(Error::BuilderMissingField("install-script", "template"))?,
        );
        let id = Clone::clone(
            self.id.as_ref().ok_or(Error::BuilderMissingField("install-script", "id"))?,
        );
        let upgrades = Clone::clone(&self.upgrades);
        let derives_froms = Clone::clone(&self.derives_froms);
        let clones = Clone::clone(&self.clones);
        Ok(InstallScript {
            profile,
            path_format,
            expected_filename,
            avatar_format,
            config,
            product_key_format,
            needs_internet,
            can_pre_install_drivers,
            pre_install_drivers_signing_req,
            can_post_install_drivers,
            post_install_drivers_signing_req,
            injection_methods,
            template,
            id,
            upgrades,
            derives_froms,
            clones,
        })
    }
}
