use crate::{Error, Result, ToXml};
use std::str::FromStr;
///Device class value
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ClassChoice {
    ///Audio device
    Audio,
    ///Block storage device
    Block,
    ///Console device
    Console,
    ///Chipset device
    Chipset,
    ///USB controller device
    ControllerUsb,
    ///Filesystem device
    Filesystem,
    ///Input device
    Input,
    ///Memory balloon device
    MemoryBalloon,
    ///Network device
    Net,
    ///Video/graphics device
    Video,
    ///Watchdog device
    Watchdog,
    ///Random number generator device
    Rng,
}
impl ToXml for ClassChoice {
    type Builder = ClassChoiceBuilder;
    fn to_xml<W>(&self, writer: &mut quick_xml::Writer<W>) -> Result<()>
    where
        W: std::io::Write,
    {
        use quick_xml::events::{BytesEnd, BytesStart, BytesText, Event};
        match self {
            Self::Audio => {
                writer.write_event(Event::Text(BytesText::new("audio")))?;
            }
            Self::Block => {
                writer.write_event(Event::Text(BytesText::new("block")))?;
            }
            Self::Console => {
                writer.write_event(Event::Text(BytesText::new("console")))?;
            }
            Self::Chipset => {
                writer.write_event(Event::Text(BytesText::new("chipset")))?;
            }
            Self::ControllerUsb => {
                writer.write_event(Event::Text(BytesText::new("controller.usb")))?;
            }
            Self::Filesystem => {
                writer.write_event(Event::Text(BytesText::new("filesystem")))?;
            }
            Self::Input => {
                writer.write_event(Event::Text(BytesText::new("input")))?;
            }
            Self::MemoryBalloon => {
                writer.write_event(Event::Text(BytesText::new("memory.balloon")))?;
            }
            Self::Net => {
                writer.write_event(Event::Text(BytesText::new("net")))?;
            }
            Self::Video => {
                writer.write_event(Event::Text(BytesText::new("video")))?;
            }
            Self::Watchdog => {
                writer.write_event(Event::Text(BytesText::new("watchdog")))?;
            }
            Self::Rng => {
                writer.write_event(Event::Text(BytesText::new("rng")))?;
            }
        }
        Ok(())
    }
}
impl core::fmt::Display for ClassChoice {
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
impl ClassChoice {
    pub fn from_xml(
        node: &roxmltree::Node,
        from_child: &mut Option<roxmltree::Node>,
    ) -> Result<ClassChoice> {
        let mut builder = ClassChoice::builder();
        loop {
            let Some(child) = from_child else {
                break;
            };
            match child.node_type() {
                roxmltree::NodeType::Element => {
                    match child.tag_name().name() {
                        _ => {}
                    }
                }
                roxmltree::NodeType::Text => {
                    if let Some(val) = child.text() {
                        match val {
                            "audio" => {
                                builder.audio()?;
                            }
                            "block" => {
                                builder.block()?;
                            }
                            "chipset" => {
                                builder.chipset()?;
                            }
                            "console" => {
                                builder.console()?;
                            }
                            "controller.usb" => {
                                builder.controller_usb()?;
                            }
                            "filesystem" => {
                                builder.filesystem()?;
                            }
                            "input" => {
                                builder.input()?;
                            }
                            "memory.balloon" => {
                                builder.memory_balloon()?;
                            }
                            "net" => {
                                builder.net()?;
                            }
                            "rng" => {
                                builder.rng()?;
                            }
                            "video" => {
                                builder.video()?;
                            }
                            "watchdog" => {
                                builder.watchdog()?;
                            }
                            _ => {}
                        }
                    }
                }
                _ => {}
            }
            *from_child = child.next_sibling();
            if let Ok(build) = builder.build() {
                return Ok(build);
            }
        }
        builder.build()
    }
    pub fn to_xml_attr(
        &self,
        xml_start: &mut quick_xml::events::BytesStart<'_>,
    ) -> Result<()> {
        match self {
            Self::Audio => {}
            Self::Block => {}
            Self::Console => {}
            Self::Chipset => {}
            Self::ControllerUsb => {}
            Self::Filesystem => {}
            Self::Input => {}
            Self::MemoryBalloon => {}
            Self::Net => {}
            Self::Video => {}
            Self::Watchdog => {}
            Self::Rng => {}
        }
        Ok(())
    }
    pub fn is_empty(&self) -> bool {
        self.to_string().is_empty()
    }
}
impl FromStr for ClassChoice {
    type Err = Error;
    fn from_str(s: &str) -> Result<Self> {
        let mut builder = Self::builder();
        match s {
            "audio" => {
                builder.audio()?;
            }
            "block" => {
                builder.block()?;
            }
            "chipset" => {
                builder.chipset()?;
            }
            "console" => {
                builder.console()?;
            }
            "controller.usb" => {
                builder.controller_usb()?;
            }
            "filesystem" => {
                builder.filesystem()?;
            }
            "input" => {
                builder.input()?;
            }
            "memory.balloon" => {
                builder.memory_balloon()?;
            }
            "net" => {
                builder.net()?;
            }
            "rng" => {
                builder.rng()?;
            }
            "video" => {
                builder.video()?;
            }
            "watchdog" => {
                builder.watchdog()?;
            }
            other => {
                dbg!(other);
            }
        }
        builder.build()
    }
}
#[derive(Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct ClassChoiceBuilder {
    ///Audio device
    audio: Option<()>,
    ///Block storage device
    block: Option<()>,
    ///Console device
    console: Option<()>,
    ///Chipset device
    chipset: Option<()>,
    ///USB controller device
    controller_usb: Option<()>,
    ///Filesystem device
    filesystem: Option<()>,
    ///Input device
    input: Option<()>,
    ///Memory balloon device
    memory_balloon: Option<()>,
    ///Network device
    net: Option<()>,
    ///Video/graphics device
    video: Option<()>,
    ///Watchdog device
    watchdog: Option<()>,
    ///Random number generator device
    rng: Option<()>,
}
impl ClassChoiceBuilder {
    ///Audio device
    pub fn audio(&mut self) -> Result<&mut Self> {
        self.audio = Some(());
        Ok(self)
    }
    ///Block storage device
    pub fn block(&mut self) -> Result<&mut Self> {
        self.block = Some(());
        Ok(self)
    }
    ///Console device
    pub fn console(&mut self) -> Result<&mut Self> {
        self.console = Some(());
        Ok(self)
    }
    ///Chipset device
    pub fn chipset(&mut self) -> Result<&mut Self> {
        self.chipset = Some(());
        Ok(self)
    }
    ///USB controller device
    pub fn controller_usb(&mut self) -> Result<&mut Self> {
        self.controller_usb = Some(());
        Ok(self)
    }
    ///Filesystem device
    pub fn filesystem(&mut self) -> Result<&mut Self> {
        self.filesystem = Some(());
        Ok(self)
    }
    ///Input device
    pub fn input(&mut self) -> Result<&mut Self> {
        self.input = Some(());
        Ok(self)
    }
    ///Memory balloon device
    pub fn memory_balloon(&mut self) -> Result<&mut Self> {
        self.memory_balloon = Some(());
        Ok(self)
    }
    ///Network device
    pub fn net(&mut self) -> Result<&mut Self> {
        self.net = Some(());
        Ok(self)
    }
    ///Video/graphics device
    pub fn video(&mut self) -> Result<&mut Self> {
        self.video = Some(());
        Ok(self)
    }
    ///Watchdog device
    pub fn watchdog(&mut self) -> Result<&mut Self> {
        self.watchdog = Some(());
        Ok(self)
    }
    ///Random number generator device
    pub fn rng(&mut self) -> Result<&mut Self> {
        self.rng = Some(());
        Ok(self)
    }
    pub fn build(&self) -> Result<ClassChoice> {
        if self.audio.is_some() {
            return Ok(ClassChoice::Audio);
        }
        if self.block.is_some() {
            return Ok(ClassChoice::Block);
        }
        if self.console.is_some() {
            return Ok(ClassChoice::Console);
        }
        if self.chipset.is_some() {
            return Ok(ClassChoice::Chipset);
        }
        if self.controller_usb.is_some() {
            return Ok(ClassChoice::ControllerUsb);
        }
        if self.filesystem.is_some() {
            return Ok(ClassChoice::Filesystem);
        }
        if self.input.is_some() {
            return Ok(ClassChoice::Input);
        }
        if self.memory_balloon.is_some() {
            return Ok(ClassChoice::MemoryBalloon);
        }
        if self.net.is_some() {
            return Ok(ClassChoice::Net);
        }
        if self.video.is_some() {
            return Ok(ClassChoice::Video);
        }
        if self.watchdog.is_some() {
            return Ok(ClassChoice::Watchdog);
        }
        if self.rng.is_some() {
            return Ok(ClassChoice::Rng);
        }
        Err(Error::BuilderVariant("ClassChoice"))
    }
}
