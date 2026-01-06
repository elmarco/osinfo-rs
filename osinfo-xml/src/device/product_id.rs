//!The product ID of the device
use crate::{Error, Result, ToXml};
use std::str::FromStr;
pub mod product_id_choice;
use product_id_choice::ProductIdChoice;
///`<product-id/>` element
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ProductId {
    ///Product ID value (hexadecimal)
    pub product_id_choice: ProductIdChoice,
}
impl ToXml for ProductId {
    type Builder = ProductIdBuilder;
    fn to_xml<W>(&self, writer: &mut quick_xml::Writer<W>) -> Result<()>
    where
        W: std::io::Write,
    {
        use quick_xml::events::{Event, BytesStart, BytesEnd, BytesText};
        let mut xml_start = BytesStart::new("product-id");
        {
            let elem = &self.product_id_choice;
            elem.to_xml_attr(&mut xml_start)?;
        }
        let empty = {
            true
                && ({
                    let elem = &self.product_id_choice;
                    elem.is_empty()
                })
        };
        if empty {
            writer.write_event(Event::Empty(xml_start))?;
        } else {
            writer.write_event(Event::Start(xml_start))?;
            {
                let elem = &self.product_id_choice;
                elem.to_xml(writer)?;
            }
            writer.write_event(Event::End(BytesEnd::new("product-id")))?;
        }
        Ok(())
    }
}
impl ProductId {
    pub fn from_xml(node: &roxmltree::Node) -> Result<Self> {
        let mut builder = Self::builder();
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
        let child = &mut node.first_child();
        if let Ok(val) = ProductIdChoice::from_xml(node, child) {
            builder.product_id_choice(val)?;
        }
        builder.build()
    }
}
impl core::fmt::Display for ProductId {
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
///`<product-id/>` builder
#[derive(Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct ProductIdBuilder {
    ///Product ID value (hexadecimal)
    pub product_id_choice: Option<ProductIdChoice>,
}
impl ProductIdBuilder {
    ///Product ID value (hexadecimal)
    pub fn product_id_choice<T>(&mut self, product_id_choice: T) -> Result<&mut Self>
    where
        T: TryInto<ProductIdChoice>,
        Error: From<<T as TryInto<ProductIdChoice>>::Error>,
    {
        self.product_id_choice = Some(product_id_choice.try_into()?);
        Ok(self)
    }
    /**
            Attempt to build [`ProductId`].

            If the element is not valid, an error is returned.
            */
    pub fn build(&self) -> Result<ProductId> {
        let product_id_choice = Clone::clone(
            self
                .product_id_choice
                .as_ref()
                .ok_or(Error::BuilderMissingField("product-id", "product_id_choice"))?,
        );
        Ok(ProductId { product_id_choice })
    }
}
