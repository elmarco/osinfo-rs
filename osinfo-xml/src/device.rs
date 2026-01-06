//!A hardware device that can be associated with operating systems and platforms
use crate::{Error, Result, ToXml};
use std::str::FromStr;
pub mod bus_type;
use bus_type::BusType;
pub mod class;
use class::Class;
pub mod name;
use name::Name;
pub mod product;
use product::Product;
pub mod product_id;
use product_id::ProductId;
pub mod subsystem;
use subsystem::Subsystem;
pub mod vendor;
use vendor::Vendor;
pub mod vendor_id;
use vendor_id::VendorId;
///`<device/>` element
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Device {
    ///Unique identifier for the device
    pub id: crate::ConstrainedString<
        0usize,
        18446744073709551615usize,
        crate::RegexPattern0,
    >,
    ///Human-readable name of the device
    pub names: Vec<Name>,
    ///The bus type of the device
    pub bus_type: Option<BusType>,
    ///The device class
    pub class: Option<Class>,
    ///The vendor name of the device
    pub vendors: Vec<Vendor>,
    ///The vendor ID of the device
    pub vendor_id: Option<VendorId>,
    ///The product name of the device
    pub product: Option<Product>,
    ///The product ID of the device
    pub product_id: Option<ProductId>,
    ///The subsystem of the device
    pub subsystem: Option<Subsystem>,
}
impl ToXml for Device {
    type Builder = DeviceBuilder;
    fn to_xml<W>(&self, writer: &mut quick_xml::Writer<W>) -> Result<()>
    where
        W: std::io::Write,
    {
        use quick_xml::events::{Event, BytesStart, BytesEnd, BytesText};
        let mut xml_start = BytesStart::new("device");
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
                    let elem = &self.names;
                    elem.iter().all(|elem| false)
                })
                && ({
                    let elem = &self.bus_type;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
                && ({
                    let elem = &self.class;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
                && ({
                    let elem = &self.vendors;
                    elem.iter().all(|elem| false)
                })
                && ({
                    let elem = &self.vendor_id;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
                && ({
                    let elem = &self.product;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
                && ({
                    let elem = &self.product_id;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
                && ({
                    let elem = &self.subsystem;
                    elem.as_ref().map(|elem| false).unwrap_or(true)
                })
        };
        if empty {
            writer.write_event(Event::Empty(xml_start))?;
        } else {
            writer.write_event(Event::Start(xml_start))?;
            {
                let elem = &self.names;
                for elem in elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.bus_type;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.class;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.vendors;
                for elem in elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.vendor_id;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.product;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.product_id;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            {
                let elem = &self.subsystem;
                if let Some(elem) = elem {
                    elem.to_xml(writer)?;
                }
            }
            writer.write_event(Event::End(BytesEnd::new("device")))?;
        }
        Ok(())
    }
}
impl Device {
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
                "name" if Name::from_xml(&child).is_ok() => {
                    builder.name(Name::from_xml(&child)?)?;
                }
                "bus-type" if BusType::from_xml(&child).is_ok() => {
                    builder.bus_type(Some(BusType::from_xml(&child)?))?;
                }
                "class" if Class::from_xml(&child).is_ok() => {
                    builder.class(Some(Class::from_xml(&child)?))?;
                }
                "vendor" if Vendor::from_xml(&child).is_ok() => {
                    builder.vendor(Vendor::from_xml(&child)?)?;
                }
                "vendor-id" if VendorId::from_xml(&child).is_ok() => {
                    builder.vendor_id(Some(VendorId::from_xml(&child)?))?;
                }
                "product" if Product::from_xml(&child).is_ok() => {
                    builder.product(Some(Product::from_xml(&child)?))?;
                }
                "product-id" if ProductId::from_xml(&child).is_ok() => {
                    builder.product_id(Some(ProductId::from_xml(&child)?))?;
                }
                "subsystem" if Subsystem::from_xml(&child).is_ok() => {
                    builder.subsystem(Some(Subsystem::from_xml(&child)?))?;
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
impl core::fmt::Display for Device {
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
///`<device/>` builder
#[derive(Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct DeviceBuilder {
    ///Unique identifier for the device
    pub id: Option<
        crate::ConstrainedString<0usize, 18446744073709551615usize, crate::RegexPattern0>,
    >,
    ///Human-readable name of the device
    pub names: Vec<Name>,
    ///The bus type of the device
    pub bus_type: Option<BusType>,
    ///The device class
    pub class: Option<Class>,
    ///The vendor name of the device
    pub vendors: Vec<Vendor>,
    ///The vendor ID of the device
    pub vendor_id: Option<VendorId>,
    ///The product name of the device
    pub product: Option<Product>,
    ///The product ID of the device
    pub product_id: Option<ProductId>,
    ///The subsystem of the device
    pub subsystem: Option<Subsystem>,
}
impl DeviceBuilder {
    ///Unique identifier for the device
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
    ///Human-readable name of the device
    pub fn name<T>(&mut self, name: T) -> Result<&mut Self>
    where
        T: TryInto<Name>,
        Error: From<<T as TryInto<Name>>::Error>,
    {
        self.names.push(name.try_into()?);
        Ok(self)
    }
    ///The bus type of the device
    pub fn bus_type<T>(&mut self, bus_type: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<BusType>,
        Error: From<<T as TryInto<BusType>>::Error>,
    {
        self.bus_type = if let Some(bus_type) = bus_type {
            Some(bus_type.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///The device class
    pub fn class<T>(&mut self, class: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<Class>,
        Error: From<<T as TryInto<Class>>::Error>,
    {
        self.class = if let Some(class) = class {
            Some(class.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///The vendor name of the device
    pub fn vendor<T>(&mut self, vendor: T) -> Result<&mut Self>
    where
        T: TryInto<Vendor>,
        Error: From<<T as TryInto<Vendor>>::Error>,
    {
        self.vendors.push(vendor.try_into()?);
        Ok(self)
    }
    ///The vendor ID of the device
    pub fn vendor_id<T>(&mut self, vendor_id: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<VendorId>,
        Error: From<<T as TryInto<VendorId>>::Error>,
    {
        self.vendor_id = if let Some(vendor_id) = vendor_id {
            Some(vendor_id.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///The product name of the device
    pub fn product<T>(&mut self, product: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<Product>,
        Error: From<<T as TryInto<Product>>::Error>,
    {
        self.product = if let Some(product) = product {
            Some(product.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///The product ID of the device
    pub fn product_id<T>(&mut self, product_id: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<ProductId>,
        Error: From<<T as TryInto<ProductId>>::Error>,
    {
        self.product_id = if let Some(product_id) = product_id {
            Some(product_id.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    ///The subsystem of the device
    pub fn subsystem<T>(&mut self, subsystem: Option<T>) -> Result<&mut Self>
    where
        T: TryInto<Subsystem>,
        Error: From<<T as TryInto<Subsystem>>::Error>,
    {
        self.subsystem = if let Some(subsystem) = subsystem {
            Some(subsystem.try_into()?)
        } else {
            None
        };
        Ok(self)
    }
    /**
            Attempt to build [`Device`].

            If the element is not valid, an error is returned.
            */
    pub fn build(&self) -> Result<Device> {
        let id = Clone::clone(
            self.id.as_ref().ok_or(Error::BuilderMissingField("device", "id"))?,
        );
        let names = if self.names.is_empty() {
            return Err(Error::BuilderMissingField("device", "names"));
        } else {
            Clone::clone(&self.names)
        };
        let bus_type = Clone::clone(&self.bus_type);
        let class = Clone::clone(&self.class);
        let vendors = Clone::clone(&self.vendors);
        let vendor_id = Clone::clone(&self.vendor_id);
        let product = Clone::clone(&self.product);
        let product_id = Clone::clone(&self.product_id);
        let subsystem = Clone::clone(&self.subsystem);
        Ok(Device {
            id,
            names,
            bus_type,
            class,
            vendors,
            vendor_id,
            product,
            product_id,
            subsystem,
        })
    }
}
