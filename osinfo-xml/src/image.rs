//!A pre-installed disk image for a guest operating system
use crate::{Error, Result, ToXml};
use std::str::FromStr;
pub mod url;
use url::Url;
pub mod variant;
use variant::Variant;
use crate::archnames::Archnames;
use crate::bool::Bool;
use crate::imageformats::Imageformats;
///`<image/>` element
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Image {
    ///The target hardware architecture of this image
    pub arch: Archnames,
    ///The image format
    pub format: Imageformats,
    ///Whether the image supports cloud-init customizations
    pub cloud_init: Option<Bool>,
    ///The OS variant for this image
    pub variant: Option<Variant>,
    ///The URL to this image
    pub url: Option<Url>,
}
impl ToXml for Image {
    type Builder = ImageBuilder;
    fn to_xml<W>(&self, writer: &mut quick_xml::Writer<W>) -> Result<()>
    where
        W: std::io::Write,
    {
        use quick_xml::events::{Event, BytesStart, BytesEnd, BytesText};
        let mut xml_start = BytesStart::new("image");
        {
            let elem = &self.arch;
            xml_start
                .push_attribute((
                    &b"arch"[..],
                    quick_xml::escape::escape(&elem.to_string()).as_bytes(),
                ));
        }
        {
            let elem = &self.format;
            xml_start
                .push_attribute((
                    &b"format"[..],
                    quick_xml::escape::escape(&elem.to_string()).as_bytes(),
                ));
        }
        {
            let elem = &self.cloud_init;
            if let Some(elem) = elem {
                xml_start
                    .push_attribute((
                        &b"cloud-init"[..],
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
            writer.write_event(Event::End(BytesEnd::new("image")))?;
        }
        Ok(())
    }
}
impl Image {
    pub fn from_xml(node: &roxmltree::Node) -> Result<Self> {
        let mut builder = Self::builder();
        if let Some(val) = node.attribute("arch") {
            builder.arch(Archnames::from_str(val)?)?;
        }
        if let Some(val) = node.attribute("format") {
            builder.format(Imageformats::from_str(val)?)?;
        }
        if let Some(val) = node.attribute("cloud-init") {
            builder.cloud_init(Some(Bool::from_str(val)?))?;
        }
        for child in node.children() {
            match child.tag_name().name() {
                "variant" if Variant::from_xml(&child).is_ok() => {
                    builder.variant(Some(Variant::from_xml(&child)?))?;
                }
                "url" if Url::from_xml(&child).is_ok() => {
                    builder.url(Some(Url::from_xml(&child)?))?;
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
impl core::fmt::Display for Image {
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
///`<image/>` builder
#[derive(Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct ImageBuilder {
    ///The target hardware architecture of this image
    pub arch: Option<Archnames>,
    ///The image format
    pub format: Option<Imageformats>,
    ///Whether the image supports cloud-init customizations
    pub cloud_init: Option<Bool>,
    ///The OS variant for this image
    pub variant: Option<Variant>,
    ///The URL to this image
    pub url: Option<Url>,
}
impl ImageBuilder {
    ///The target hardware architecture of this image
    pub fn arch<T>(&mut self, arch: T) -> Result<&mut Self>
    where
        T: TryInto<Archnames>,
        Error: From<<T as TryInto<Archnames>>::Error>,
    {
        self.arch = Some(arch.try_into()?);
        Ok(self)
    }
    ///The image format
    pub fn format<T>(&mut self, format: T) -> Result<&mut Self>
    where
        T: TryInto<Imageformats>,
        Error: From<<T as TryInto<Imageformats>>::Error>,
    {
        self.format = Some(format.try_into()?);
        Ok(self)
    }
    ///Whether the image supports cloud-init customizations
    pub fn cloud_init<T>(&mut self, cloud_init: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<Bool>,
        Error: From<<T as TryInto<Bool>>::Error>,
    {
        self.cloud_init = if let Some(cloud_init) = cloud_init {
            Some(cloud_init.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///The OS variant for this image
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
    ///The URL to this image
    pub fn url<T>(&mut self, url: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<Url>,
        Error: From<<T as TryInto<Url>>::Error>,
    {
        self.url = if let Some(url) = url { Some(url.try_into()?) } else { None };
        Ok(self)
    }
    /**
            Attempt to build [`Image`].

            If the element is not valid, an error is returned.
            */
    pub fn build(&self) -> Result<Image> {
        let arch = Clone::clone(
            self.arch.as_ref().ok_or(Error::BuilderMissingField("image", "arch"))?,
        );
        let format = Clone::clone(
            self.format.as_ref().ok_or(Error::BuilderMissingField("image", "format"))?,
        );
        let cloud_init = Clone::clone(&self.cloud_init);
        let variant = Clone::clone(&self.variant);
        let url = Clone::clone(&self.url);
        Ok(Image {
            arch,
            format,
            cloud_init,
            variant,
            url,
        })
    }
}
