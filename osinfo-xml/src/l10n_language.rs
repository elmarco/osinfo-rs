//!Localization language for the media
use crate::{Error, Result, ToXml};
use std::str::FromStr;
use crate::bool::Bool;
///`<l10n-language/>` element
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct L10nLanguage {
    ///Whether the language value is a regex pattern
    pub regex: Option<Bool>,
    ///Reference to a datamap for language mapping
    pub l10n_language_map: Option<
        crate::ConstrainedString<0usize, 18446744073709551615usize, crate::RegexPattern0>,
    >,
    ///Language code or regex pattern
    pub value: String,
}
impl ToXml for L10nLanguage {
    type Builder = L10nLanguageBuilder;
    fn to_xml<W>(&self, writer: &mut quick_xml::Writer<W>) -> Result<()>
    where
        W: std::io::Write,
    {
        use quick_xml::events::{Event, BytesStart, BytesEnd, BytesText};
        let mut xml_start = BytesStart::new("l10n-language");
        {
            let elem = &self.regex;
            if let Some(elem) = elem {
                xml_start
                    .push_attribute((
                        &b"regex"[..],
                        quick_xml::escape::escape(&elem.to_string()).as_bytes(),
                    ));
            }
        }
        {
            let elem = &self.l10n_language_map;
            if let Some(elem) = elem {
                xml_start
                    .push_attribute((
                        &b"l10n-language-map"[..],
                        quick_xml::escape::escape(&elem.to_string()).as_bytes(),
                    ));
            }
        }
        let empty = {
            true
                && ({
                    let elem = &self.value;
                    false
                })
        };
        if empty {
            writer.write_event(Event::Empty(xml_start))?;
        } else {
            writer.write_event(Event::Start(xml_start))?;
            {
                let elem = &self.value;
                writer.write_event(Event::Text(BytesText::new(&elem.to_string())))?;
            }
            writer.write_event(Event::End(BytesEnd::new("l10n-language")))?;
        }
        Ok(())
    }
}
impl L10nLanguage {
    pub fn from_xml(node: &roxmltree::Node) -> Result<Self> {
        let mut builder = Self::builder();
        if let Some(val) = node.attribute("regex") {
            builder.regex(Some(Bool::from_str(val)?))?;
        }
        if let Some(val) = node.attribute("l10n-language-map") {
            builder
                .l10n_language_map(
                    Some(
                        val
                            .parse::<
                                crate::ConstrainedString<
                                    0usize,
                                    18446744073709551615usize,
                                    crate::RegexPattern0,
                                >,
                            >()
                            .map_err(|e| Error::ParseError(
                                "l10n_language_map",
                                Box::new(e),
                            ))?,
                    ),
                )?;
        }
        for child in node.children() {
            match child.tag_name().name() {
                _ => continue,
            }
        }
        if let Some(val) = node.text() {
            match val {
                _ => {
                    builder.value(val)?;
                }
            }
        }
        builder.build()
    }
}
impl core::fmt::Display for L10nLanguage {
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
///`<l10n-language/>` builder
#[derive(Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct L10nLanguageBuilder {
    ///Whether the language value is a regex pattern
    pub regex: Option<Bool>,
    ///Reference to a datamap for language mapping
    pub l10n_language_map: Option<
        crate::ConstrainedString<0usize, 18446744073709551615usize, crate::RegexPattern0>,
    >,
    ///Language code or regex pattern
    pub value: Option<String>,
}
impl L10nLanguageBuilder {
    ///Whether the language value is a regex pattern
    pub fn regex<T>(&mut self, regex: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<Bool>,
        Error: From<<T as TryInto<Bool>>::Error>,
    {
        self.regex = if let Some(regex) = regex {
            Some(regex.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///Reference to a datamap for language mapping
    pub fn l10n_language_map<T>(
        &mut self,
        l10n_language_map: Option<T>,
    ) -> Result<&mut Self>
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
        self.l10n_language_map = if let Some(l10n_language_map) = l10n_language_map {
            Some(l10n_language_map.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///Language code or regex pattern
    pub fn value<T>(&mut self, value: T) -> Result<&mut Self>
    where
        T: TryInto<String>,
        Error: From<<T as TryInto<String>>::Error>,
    {
        self.value = Some(value.try_into()?);
        Ok(self)
    }
    /**
            Attempt to build [`L10nLanguage`].

            If the element is not valid, an error is returned.
            */
    pub fn build(&self) -> Result<L10nLanguage> {
        let regex = Clone::clone(&self.regex);
        let l10n_language_map = Clone::clone(&self.l10n_language_map);
        let value = Clone::clone(
            self
                .value
                .as_ref()
                .ok_or(Error::BuilderMissingField("l10n-language", "value"))?,
        );
        Ok(L10nLanguage {
            regex,
            l10n_language_map,
            value,
        })
    }
}
