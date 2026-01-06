//!A configuration parameter
use crate::{Error, Result, ToXml};
use std::str::FromStr;
///`<param/>` element
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Param {
    ///Parameter name
    pub name: String,
    ///Parameter policy (none, required, or optional)
    pub policy: crate::ConstrainedString<
        0usize,
        18446744073709551615usize,
        crate::RegexPattern8,
    >,
    ///Reference to a datamap for value mapping
    pub value_map: Option<String>,
}
impl ToXml for Param {
    type Builder = ParamBuilder;
    fn to_xml<W>(&self, writer: &mut quick_xml::Writer<W>) -> Result<()>
    where
        W: std::io::Write,
    {
        use quick_xml::events::{Event, BytesStart, BytesEnd, BytesText};
        let mut xml_start = BytesStart::new("param");
        {
            let elem = &self.name;
            xml_start
                .push_attribute((
                    &b"name"[..],
                    quick_xml::escape::escape(&elem.to_string()).as_bytes(),
                ));
        }
        {
            let elem = &self.policy;
            xml_start
                .push_attribute((
                    &b"policy"[..],
                    quick_xml::escape::escape(&elem.to_string()).as_bytes(),
                ));
        }
        {
            let elem = &self.value_map;
            if let Some(elem) = elem {
                xml_start
                    .push_attribute((
                        &b"value-map"[..],
                        quick_xml::escape::escape(&elem.to_string()).as_bytes(),
                    ));
            }
        }
        let empty = { true };
        if empty {
            writer.write_event(Event::Empty(xml_start))?;
        } else {
            writer.write_event(Event::Start(xml_start))?;
            writer.write_event(Event::End(BytesEnd::new("param")))?;
        }
        Ok(())
    }
}
impl Param {
    pub fn from_xml(node: &roxmltree::Node) -> Result<Self> {
        let mut builder = Self::builder();
        if let Some(val) = node.attribute("name") {
            builder.name(val)?;
        }
        if let Some(val) = node.attribute("policy") {
            builder
                .policy(
                    val
                        .parse::<
                            crate::ConstrainedString<
                                0usize,
                                18446744073709551615usize,
                                crate::RegexPattern8,
                            >,
                        >()
                        .map_err(|e| Error::ParseError("policy", Box::new(e)))?,
                )?;
        }
        if let Some(val) = node.attribute("value-map") {
            builder.value_map(Some(val))?;
        }
        for child in node.children() {
            match child.tag_name().name() {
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
impl core::fmt::Display for Param {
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
///`<param/>` builder
#[derive(Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct ParamBuilder {
    ///Parameter name
    pub name: Option<String>,
    ///Parameter policy (none, required, or optional)
    pub policy: Option<
        crate::ConstrainedString<0usize, 18446744073709551615usize, crate::RegexPattern8>,
    >,
    ///Reference to a datamap for value mapping
    pub value_map: Option<String>,
}
impl ParamBuilder {
    ///Parameter name
    pub fn name<T>(&mut self, name: T) -> Result<&mut Self>
    where
        T: TryInto<String>,
        Error: From<<T as TryInto<String>>::Error>,
    {
        self.name = Some(name.try_into()?);
        Ok(self)
    }
    ///Parameter policy (none, required, or optional)
    pub fn policy<T>(&mut self, policy: T) -> Result<&mut Self>
    where
        T: TryInto<
            crate::ConstrainedString<
                0usize,
                18446744073709551615usize,
                crate::RegexPattern8,
            >,
        >,
        Error: From<
            <T as TryInto<
                crate::ConstrainedString<
                    0usize,
                    18446744073709551615usize,
                    crate::RegexPattern8,
                >,
            >>::Error,
        >,
    {
        self.policy = Some(policy.try_into()?);
        Ok(self)
    }
    ///Reference to a datamap for value mapping
    pub fn value_map<T>(&mut self, value_map: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<String>,
        Error: From<<T as TryInto<String>>::Error>,
    {
        self.value_map = if let Some(value_map) = value_map {
            Some(value_map.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    /**
            Attempt to build [`Param`].

            If the element is not valid, an error is returned.
            */
    pub fn build(&self) -> Result<Param> {
        let name = Clone::clone(
            self.name.as_ref().ok_or(Error::BuilderMissingField("param", "name"))?,
        );
        let policy = Clone::clone(
            self.policy.as_ref().ok_or(Error::BuilderMissingField("param", "policy"))?,
        );
        let value_map = Clone::clone(&self.value_map);
        Ok(Param { name, policy, value_map })
    }
}
