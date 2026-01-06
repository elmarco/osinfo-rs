//!The required format of avatar for an install script
use crate::{Error, Result, ToXml};
use std::str::FromStr;
pub mod alpha;
use alpha::Alpha;
pub mod height;
use height::Height;
pub mod mime_type;
use mime_type::MimeType;
pub mod width;
use width::Width;
///`<avatar-format/>` element
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AvatarFormat {
    ///The allowed MIME types for the avatar
    pub mime_types: Vec<MimeType>,
    ///The required width (in pixels) of the avatar
    pub width: Option<Width>,
    ///The required height (in pixels) of the avatar
    pub height: Option<Height>,
    ///Whether alpha channel is supported in the avatar
    pub alpha: Option<Alpha>,
}
impl ToXml for AvatarFormat {
    type Builder = AvatarFormatBuilder;
    fn to_xml<W>(&self, writer: &mut quick_xml::Writer<W>) -> Result<()>
    where
        W: std::io::Write,
    {
        use quick_xml::events::{Event, BytesStart, BytesEnd, BytesText};
        let mut xml_start = BytesStart::new("avatar-format");
        let empty = {
            true
                && ({
                    let elem = &self.mime_types;
                    elem.iter().all(|elem| false)
                })
                && ({
                    let elem = &self.width;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
                && ({
                    let elem = &self.height;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
                && ({
                    let elem = &self.alpha;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
        };
        if empty {
            writer.write_event(Event::Empty(xml_start))?;
        } else {
            writer.write_event(Event::Start(xml_start))?;
            {
                let elem = &self.mime_types;
                for elem in elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.width;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.height;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.alpha;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            writer.write_event(Event::End(BytesEnd::new("avatar-format")))?;
        }
        Ok(())
    }
}
impl AvatarFormat {
    pub fn from_xml(node: &roxmltree::Node) -> Result<Self> {
        let mut builder = Self::builder();
        for child in node.children() {
            match child.tag_name().name() {
                "mime-type" if MimeType::from_xml(&child).is_ok() => {
                    builder.mime_type(MimeType::from_xml(&child)?)?;
                }
                "width" if Width::from_xml(&child).is_ok() => {
                    builder.width(Some(Width::from_xml(&child)?))?;
                }
                "height" if Height::from_xml(&child).is_ok() => {
                    builder.height(Some(Height::from_xml(&child)?))?;
                }
                "alpha" if Alpha::from_xml(&child).is_ok() => {
                    builder.alpha(Some(Alpha::from_xml(&child)?))?;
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
impl core::fmt::Display for AvatarFormat {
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
///`<avatar-format/>` builder
#[derive(Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct AvatarFormatBuilder {
    ///The allowed MIME types for the avatar
    pub mime_types: Vec<MimeType>,
    ///The required width (in pixels) of the avatar
    pub width: Option<Width>,
    ///The required height (in pixels) of the avatar
    pub height: Option<Height>,
    ///Whether alpha channel is supported in the avatar
    pub alpha: Option<Alpha>,
}
impl AvatarFormatBuilder {
    ///The allowed MIME types for the avatar
    pub fn mime_type<T>(&mut self, mime_type: T) -> Result<&mut Self>
    where
        T: TryInto<MimeType>,
        Error: From<<T as TryInto<MimeType>>::Error>,
    {
        self.mime_types.push(mime_type.try_into()?);
        Ok(self)
    }
    ///The required width (in pixels) of the avatar
    pub fn width<T>(&mut self, width: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<Width>,
        Error: From<<T as TryInto<Width>>::Error>,
    {
        self.width = if let Some(width) = width {
            Some(width.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///The required height (in pixels) of the avatar
    pub fn height<T>(&mut self, height: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<Height>,
        Error: From<<T as TryInto<Height>>::Error>,
    {
        self.height = if let Some(height) = height {
            Some(height.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///Whether alpha channel is supported in the avatar
    pub fn alpha<T>(&mut self, alpha: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<Alpha>,
        Error: From<<T as TryInto<Alpha>>::Error>,
    {
        self.alpha = if let Some(alpha) = alpha {
            Some(alpha.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    /**
            Attempt to build [`AvatarFormat`].

            If the element is not valid, an error is returned.
            */
    pub fn build(&self) -> Result<AvatarFormat> {
        let mime_types = if self.mime_types.is_empty() {
            return Err(Error::BuilderMissingField("avatar-format", "mime_types"));
        } else {
            Clone::clone(&self.mime_types)
        };
        let width = Clone::clone(&self.width);
        let height = Clone::clone(&self.height);
        let alpha = Clone::clone(&self.alpha);
        Ok(AvatarFormat {
            mime_types,
            width,
            height,
            alpha,
        })
    }
}
