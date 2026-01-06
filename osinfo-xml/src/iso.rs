//!ISO image metadata for media identification
use crate::{Error, Result, ToXml};
use std::str::FromStr;
pub mod application_id;
use application_id::ApplicationId;
pub mod publisher_id;
use publisher_id::PublisherId;
pub mod system_id;
use system_id::SystemId;
pub mod volume_id;
use volume_id::VolumeId;
pub mod volume_size;
use volume_size::VolumeSize;
use crate::l10n_language::L10nLanguage;
///`<iso/>` element
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Iso {
    ///Volume ID from the ISO primary volume descriptor
    pub volume_id: Option<VolumeId>,
    ///Publisher ID from the ISO primary volume descriptor
    pub publisher_id: Option<PublisherId>,
    ///Application ID from the ISO primary volume descriptor
    pub application_id: Option<ApplicationId>,
    ///System ID from the ISO primary volume descriptor
    pub system_id: Option<SystemId>,
    ///Expected volume size in bytes
    pub volume_size: Option<VolumeSize>,
    ///Localization language for the media
    pub l10n_languages: Vec<L10nLanguage>,
}
impl ToXml for Iso {
    type Builder = IsoBuilder;
    fn to_xml<W>(&self, writer: &mut quick_xml::Writer<W>) -> Result<()>
    where
        W: std::io::Write,
    {
        use quick_xml::events::{Event, BytesStart, BytesEnd, BytesText};
        let mut xml_start = BytesStart::new("iso");
        let empty = {
            true
                && ({
                    let elem = &self.volume_id;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
                && ({
                    let elem = &self.publisher_id;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
                && ({
                    let elem = &self.application_id;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
                && ({
                    let elem = &self.system_id;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
                && ({
                    let elem = &self.volume_size;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
                && ({
                    let elem = &self.l10n_languages;
                    elem.iter().all(|elem| false)
                })
        };
        if empty {
            writer.write_event(Event::Empty(xml_start))?;
        } else {
            writer.write_event(Event::Start(xml_start))?;
            {
                let elem = &self.volume_id;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.publisher_id;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.application_id;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.system_id;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.volume_size;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.l10n_languages;
                for elem in elem {
                    elem.to_xml(writer)?;
                }
            }
            writer.write_event(Event::End(BytesEnd::new("iso")))?;
        }
        Ok(())
    }
}
impl Iso {
    pub fn from_xml(node: &roxmltree::Node) -> Result<Self> {
        let mut builder = Self::builder();
        for child in node.children() {
            match child.tag_name().name() {
                "volume-id" if VolumeId::from_xml(&child).is_ok() => {
                    builder.volume_id(Some(VolumeId::from_xml(&child)?))?;
                }
                "publisher-id" if PublisherId::from_xml(&child).is_ok() => {
                    builder.publisher_id(Some(PublisherId::from_xml(&child)?))?;
                }
                "application-id" if ApplicationId::from_xml(&child).is_ok() => {
                    builder.application_id(Some(ApplicationId::from_xml(&child)?))?;
                }
                "system-id" if SystemId::from_xml(&child).is_ok() => {
                    builder.system_id(Some(SystemId::from_xml(&child)?))?;
                }
                "volume-size" if VolumeSize::from_xml(&child).is_ok() => {
                    builder.volume_size(Some(VolumeSize::from_xml(&child)?))?;
                }
                "l10n-language" if L10nLanguage::from_xml(&child).is_ok() => {
                    builder.l10n_language(L10nLanguage::from_xml(&child)?)?;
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
impl core::fmt::Display for Iso {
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
///`<iso/>` builder
#[derive(Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct IsoBuilder {
    ///Volume ID from the ISO primary volume descriptor
    pub volume_id: Option<VolumeId>,
    ///Publisher ID from the ISO primary volume descriptor
    pub publisher_id: Option<PublisherId>,
    ///Application ID from the ISO primary volume descriptor
    pub application_id: Option<ApplicationId>,
    ///System ID from the ISO primary volume descriptor
    pub system_id: Option<SystemId>,
    ///Expected volume size in bytes
    pub volume_size: Option<VolumeSize>,
    ///Localization language for the media
    pub l10n_languages: Vec<L10nLanguage>,
}
impl IsoBuilder {
    ///Volume ID from the ISO primary volume descriptor
    pub fn volume_id<T>(&mut self, volume_id: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<VolumeId>,
        Error: From<<T as TryInto<VolumeId>>::Error>,
    {
        self.volume_id = if let Some(volume_id) = volume_id {
            Some(volume_id.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///Publisher ID from the ISO primary volume descriptor
    pub fn publisher_id<T>(&mut self, publisher_id: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<PublisherId>,
        Error: From<<T as TryInto<PublisherId>>::Error>,
    {
        self.publisher_id = if let Some(publisher_id) = publisher_id {
            Some(publisher_id.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///Application ID from the ISO primary volume descriptor
    pub fn application_id<T>(&mut self, application_id: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<ApplicationId>,
        Error: From<<T as TryInto<ApplicationId>>::Error>,
    {
        self.application_id = if let Some(application_id) = application_id {
            Some(application_id.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///System ID from the ISO primary volume descriptor
    pub fn system_id<T>(&mut self, system_id: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<SystemId>,
        Error: From<<T as TryInto<SystemId>>::Error>,
    {
        self.system_id = if let Some(system_id) = system_id {
            Some(system_id.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///Expected volume size in bytes
    pub fn volume_size<T>(&mut self, volume_size: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<VolumeSize>,
        Error: From<<T as TryInto<VolumeSize>>::Error>,
    {
        self.volume_size = if let Some(volume_size) = volume_size {
            Some(volume_size.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///Localization language for the media
    pub fn l10n_language<T>(&mut self, l10n_language: T) -> Result<&mut Self>
    where
        T: TryInto<L10nLanguage>,
        Error: From<<T as TryInto<L10nLanguage>>::Error>,
    {
        self.l10n_languages.push(l10n_language.try_into()?);
        Ok(self)
    }
    /**
            Attempt to build [`Iso`].

            If the element is not valid, an error is returned.
            */
    pub fn build(&self) -> Result<Iso> {
        let volume_id = Clone::clone(&self.volume_id);
        let publisher_id = Clone::clone(&self.publisher_id);
        let application_id = Clone::clone(&self.application_id);
        let system_id = Clone::clone(&self.system_id);
        let volume_size = Clone::clone(&self.volume_size);
        let l10n_languages = Clone::clone(&self.l10n_languages);
        Ok(Iso {
            volume_id,
            publisher_id,
            application_id,
            system_id,
            volume_size,
            l10n_languages,
        })
    }
}
