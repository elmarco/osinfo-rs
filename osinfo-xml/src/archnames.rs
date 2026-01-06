use crate::{Error, Result, ToXml};
use std::str::FromStr;
///CPU architecture name
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Archnames {
    ///ARM 64-bit architecture
    Aarch64,
    ///DEC Alpha architecture
    Alpha,
    ///ARM v6 little-endian architecture
    Armv6l,
    ///ARM v7 little-endian architecture
    Armv7l,
    ///Axis CRIS architecture
    Cris,
    ///Intel 32-bit x86 architecture
    I686,
    ///Intel Itanium 64-bit architecture
    Ia64,
    ///LoongArch 64-bit architecture
    Loongarch64,
    ///LatticeMico32 architecture
    Lm32,
    ///Motorola 68000 architecture
    M68k,
    ///Xilinx MicroBlaze big-endian architecture
    Microblaze,
    ///Xilinx MicroBlaze little-endian architecture
    Microblazeel,
    ///MIPS big-endian architecture
    Mips,
    ///MIPS little-endian architecture
    Mipsel,
    ///MIPS 64-bit big-endian architecture
    Mips64,
    ///MIPS 64-bit little-endian architecture
    Mips64el,
    ///OpenRISC architecture
    Openrisc,
    ///HP PA-RISC architecture
    Parisc,
    ///HP PA-RISC 64-bit architecture
    Parisc64,
    ///PowerPC 32-bit architecture
    Ppc,
    ///PowerPC 64-bit big-endian architecture
    Ppc64,
    ///PowerPC 64-bit little-endian architecture
    Ppc64le,
    ///PowerPC embedded architecture
    Ppcemb,
    ///RISC-V 32-bit architecture
    Riscv32,
    ///RISC-V 64-bit architecture
    Riscv64,
    ///IBM S/390 architecture
    S390,
    ///IBM S/390 64-bit architecture
    S390x,
    ///SuperH SH-4 little-endian architecture
    Sh4,
    ///SuperH SH-4 big-endian architecture
    Sh4eb,
    ///SPARC 32-bit architecture
    Sparc,
    ///SPARC 64-bit architecture
    Sparc64,
    ///UniCore32 architecture
    Unicore32,
    ///AMD/Intel 64-bit x86 architecture
    X8664,
    ///Tensilica Xtensa little-endian architecture
    Xtensa,
    ///Tensilica Xtensa big-endian architecture
    Xtensaeb,
}
impl ToXml for Archnames {
    type Builder = ArchnamesBuilder;
    fn to_xml<W>(&self, writer: &mut quick_xml::Writer<W>) -> Result<()>
    where
        W: std::io::Write,
    {
        use quick_xml::events::{BytesEnd, BytesStart, BytesText, Event};
        match self {
            Self::Aarch64 => {
                writer.write_event(Event::Text(BytesText::new("aarch64")))?;
            }
            Self::Alpha => {
                writer.write_event(Event::Text(BytesText::new("alpha")))?;
            }
            Self::Armv6l => {
                writer.write_event(Event::Text(BytesText::new("armv6l")))?;
            }
            Self::Armv7l => {
                writer.write_event(Event::Text(BytesText::new("armv7l")))?;
            }
            Self::Cris => {
                writer.write_event(Event::Text(BytesText::new("cris")))?;
            }
            Self::I686 => {
                writer.write_event(Event::Text(BytesText::new("i686")))?;
            }
            Self::Ia64 => {
                writer.write_event(Event::Text(BytesText::new("ia64")))?;
            }
            Self::Loongarch64 => {
                writer.write_event(Event::Text(BytesText::new("loongarch64")))?;
            }
            Self::Lm32 => {
                writer.write_event(Event::Text(BytesText::new("lm32")))?;
            }
            Self::M68k => {
                writer.write_event(Event::Text(BytesText::new("m68k")))?;
            }
            Self::Microblaze => {
                writer.write_event(Event::Text(BytesText::new("microblaze")))?;
            }
            Self::Microblazeel => {
                writer.write_event(Event::Text(BytesText::new("microblazeel")))?;
            }
            Self::Mips => {
                writer.write_event(Event::Text(BytesText::new("mips")))?;
            }
            Self::Mipsel => {
                writer.write_event(Event::Text(BytesText::new("mipsel")))?;
            }
            Self::Mips64 => {
                writer.write_event(Event::Text(BytesText::new("mips64")))?;
            }
            Self::Mips64el => {
                writer.write_event(Event::Text(BytesText::new("mips64el")))?;
            }
            Self::Openrisc => {
                writer.write_event(Event::Text(BytesText::new("openrisc")))?;
            }
            Self::Parisc => {
                writer.write_event(Event::Text(BytesText::new("parisc")))?;
            }
            Self::Parisc64 => {
                writer.write_event(Event::Text(BytesText::new("parisc64")))?;
            }
            Self::Ppc => {
                writer.write_event(Event::Text(BytesText::new("ppc")))?;
            }
            Self::Ppc64 => {
                writer.write_event(Event::Text(BytesText::new("ppc64")))?;
            }
            Self::Ppc64le => {
                writer.write_event(Event::Text(BytesText::new("ppc64le")))?;
            }
            Self::Ppcemb => {
                writer.write_event(Event::Text(BytesText::new("ppcemb")))?;
            }
            Self::Riscv32 => {
                writer.write_event(Event::Text(BytesText::new("riscv32")))?;
            }
            Self::Riscv64 => {
                writer.write_event(Event::Text(BytesText::new("riscv64")))?;
            }
            Self::S390 => {
                writer.write_event(Event::Text(BytesText::new("s390")))?;
            }
            Self::S390x => {
                writer.write_event(Event::Text(BytesText::new("s390x")))?;
            }
            Self::Sh4 => {
                writer.write_event(Event::Text(BytesText::new("sh4")))?;
            }
            Self::Sh4eb => {
                writer.write_event(Event::Text(BytesText::new("sh4eb")))?;
            }
            Self::Sparc => {
                writer.write_event(Event::Text(BytesText::new("sparc")))?;
            }
            Self::Sparc64 => {
                writer.write_event(Event::Text(BytesText::new("sparc64")))?;
            }
            Self::Unicore32 => {
                writer.write_event(Event::Text(BytesText::new("unicore32")))?;
            }
            Self::X8664 => {
                writer.write_event(Event::Text(BytesText::new("x86_64")))?;
            }
            Self::Xtensa => {
                writer.write_event(Event::Text(BytesText::new("xtensa")))?;
            }
            Self::Xtensaeb => {
                writer.write_event(Event::Text(BytesText::new("xtensaeb")))?;
            }
        }
        Ok(())
    }
}
impl core::fmt::Display for Archnames {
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
impl Archnames {
    pub fn from_xml(
        node: &roxmltree::Node,
        from_child: &mut Option<roxmltree::Node>,
    ) -> Result<Archnames> {
        let mut builder = Archnames::builder();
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
                            "aarch64" => {
                                builder.aarch64()?;
                            }
                            "alpha" => {
                                builder.alpha()?;
                            }
                            "armv6l" => {
                                builder.armv6l()?;
                            }
                            "armv7l" => {
                                builder.armv7l()?;
                            }
                            "cris" => {
                                builder.cris()?;
                            }
                            "i686" => {
                                builder.i686()?;
                            }
                            "ia64" => {
                                builder.ia64()?;
                            }
                            "lm32" => {
                                builder.lm32()?;
                            }
                            "loongarch64" => {
                                builder.loongarch64()?;
                            }
                            "m68k" => {
                                builder.m68k()?;
                            }
                            "microblaze" => {
                                builder.microblaze()?;
                            }
                            "microblazeel" => {
                                builder.microblazeel()?;
                            }
                            "mips" => {
                                builder.mips()?;
                            }
                            "mips64" => {
                                builder.mips64()?;
                            }
                            "mips64el" => {
                                builder.mips64el()?;
                            }
                            "mipsel" => {
                                builder.mipsel()?;
                            }
                            "openrisc" => {
                                builder.openrisc()?;
                            }
                            "parisc" => {
                                builder.parisc()?;
                            }
                            "parisc64" => {
                                builder.parisc64()?;
                            }
                            "ppc" => {
                                builder.ppc()?;
                            }
                            "ppc64" => {
                                builder.ppc64()?;
                            }
                            "ppc64le" => {
                                builder.ppc64le()?;
                            }
                            "ppcemb" => {
                                builder.ppcemb()?;
                            }
                            "riscv32" => {
                                builder.riscv32()?;
                            }
                            "riscv64" => {
                                builder.riscv64()?;
                            }
                            "s390" => {
                                builder.s390()?;
                            }
                            "s390x" => {
                                builder.s390x()?;
                            }
                            "sh4" => {
                                builder.sh4()?;
                            }
                            "sh4eb" => {
                                builder.sh4eb()?;
                            }
                            "sparc" => {
                                builder.sparc()?;
                            }
                            "sparc64" => {
                                builder.sparc64()?;
                            }
                            "unicore32" => {
                                builder.unicore32()?;
                            }
                            "x86_64" => {
                                builder.x86_64()?;
                            }
                            "xtensa" => {
                                builder.xtensa()?;
                            }
                            "xtensaeb" => {
                                builder.xtensaeb()?;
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
            Self::Aarch64 => {}
            Self::Alpha => {}
            Self::Armv6l => {}
            Self::Armv7l => {}
            Self::Cris => {}
            Self::I686 => {}
            Self::Ia64 => {}
            Self::Loongarch64 => {}
            Self::Lm32 => {}
            Self::M68k => {}
            Self::Microblaze => {}
            Self::Microblazeel => {}
            Self::Mips => {}
            Self::Mipsel => {}
            Self::Mips64 => {}
            Self::Mips64el => {}
            Self::Openrisc => {}
            Self::Parisc => {}
            Self::Parisc64 => {}
            Self::Ppc => {}
            Self::Ppc64 => {}
            Self::Ppc64le => {}
            Self::Ppcemb => {}
            Self::Riscv32 => {}
            Self::Riscv64 => {}
            Self::S390 => {}
            Self::S390x => {}
            Self::Sh4 => {}
            Self::Sh4eb => {}
            Self::Sparc => {}
            Self::Sparc64 => {}
            Self::Unicore32 => {}
            Self::X8664 => {}
            Self::Xtensa => {}
            Self::Xtensaeb => {}
        }
        Ok(())
    }
    pub fn is_empty(&self) -> bool {
        self.to_string().is_empty()
    }
}
impl FromStr for Archnames {
    type Err = Error;
    fn from_str(s: &str) -> Result<Self> {
        let mut builder = Self::builder();
        match s {
            "aarch64" => {
                builder.aarch64()?;
            }
            "alpha" => {
                builder.alpha()?;
            }
            "armv6l" => {
                builder.armv6l()?;
            }
            "armv7l" => {
                builder.armv7l()?;
            }
            "cris" => {
                builder.cris()?;
            }
            "i686" => {
                builder.i686()?;
            }
            "ia64" => {
                builder.ia64()?;
            }
            "lm32" => {
                builder.lm32()?;
            }
            "loongarch64" => {
                builder.loongarch64()?;
            }
            "m68k" => {
                builder.m68k()?;
            }
            "microblaze" => {
                builder.microblaze()?;
            }
            "microblazeel" => {
                builder.microblazeel()?;
            }
            "mips" => {
                builder.mips()?;
            }
            "mips64" => {
                builder.mips64()?;
            }
            "mips64el" => {
                builder.mips64el()?;
            }
            "mipsel" => {
                builder.mipsel()?;
            }
            "openrisc" => {
                builder.openrisc()?;
            }
            "parisc" => {
                builder.parisc()?;
            }
            "parisc64" => {
                builder.parisc64()?;
            }
            "ppc" => {
                builder.ppc()?;
            }
            "ppc64" => {
                builder.ppc64()?;
            }
            "ppc64le" => {
                builder.ppc64le()?;
            }
            "ppcemb" => {
                builder.ppcemb()?;
            }
            "riscv32" => {
                builder.riscv32()?;
            }
            "riscv64" => {
                builder.riscv64()?;
            }
            "s390" => {
                builder.s390()?;
            }
            "s390x" => {
                builder.s390x()?;
            }
            "sh4" => {
                builder.sh4()?;
            }
            "sh4eb" => {
                builder.sh4eb()?;
            }
            "sparc" => {
                builder.sparc()?;
            }
            "sparc64" => {
                builder.sparc64()?;
            }
            "unicore32" => {
                builder.unicore32()?;
            }
            "x86_64" => {
                builder.x86_64()?;
            }
            "xtensa" => {
                builder.xtensa()?;
            }
            "xtensaeb" => {
                builder.xtensaeb()?;
            }
            other => {
                dbg!(other);
            }
        }
        builder.build()
    }
}
#[derive(Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct ArchnamesBuilder {
    ///ARM 64-bit architecture
    aarch64: Option<()>,
    ///DEC Alpha architecture
    alpha: Option<()>,
    ///ARM v6 little-endian architecture
    armv6l: Option<()>,
    ///ARM v7 little-endian architecture
    armv7l: Option<()>,
    ///Axis CRIS architecture
    cris: Option<()>,
    ///Intel 32-bit x86 architecture
    i686: Option<()>,
    ///Intel Itanium 64-bit architecture
    ia64: Option<()>,
    ///LoongArch 64-bit architecture
    loongarch64: Option<()>,
    ///LatticeMico32 architecture
    lm32: Option<()>,
    ///Motorola 68000 architecture
    m68k: Option<()>,
    ///Xilinx MicroBlaze big-endian architecture
    microblaze: Option<()>,
    ///Xilinx MicroBlaze little-endian architecture
    microblazeel: Option<()>,
    ///MIPS big-endian architecture
    mips: Option<()>,
    ///MIPS little-endian architecture
    mipsel: Option<()>,
    ///MIPS 64-bit big-endian architecture
    mips64: Option<()>,
    ///MIPS 64-bit little-endian architecture
    mips64el: Option<()>,
    ///OpenRISC architecture
    openrisc: Option<()>,
    ///HP PA-RISC architecture
    parisc: Option<()>,
    ///HP PA-RISC 64-bit architecture
    parisc64: Option<()>,
    ///PowerPC 32-bit architecture
    ppc: Option<()>,
    ///PowerPC 64-bit big-endian architecture
    ppc64: Option<()>,
    ///PowerPC 64-bit little-endian architecture
    ppc64le: Option<()>,
    ///PowerPC embedded architecture
    ppcemb: Option<()>,
    ///RISC-V 32-bit architecture
    riscv32: Option<()>,
    ///RISC-V 64-bit architecture
    riscv64: Option<()>,
    ///IBM S/390 architecture
    s390: Option<()>,
    ///IBM S/390 64-bit architecture
    s390x: Option<()>,
    ///SuperH SH-4 little-endian architecture
    sh4: Option<()>,
    ///SuperH SH-4 big-endian architecture
    sh4eb: Option<()>,
    ///SPARC 32-bit architecture
    sparc: Option<()>,
    ///SPARC 64-bit architecture
    sparc64: Option<()>,
    ///UniCore32 architecture
    unicore32: Option<()>,
    ///AMD/Intel 64-bit x86 architecture
    x86_64: Option<()>,
    ///Tensilica Xtensa little-endian architecture
    xtensa: Option<()>,
    ///Tensilica Xtensa big-endian architecture
    xtensaeb: Option<()>,
}
impl ArchnamesBuilder {
    ///ARM 64-bit architecture
    pub fn aarch64(&mut self) -> Result<&mut Self> {
        self.aarch64 = Some(());
        Ok(self)
    }
    ///DEC Alpha architecture
    pub fn alpha(&mut self) -> Result<&mut Self> {
        self.alpha = Some(());
        Ok(self)
    }
    ///ARM v6 little-endian architecture
    pub fn armv6l(&mut self) -> Result<&mut Self> {
        self.armv6l = Some(());
        Ok(self)
    }
    ///ARM v7 little-endian architecture
    pub fn armv7l(&mut self) -> Result<&mut Self> {
        self.armv7l = Some(());
        Ok(self)
    }
    ///Axis CRIS architecture
    pub fn cris(&mut self) -> Result<&mut Self> {
        self.cris = Some(());
        Ok(self)
    }
    ///Intel 32-bit x86 architecture
    pub fn i686(&mut self) -> Result<&mut Self> {
        self.i686 = Some(());
        Ok(self)
    }
    ///Intel Itanium 64-bit architecture
    pub fn ia64(&mut self) -> Result<&mut Self> {
        self.ia64 = Some(());
        Ok(self)
    }
    ///LoongArch 64-bit architecture
    pub fn loongarch64(&mut self) -> Result<&mut Self> {
        self.loongarch64 = Some(());
        Ok(self)
    }
    ///LatticeMico32 architecture
    pub fn lm32(&mut self) -> Result<&mut Self> {
        self.lm32 = Some(());
        Ok(self)
    }
    ///Motorola 68000 architecture
    pub fn m68k(&mut self) -> Result<&mut Self> {
        self.m68k = Some(());
        Ok(self)
    }
    ///Xilinx MicroBlaze big-endian architecture
    pub fn microblaze(&mut self) -> Result<&mut Self> {
        self.microblaze = Some(());
        Ok(self)
    }
    ///Xilinx MicroBlaze little-endian architecture
    pub fn microblazeel(&mut self) -> Result<&mut Self> {
        self.microblazeel = Some(());
        Ok(self)
    }
    ///MIPS big-endian architecture
    pub fn mips(&mut self) -> Result<&mut Self> {
        self.mips = Some(());
        Ok(self)
    }
    ///MIPS little-endian architecture
    pub fn mipsel(&mut self) -> Result<&mut Self> {
        self.mipsel = Some(());
        Ok(self)
    }
    ///MIPS 64-bit big-endian architecture
    pub fn mips64(&mut self) -> Result<&mut Self> {
        self.mips64 = Some(());
        Ok(self)
    }
    ///MIPS 64-bit little-endian architecture
    pub fn mips64el(&mut self) -> Result<&mut Self> {
        self.mips64el = Some(());
        Ok(self)
    }
    ///OpenRISC architecture
    pub fn openrisc(&mut self) -> Result<&mut Self> {
        self.openrisc = Some(());
        Ok(self)
    }
    ///HP PA-RISC architecture
    pub fn parisc(&mut self) -> Result<&mut Self> {
        self.parisc = Some(());
        Ok(self)
    }
    ///HP PA-RISC 64-bit architecture
    pub fn parisc64(&mut self) -> Result<&mut Self> {
        self.parisc64 = Some(());
        Ok(self)
    }
    ///PowerPC 32-bit architecture
    pub fn ppc(&mut self) -> Result<&mut Self> {
        self.ppc = Some(());
        Ok(self)
    }
    ///PowerPC 64-bit big-endian architecture
    pub fn ppc64(&mut self) -> Result<&mut Self> {
        self.ppc64 = Some(());
        Ok(self)
    }
    ///PowerPC 64-bit little-endian architecture
    pub fn ppc64le(&mut self) -> Result<&mut Self> {
        self.ppc64le = Some(());
        Ok(self)
    }
    ///PowerPC embedded architecture
    pub fn ppcemb(&mut self) -> Result<&mut Self> {
        self.ppcemb = Some(());
        Ok(self)
    }
    ///RISC-V 32-bit architecture
    pub fn riscv32(&mut self) -> Result<&mut Self> {
        self.riscv32 = Some(());
        Ok(self)
    }
    ///RISC-V 64-bit architecture
    pub fn riscv64(&mut self) -> Result<&mut Self> {
        self.riscv64 = Some(());
        Ok(self)
    }
    ///IBM S/390 architecture
    pub fn s390(&mut self) -> Result<&mut Self> {
        self.s390 = Some(());
        Ok(self)
    }
    ///IBM S/390 64-bit architecture
    pub fn s390x(&mut self) -> Result<&mut Self> {
        self.s390x = Some(());
        Ok(self)
    }
    ///SuperH SH-4 little-endian architecture
    pub fn sh4(&mut self) -> Result<&mut Self> {
        self.sh4 = Some(());
        Ok(self)
    }
    ///SuperH SH-4 big-endian architecture
    pub fn sh4eb(&mut self) -> Result<&mut Self> {
        self.sh4eb = Some(());
        Ok(self)
    }
    ///SPARC 32-bit architecture
    pub fn sparc(&mut self) -> Result<&mut Self> {
        self.sparc = Some(());
        Ok(self)
    }
    ///SPARC 64-bit architecture
    pub fn sparc64(&mut self) -> Result<&mut Self> {
        self.sparc64 = Some(());
        Ok(self)
    }
    ///UniCore32 architecture
    pub fn unicore32(&mut self) -> Result<&mut Self> {
        self.unicore32 = Some(());
        Ok(self)
    }
    ///AMD/Intel 64-bit x86 architecture
    pub fn x86_64(&mut self) -> Result<&mut Self> {
        self.x86_64 = Some(());
        Ok(self)
    }
    ///Tensilica Xtensa little-endian architecture
    pub fn xtensa(&mut self) -> Result<&mut Self> {
        self.xtensa = Some(());
        Ok(self)
    }
    ///Tensilica Xtensa big-endian architecture
    pub fn xtensaeb(&mut self) -> Result<&mut Self> {
        self.xtensaeb = Some(());
        Ok(self)
    }
    pub fn build(&self) -> Result<Archnames> {
        if self.aarch64.is_some() {
            return Ok(Archnames::Aarch64);
        }
        if self.alpha.is_some() {
            return Ok(Archnames::Alpha);
        }
        if self.armv6l.is_some() {
            return Ok(Archnames::Armv6l);
        }
        if self.armv7l.is_some() {
            return Ok(Archnames::Armv7l);
        }
        if self.cris.is_some() {
            return Ok(Archnames::Cris);
        }
        if self.i686.is_some() {
            return Ok(Archnames::I686);
        }
        if self.ia64.is_some() {
            return Ok(Archnames::Ia64);
        }
        if self.loongarch64.is_some() {
            return Ok(Archnames::Loongarch64);
        }
        if self.lm32.is_some() {
            return Ok(Archnames::Lm32);
        }
        if self.m68k.is_some() {
            return Ok(Archnames::M68k);
        }
        if self.microblaze.is_some() {
            return Ok(Archnames::Microblaze);
        }
        if self.microblazeel.is_some() {
            return Ok(Archnames::Microblazeel);
        }
        if self.mips.is_some() {
            return Ok(Archnames::Mips);
        }
        if self.mipsel.is_some() {
            return Ok(Archnames::Mipsel);
        }
        if self.mips64.is_some() {
            return Ok(Archnames::Mips64);
        }
        if self.mips64el.is_some() {
            return Ok(Archnames::Mips64el);
        }
        if self.openrisc.is_some() {
            return Ok(Archnames::Openrisc);
        }
        if self.parisc.is_some() {
            return Ok(Archnames::Parisc);
        }
        if self.parisc64.is_some() {
            return Ok(Archnames::Parisc64);
        }
        if self.ppc.is_some() {
            return Ok(Archnames::Ppc);
        }
        if self.ppc64.is_some() {
            return Ok(Archnames::Ppc64);
        }
        if self.ppc64le.is_some() {
            return Ok(Archnames::Ppc64le);
        }
        if self.ppcemb.is_some() {
            return Ok(Archnames::Ppcemb);
        }
        if self.riscv32.is_some() {
            return Ok(Archnames::Riscv32);
        }
        if self.riscv64.is_some() {
            return Ok(Archnames::Riscv64);
        }
        if self.s390.is_some() {
            return Ok(Archnames::S390);
        }
        if self.s390x.is_some() {
            return Ok(Archnames::S390x);
        }
        if self.sh4.is_some() {
            return Ok(Archnames::Sh4);
        }
        if self.sh4eb.is_some() {
            return Ok(Archnames::Sh4eb);
        }
        if self.sparc.is_some() {
            return Ok(Archnames::Sparc);
        }
        if self.sparc64.is_some() {
            return Ok(Archnames::Sparc64);
        }
        if self.unicore32.is_some() {
            return Ok(Archnames::Unicore32);
        }
        if self.x86_64.is_some() {
            return Ok(Archnames::X8664);
        }
        if self.xtensa.is_some() {
            return Ok(Archnames::Xtensa);
        }
        if self.xtensaeb.is_some() {
            return Ok(Archnames::Xtensaeb);
        }
        Err(Error::BuilderVariant("Archnames"))
    }
}
