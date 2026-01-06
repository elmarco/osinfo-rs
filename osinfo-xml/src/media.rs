//!An installation media (ISO) for a guest operating system
use crate::{Error, Result, ToXml};
use std::str::FromStr;
pub mod initrd;
use initrd::Initrd;
pub mod kernel;
use kernel::Kernel;
pub mod url;
use url::Url;
pub mod variant;
use variant::Variant;
use crate::archnamesorall::Archnamesorall;
use crate::bool::Bool;
use crate::installer::Installer;
use crate::iso::Iso;
///`<media/>` element
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Media {
    ///The target hardware architecture of this media
    pub arch: Archnamesorall,
    ///Whether this is a live media
    pub live: Option<Bool>,
    ///Whether this media can be used for installation
    pub installer_attr: Option<Bool>,
    ///Whether this media supports automated installation scripts
    pub installer_script: Option<Bool>,
    ///Number of reboots during installation
    pub installer_reboots: Option<
        crate::ConstrainedString<0usize, 18446744073709551615usize, crate::RegexPattern6>,
    >,
    ///Whether to eject the media after installation
    pub eject_after_install: Option<Bool>,
    ///The OS variant for this media
    pub variant: Option<Variant>,
    ///The URL to this media
    pub url: Option<Url>,
    ///ISO image metadata for media identification
    pub iso: Option<Iso>,
    ///Path to the initrd within the media
    pub initrd: Option<Initrd>,
    ///Path to the kernel within the media
    pub kernel: Option<Kernel>,
    ///Installer configuration
    pub installers: Vec<Installer>,
}
impl ToXml for Media {
    type Builder = MediaBuilder;
    fn to_xml<W>(&self, writer: &mut quick_xml::Writer<W>) -> Result<()>
    where
        W: std::io::Write,
    {
        use quick_xml::events::{Event, BytesStart, BytesEnd, BytesText};
        let mut xml_start = BytesStart::new("media");
        {
            let elem = &self.arch;
            xml_start
                .push_attribute((
                    &b"arch"[..],
                    quick_xml::escape::escape(&elem.to_string()).as_bytes(),
                ));
        }
        {
            let elem = &self.live;
            if let Some(elem) = elem {
                xml_start
                    .push_attribute((
                        &b"live"[..],
                        quick_xml::escape::escape(&elem.to_string()).as_bytes(),
                    ));
            }
        }
        {
            let elem = &self.installer_attr;
            if let Some(elem) = elem {
                xml_start
                    .push_attribute((
                        &b"installer"[..],
                        quick_xml::escape::escape(&elem.to_string()).as_bytes(),
                    ));
            }
        }
        {
            let elem = &self.installer_script;
            if let Some(elem) = elem {
                xml_start
                    .push_attribute((
                        &b"installer-script"[..],
                        quick_xml::escape::escape(&elem.to_string()).as_bytes(),
                    ));
            }
        }
        {
            let elem = &self.installer_reboots;
            if let Some(elem) = elem {
                xml_start
                    .push_attribute((
                        &b"installer-reboots"[..],
                        quick_xml::escape::escape(&elem.to_string()).as_bytes(),
                    ));
            }
        }
        {
            let elem = &self.eject_after_install;
            if let Some(elem) = elem {
                xml_start
                    .push_attribute((
                        &b"eject-after-install"[..],
                        quick_xml::escape::escape(&elem.to_string()).as_bytes(),
                    ));
            }
        }
        let empty = {
            true
                && ({
                    let elem = &self.variant;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
                && ({
                    let elem = &self.url;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
                && ({
                    let elem = &self.iso;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
                && ({
                    let elem = &self.initrd;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
                && ({
                    let elem = &self.kernel;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
                && ({
                    let elem = &self.installers;
                    elem.iter().all(|elem| false)
                })
        };
        if empty {
            writer.write_event(Event::Empty(xml_start))?;
        } else {
            writer.write_event(Event::Start(xml_start))?;
            {
                let elem = &self.variant;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.url;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.iso;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.initrd;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.kernel;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.installers;
                for elem in elem {
                    elem.to_xml(writer)?;
                }
            }
            writer.write_event(Event::End(BytesEnd::new("media")))?;
        }
        Ok(())
    }
}
impl Media {
    pub fn from_xml(node: &roxmltree::Node) -> Result<Self> {
        let mut builder = Self::builder();
        if let Some(val) = node.attribute("arch") {
            builder.arch(Archnamesorall::from_str(val)?)?;
        }
        if let Some(val) = node.attribute("live") {
            builder.live(Some(Bool::from_str(val)?))?;
        }
        if let Some(val) = node.attribute("installer") {
            builder.installer_attr(Some(Bool::from_str(val)?))?;
        }
        if let Some(val) = node.attribute("installer-script") {
            builder.installer_script(Some(Bool::from_str(val)?))?;
        }
        if let Some(val) = node.attribute("installer-reboots") {
            builder
                .installer_reboots(
                    Some(
                        val
                            .parse::<
                                crate::ConstrainedString<
                                    0usize,
                                    18446744073709551615usize,
                                    crate::RegexPattern6,
                                >,
                            >()
                            .map_err(|e| Error::ParseError(
                                "installer_reboots",
                                Box::new(e),
                            ))?,
                    ),
                )?;
        }
        if let Some(val) = node.attribute("eject-after-install") {
            builder.eject_after_install(Some(Bool::from_str(val)?))?;
        }
        for child in node.children() {
            match child.tag_name().name() {
                "variant" if Variant::from_xml(&child).is_ok() => {
                    builder.variant(Some(Variant::from_xml(&child)?))?;
                }
                "url" if Url::from_xml(&child).is_ok() => {
                    builder.url(Some(Url::from_xml(&child)?))?;
                }
                "iso" if Iso::from_xml(&child).is_ok() => {
                    builder.iso(Some(Iso::from_xml(&child)?))?;
                }
                "initrd" if Initrd::from_xml(&child).is_ok() => {
                    builder.initrd(Some(Initrd::from_xml(&child)?))?;
                }
                "kernel" if Kernel::from_xml(&child).is_ok() => {
                    builder.kernel(Some(Kernel::from_xml(&child)?))?;
                }
                "installer" if Installer::from_xml(&child).is_ok() => {
                    builder.installer(Installer::from_xml(&child)?)?;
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
impl core::fmt::Display for Media {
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
///`<media/>` builder
#[derive(Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct MediaBuilder {
    ///The target hardware architecture of this media
    pub arch: Option<Archnamesorall>,
    ///Whether this is a live media
    pub live: Option<Bool>,
    ///Whether this media can be used for installation
    pub installer_attr: Option<Bool>,
    ///Whether this media supports automated installation scripts
    pub installer_script: Option<Bool>,
    ///Number of reboots during installation
    pub installer_reboots: Option<
        crate::ConstrainedString<0usize, 18446744073709551615usize, crate::RegexPattern6>,
    >,
    ///Whether to eject the media after installation
    pub eject_after_install: Option<Bool>,
    ///The OS variant for this media
    pub variant: Option<Variant>,
    ///The URL to this media
    pub url: Option<Url>,
    ///ISO image metadata for media identification
    pub iso: Option<Iso>,
    ///Path to the initrd within the media
    pub initrd: Option<Initrd>,
    ///Path to the kernel within the media
    pub kernel: Option<Kernel>,
    ///Installer configuration
    pub installers: Vec<Installer>,
}
impl MediaBuilder {
    ///The target hardware architecture of this media
    pub fn arch<T>(&mut self, arch: T) -> Result<&mut Self>
    where
        T: TryInto<Archnamesorall>,
        Error: From<<T as TryInto<Archnamesorall>>::Error>,
    {
        self.arch = Some(arch.try_into()?);
        Ok(self)
    }
    ///Whether this is a live media
    pub fn live<T>(&mut self, live: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<Bool>,
        Error: From<<T as TryInto<Bool>>::Error>,
    {
        self.live = if let Some(live) = live { Some(live.try_into()?) } else { None };
        Ok(self)
    }
    ///Whether this media can be used for installation
    pub fn installer_attr<T>(&mut self, installer_attr: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<Bool>,
        Error: From<<T as TryInto<Bool>>::Error>,
    {
        self.installer_attr = if let Some(installer_attr) = installer_attr {
            Some(installer_attr.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///Whether this media supports automated installation scripts
    pub fn installer_script<T>(
        &mut self,
        installer_script: Option<T>,
    ) -> Result<&mut Self>
    where
        T: TryInto<Bool>,
        Error: From<<T as TryInto<Bool>>::Error>,
    {
        self.installer_script = if let Some(installer_script) = installer_script {
            Some(installer_script.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///Number of reboots during installation
    pub fn installer_reboots<T>(
        &mut self,
        installer_reboots: Option<T>,
    ) -> Result<&mut Self>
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
        self.installer_reboots = if let Some(installer_reboots) = installer_reboots {
            Some(installer_reboots.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///Whether to eject the media after installation
    pub fn eject_after_install<T>(
        &mut self,
        eject_after_install: Option<T>,
    ) -> Result<&mut Self>
    where
        T: TryInto<Bool>,
        Error: From<<T as TryInto<Bool>>::Error>,
    {
        self.eject_after_install = if let Some(eject_after_install) = eject_after_install {
            Some(eject_after_install.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///The OS variant for this media
    pub fn variant<T>(&mut self, variant: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<Variant>,
        Error: From<<T as TryInto<Variant>>::Error>,
    {
        self.variant = if let Some(variant) = variant {
            Some(variant.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///The URL to this media
    pub fn url<T>(&mut self, url: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<Url>,
        Error: From<<T as TryInto<Url>>::Error>,
    {
        self.url = if let Some(url) = url { Some(url.try_into()?) } else { None };
        Ok(self)
    }
    ///ISO image metadata for media identification
    pub fn iso<T>(&mut self, iso: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<Iso>,
        Error: From<<T as TryInto<Iso>>::Error>,
    {
        self.iso = if let Some(iso) = iso { Some(iso.try_into()?) } else { None };
        Ok(self)
    }
    ///Path to the initrd within the media
    pub fn initrd<T>(&mut self, initrd: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<Initrd>,
        Error: From<<T as TryInto<Initrd>>::Error>,
    {
        self.initrd = if let Some(initrd) = initrd {
            Some(initrd.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///Path to the kernel within the media
    pub fn kernel<T>(&mut self, kernel: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<Kernel>,
        Error: From<<T as TryInto<Kernel>>::Error>,
    {
        self.kernel = if let Some(kernel) = kernel {
            Some(kernel.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///Installer configuration
    pub fn installer<T>(&mut self, installer: T) -> Result<&mut Self>
    where
        T: TryInto<Installer>,
        Error: From<<T as TryInto<Installer>>::Error>,
    {
        self.installers.push(installer.try_into()?);
        Ok(self)
    }
    /**
            Attempt to build [`Media`].

            If the element is not valid, an error is returned.
            */
    pub fn build(&self) -> Result<Media> {
        let arch = Clone::clone(
            self.arch.as_ref().ok_or(Error::BuilderMissingField("media", "arch"))?,
        );
        let live = Clone::clone(&self.live);
        let installer_attr = Clone::clone(&self.installer_attr);
        let installer_script = Clone::clone(&self.installer_script);
        let installer_reboots = Clone::clone(&self.installer_reboots);
        let eject_after_install = Clone::clone(&self.eject_after_install);
        let variant = Clone::clone(&self.variant);
        let url = Clone::clone(&self.url);
        let iso = Clone::clone(&self.iso);
        let initrd = Clone::clone(&self.initrd);
        let kernel = Clone::clone(&self.kernel);
        let installers = Clone::clone(&self.installers);
        Ok(Media {
            arch,
            live,
            installer_attr,
            installer_script,
            installer_reboots,
            eject_after_install,
            variant,
            url,
            iso,
            initrd,
            kernel,
            installers,
        })
    }
}
