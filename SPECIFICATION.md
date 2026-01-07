# Libosinfo Database Specification

This document specifies the complete layout, format, and loading mechanism of the libosinfo database, enabling a from-scratch reimplementation.

## 1. Overview

The libosinfo database stores metadata about:
- **Operating Systems (OS)** - Guest operating system definitions
- **Platforms** - Host virtualization platform definitions
- **Devices** - Hardware device definitions
- **Install Scripts** - Automated installation script templates
- **Datamaps** - Key-value mapping tables for translations
- **Deployments** - Association of an OS on a Platform with device configurations

Each entity has a unique URI-based identifier (e.g., `http://fedoraproject.org/fedora/40`).

## 2. Database Locations

The database is loaded from multiple directories in priority order (later locations override earlier ones):

### 2.1 External Data Sources (loaded first, lowest priority)
1. **PCI IDs** - `$PKG_DATA_DIR/pci.ids` or system locations:
   - `/usr/share/pci.ids`
   - `/usr/share/misc/pci.ids`
   - `/usr/share/hwdata/pci.ids`

2. **USB IDs** - `$PKG_DATA_DIR/usb.ids` or system locations:
   - `/usr/share/usb.ids`
   - `/usr/share/misc/usb.ids`
   - `/usr/share/hwdata/usb.ids`

### 2.2 Native XML Locations (in priority order)
3. **System Location**:
   - Environment: `$OSINFO_SYSTEM_DIR`
   - Default: `/usr/share/osinfo`
   - Deprecated: `$OSINFO_DATA_DIR` (maps to `$OSINFO_DATA_DIR/db`)

4. **Local Location**:
   - Environment: `$OSINFO_LOCAL_DIR`
   - Default: `/etc/osinfo`
   - Deprecated: `/etc/libosinfo/db`

5. **User Location**:
   - Environment: `$OSINFO_USER_DIR`
   - Default: `$XDG_CONFIG_HOME/osinfo` or `$HOME/.config/osinfo`
   - Deprecated: `$XDG_CONFIG_HOME/libosinfo/db`

### 2.3 Override Rules
- If the same entity ID exists in multiple locations, the entity from the **later** (higher priority) location takes precedence
- Zero-length files or symlinks to `/dev/null` act as "blackout overrides" - they suppress loading of that entity from lower-priority locations

## 3. Directory Structure

```
$DB_ROOT/
├── os/                    # Operating system definitions
│   └── <domain>/          # Grouped by domain (e.g., fedoraproject.org)
│       ├── <entity>.xml   # Entity definition file
│       └── <entity>.d/    # Extension directory (optional)
│           └── *.xml      # Extension fragments
├── platform/              # Virtualization platform definitions
│   └── <domain>/
│       └── ...
├── device/                # Device definitions
│   └── <domain>/
│       └── ...
├── install-script/        # Installation script templates
│   └── <domain>/
│       └── ...
├── datamap/               # Data mapping tables
│   └── <domain>/
│       └── ...
├── deployment/            # OS-on-Platform associations
│   └── <domain>/
│       └── ...
└── schema/                # XML schema (osinfo.rng) - not loaded
```

## 4. File Naming Conventions

### 4.1 Entity ID to Filename Mapping
The entity ID URI is transformed to a filesystem path:

1. Strip the `http://` prefix
2. First component becomes the `<domain>` directory
3. Remaining path components are joined with `-` (replacing `/`)
4. Append `.xml` extension

**Example**:
- Entity ID: `http://fedoraproject.org/fedora/40`
- File path: `os/fedoraproject.org/fedora-40.xml`

### 4.2 Valid Characters
Filenames may only contain:
- Letters: `a-z`, `A-Z`
- Numbers: `0-9`
- Punctuation: `_`, `-`, `.`

Any other characters in the entity ID path MUST be replaced with `-`.

### 4.3 Extension Directories
- Named `<entity>.d/` (matching the base entity name)
- Contains additional `.xml` files that augment the base entity
- The base `.xml` file is loaded before the `.d/` contents
- Extension files are loaded in alphabetical order

## 5. XML Format

### 5.1 Root Element
All XML files MUST have `<libosinfo>` as the root element:

```xml
<libosinfo version="0.0.1">
  <!-- One or more entity definitions -->
</libosinfo>
```

### 5.2 Entity Types

#### 5.2.1 Operating System (`<os>`)
```xml
<os id="http://example.org/os/1.0">
  <!-- Product information (required) -->
  <vendor>Vendor Name</vendor>
  <name>OS Name</name>
  <short-id>os1</short-id>              <!-- Can have multiple -->
  <version>1.0</version>
  <codename>CodeName</codename>         <!-- Optional -->
  <family>linux|windows|bsd|...</family>
  <distro>distro-name</distro>

  <!-- Dates -->
  <release-date>YYYY-MM-DD</release-date>
  <eol-date>YYYY-MM-DD</eol-date>

  <!-- Release status -->
  <release-status>snapshot|prerelease|released|rolling</release-status>

  <!-- Relationships -->
  <upgrades id="http://example.org/os/0.9"/>
  <derives-from id="http://example.org/base-os"/>
  <clones id="http://example.org/other-os"/>

  <!-- Variants -->
  <variant id="workstation">
    <name>OS Workstation Edition</name>
  </variant>

  <!-- Installation media -->
  <media arch="x86_64" live="true|false" installer="true|false"
         installer-script="true|false" installer-reboots="N"
         eject-after-install="true|false">
    <variant id="workstation"/>
    <url>https://example.org/iso/os.iso</url>
    <iso>
      <volume-id>REGEX_PATTERN</volume-id>
      <publisher-id>Publisher</publisher-id>
      <application-id>AppID</application-id>
      <system-id>LINUX</system-id>
      <volume-size>SIZE_BYTES</volume-size>
      <l10n-language regex="true|false" l10n-language-map="URL">PATTERN</l10n-language>
    </iso>
    <kernel>path/to/vmlinuz</kernel>
    <initrd>path/to/initrd.img</initrd>
    <installer>
      <script id="http://example.org/install-script/kickstart"/>
    </installer>
  </media>

  <!-- Installation trees (network install) -->
  <tree arch="x86_64">
    <variant id="server"/>
    <url>https://example.org/tree/</url>
    <treeinfo>
      <family>OS Family</family>
      <variant>Server</variant>
      <version>1.0</version>
      <arch>x86_64</arch>
    </treeinfo>
    <kernel>images/pxeboot/vmlinuz</kernel>
    <initrd>images/pxeboot/initrd.img</initrd>
    <boot-iso>images/boot.iso</boot-iso>
  </tree>

  <!-- Cloud/VM images -->
  <image arch="x86_64" format="qcow2|raw|vhdx|vmdk|containerdisk"
         cloud-init="true|false">
    <variant id="cloud"/>
    <url>https://example.org/images/os.qcow2</url>
  </image>

  <!-- Firmware support -->
  <firmware arch="x86_64" type="bios|efi" supported="true|false"/>

  <!-- Hardware requirements -->
  <resources arch="x86_64|all" inherit="true|false">
    <minimum>
      <cpu>FREQ_HZ</cpu>
      <n-cpus>COUNT</n-cpus>
      <ram>BYTES</ram>
      <storage>BYTES</storage>
    </minimum>
    <recommended>...</recommended>
    <maximum>...</maximum>
    <network-install>...</network-install>
  </resources>

  <!-- Device support -->
  <devices>
    <device id="http://example.org/device/virtio-net" supported="true|false">
      <driver>driver-name</driver>
    </device>
  </devices>

  <!-- Device drivers (e.g., for Windows virtio) -->
  <driver arch="x86_64" location="path/to/drivers"
          pre-installable="true|false" signed="true|false" priority="N">
    <file>driver.inf</file>
    <device id="http://example.org/device/virtio-net"/>
  </driver>

  <!-- Install script association -->
  <installer>
    <script id="http://example.org/install-script/kickstart"/>
  </installer>

  <!-- Cloud image username -->
  <cloud-image-username>username</cloud-image-username>

  <!-- Kernel URL argument for installations -->
  <kernel-url-argument>inst.repo=</kernel-url-argument>
</os>
```

#### 5.2.2 Platform (`<platform>`)
```xml
<platform id="http://qemu.org/qemu/1.0">
  <vendor>QEMU Project</vendor>
  <name>QEMU</name>
  <short-id>qemu</short-id>
  <version>1.0</version>

  <release-date>YYYY-MM-DD</release-date>
  <eol-date>YYYY-MM-DD</eol-date>

  <upgrades id="http://qemu.org/qemu/0.9"/>
  <derives-from id="http://qemu.org/qemu/base"/>

  <devices>
    <device id="http://example.org/device/virtio-net"/>
  </devices>
</platform>
```

#### 5.2.3 Device (`<device>`)
```xml
<device id="http://pcisig.com/pci/1af4/1000">
  <name>Device Name</name>
  <name xml:lang="fr">Nom de l'appareil</name>
  <vendor>Vendor Name</vendor>
  <vendor-id>1af4</vendor-id>
  <product>Product Name</product>
  <product-id>1000</product-id>
  <subsystem>subsystem-name</subsystem>
  <bus-type>isa|pci|usb|xen|ps2</bus-type>
  <class>audio|block|console|chipset|controller.usb|filesystem|input|memory.balloon|net|video|watchdog|rng</class>
</device>
```

#### 5.2.4 Install Script (`<install-script>`)
```xml
<install-script id="http://fedoraproject.org/fedora/kickstart/jeos">
  <profile>jeos|desktop</profile>
  <product-key-format>XXXXX-XXXXX-...</product-key-format>
  <path-format>unix|dos</path-format>
  <expected-filename>ks.cfg</expected-filename>
  <needs-internet>true|false</needs-internet>
  <can-pre-install-drivers>true|false</can-pre-install-drivers>
  <pre-install-drivers-signing-req>strict|warn|none</pre-install-drivers-signing-req>
  <can-post-install-drivers>true|false</can-post-install-drivers>
  <post-install-drivers-signing-req>strict|warn|none</post-install-drivers-signing-req>

  <injection-method>cdrom|disk|floppy|initrd|web</injection-method>

  <avatar-format>
    <mime-type>image/png</mime-type>
    <width>256</width>
    <height>256</height>
    <alpha>true|false</alpha>
  </avatar-format>

  <config>
    <param name="l10n-keyboard" policy="required|optional" value-map="URL"/>
    <param name="user-login" policy="required"/>
  </config>

  <template>
    <!-- Inline XSLT template or -->
    <xsl:stylesheet>...</xsl:stylesheet>
  </template>
  <!-- OR external reference -->
  <template uri="http://example.org/template.xsl"/>

  <derives-from id="http://example.org/base-script"/>
</install-script>
```

#### 5.2.5 Datamap (`<datamap>`)
```xml
<datamap id="http://x.org/x11-keyboard">
  <entry inval="us" outval="pc105"/>
  <entry inval="fr" outval="pc105"/>
  <!-- Key-value mappings -->
</datamap>
```

#### 5.2.6 Deployment (`<deployment>`)
```xml
<deployment id="http://example.org/os/1.0/qemu">
  <os id="http://example.org/os/1.0"/>
  <platform id="http://qemu.org/qemu/1.0"/>
  <devices>
    <device id="http://example.org/device/virtio-net">
      <driver>virtio</driver>
    </device>
  </devices>
</deployment>
```

### 5.3 Multilingual Support
Name and vendor elements support `xml:lang` attribute for localization:
```xml
<name>English Name</name>
<name xml:lang="fr">Nom Français</name>
<name xml:lang="de">Deutscher Name</name>
```

### 5.4 Custom Properties
Custom properties can be added with `x-` prefix:
```xml
<x-custom-property>value</x-custom-property>
```

## 6. External Data Sources

### 6.1 PCI/USB IDs Format
These are text files with the standard hwdata format:

```
# Comments start with #
VENDOR_ID  Vendor Name
	DEVICE_ID  Device Name
		SUBVENDOR_ID SUBDEVICE_ID  Subsystem Name
```

### 6.2 Mapping to Entity IDs
- PCI devices: `http://pcisig.com/pci/<vendor_id>/<device_id>`
- USB devices: `http://usb.org/usb/<vendor_id>/<device_id>`

### 6.3 Override Behavior
Native XML device definitions take precedence over pci.ids/usb.ids entries.

## 7. Loading Algorithm

### 7.1 Three-Phase Loading

**Phase 1: Gather native files**
1. For each native location (system, local, user):
   - Recursively find all `.xml` files
   - Build a map of entity paths to files
   - Group extensions (`.d/`) with their base files
   - Later locations override earlier ones completely if they have a master file

**Phase 2: Load external data**
1. Load pci.ids - create device entities (filtered by native overrides)
2. Load usb.ids - create device entities (filtered by native overrides)

**Phase 3: Load native XML files**
1. For each unique entity path:
   - Load the master `.xml` file first (if present)
   - Load extension files from `.d/` in alphabetical order
   - Parse XML and populate entity properties

### 7.2 Entity Reference Handling
Entities can reference other entities by ID (e.g., `<derives-from id="...">`).
- Referenced entities are created on-demand if not yet loaded
- After loading completes, a warning is issued for any referenced but undefined entities

### 7.3 File Validation
- Files/directories not matching naming rules are ignored with a warning
- The entity type directory must match the entity type in the XML
- Entity ID in XML must match the file path

## 8. Supported Architectures

The schema supports these architecture values:
- x86: `i686`, `x86_64`
- ARM: `aarch64`, `armv6l`, `armv7l`
- RISC-V: `riscv32`, `riscv64`
- PowerPC: `ppc`, `ppc64`, `ppc64le`, `ppcemb`
- S390: `s390`, `s390x`
- MIPS: `mips`, `mipsel`, `mips64`, `mips64el`
- Others: `alpha`, `ia64`, `m68k`, `sparc`, `sparc64`, `loongarch64`, etc.
- Special: `all` (applies to all architectures)

## 9. Image Formats

Supported values for `<image format="">`:
- `qcow2` - QEMU Copy-On-Write v2
- `raw` - Raw disk image
- `vhdx` - Hyper-V Virtual Hard Disk
- `vmdk` - VMware Virtual Machine Disk
- `containerdisk` - Container disk format

## 10. Schema Location

The RelaxNG schema is located at:
`$DB_ROOT/schema/osinfo.rng`

This file defines the complete validation rules but is NOT loaded as data.

## 11. Rust API Design

The Rust implementation reuses the `osinfo-xml` crate for XML entity types and parsing, adding a `Database` and `Loader` layer on top.

### 11.1 Architecture Overview

```
┌─────────────────────────────────────────────────────────────┐
│                    osinfo (new crate)                       │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐  │
│  │  Database   │  │   Loader    │  │  Query/Identify     │  │
│  │  (storage)  │  │  (parsing)  │  │  (media matching)   │  │
│  └─────────────┘  └─────────────┘  └─────────────────────┘  │
│         ▲                ▲                                  │
└─────────┼────────────────┼──────────────────────────────────┘
          │                │
          │                │ uses types from
          │                ▼
┌─────────┴────────────────────────────────────────────────────┐
│                 osinfo-xml (existing crate)                  │
│  ┌──────┐ ┌────────┐ ┌────────┐ ┌─────────────┐ ┌─────────┐  │
│  │ Os   │ │Platform│ │ Device │ │InstallScript│ │ Datamap │  │
│  └──────┘ └────────┘ └────────┘ └─────────────┘ └─────────┘  │
│  ┌──────────┐ ┌───────────┐ ┌─────────────────────────────┐  │
│  │Deployment│ │Libosinfo  │ │ ToXml, from_xml(), builders │  │
│  └──────────┘ └───────────┘ └─────────────────────────────┘  │
└──────────────────────────────────────────────────────────────┘
```

### 11.2 Reusing osinfo-xml Types

The `osinfo-xml` crate provides all entity types generated from the RelaxNG schema:

```rust
// Re-export entity types from osinfo-xml
pub use osinfo_xml::{
    // Core types
    Error as XmlError,
    Result as XmlResult,
    ToXml,
    ConstrainedString,
    Libosinfo,

    // Entity types
    os::Os,
    platform::Platform,
    device::Device,
    datamap::Datamap,
    deployment::Deployment,
    install_script::InstallScript,

    // Supporting types
    media::Media,
    tree::Tree,
    image::Image,
    firmware::Firmware,
    resources::Resources,
    variant::Variant,
    driver::Driver,
    devices::Devices,
    installer::Installer,
    iso::Iso,
    treeinfo::Treeinfo,

    // Enums and constrained values
    archnames::Archnames,
    archnamesorall::Archnamesorall,
    imageformats::Imageformats,
    firmware_types::FirmwareTypes,
    release_status::ReleaseStatus,
    injection_method::InjectionMethod,

    // Localized types
    name::Name,
    vendor::Vendor,
    short_id::ShortId,
    version::Version,
    codename::Codename,
    family::Family,
    distro::Distro,
    release_date::ReleaseDate,
    eol_date::EolDate,
};
```

### 11.3 Entity ID Helper

```rust
use std::ops::Deref;

/// Type alias for entity IDs (URL pattern validated string)
pub type EntityId = osinfo_xml::ConstrainedString<0, { usize::MAX }, osinfo_xml::RegexPattern0>;

/// Extension trait for entity ID operations
pub trait EntityIdExt {
    /// Extract the entity ID string
    fn id_str(&self) -> &str;

    /// Get the domain from the ID (e.g., "fedoraproject.org" from "http://fedoraproject.org/fedora/40")
    fn domain(&self) -> Option<&str>;
}

impl EntityIdExt for EntityId {
    fn id_str(&self) -> &str {
        self.as_str()
    }

    fn domain(&self) -> Option<&str> {
        self.as_str()
            .strip_prefix("http://")
            .or_else(|| self.as_str().strip_prefix("https://"))
            .and_then(|s| s.split('/').next())
    }
}
```

### 11.4 Database API

```rust
use std::collections::HashMap;
use std::sync::Arc;
use thiserror::Error;
use osinfo_xml::{os::Os, platform::Platform, device::Device,
                  datamap::Datamap, deployment::Deployment,
                  install_script::InstallScript, media::Media, tree::Tree};

#[derive(Error, Debug)]
pub enum Error {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("XML error: {0}")]
    Xml(#[from] osinfo_xml::Error),

    #[error("Entity not found: {0}")]
    NotFound(String),

    #[error("Path error: {0}")]
    Path(String),
}

pub type Result<T> = std::result::Result<T, Error>;

/// The main database containing all entities.
/// Uses `Arc<T>` for efficient cloning and sharing.
#[derive(Debug, Clone, Default)]
pub struct Database {
    oses: HashMap<String, Arc<Os>>,
    platforms: HashMap<String, Arc<Platform>>,
    devices: HashMap<String, Arc<Device>>,
    install_scripts: HashMap<String, Arc<InstallScript>>,
    datamaps: HashMap<String, Arc<Datamap>>,
    deployments: HashMap<String, Arc<Deployment>>,
}

impl Database {
    /// Create a new empty database
    pub fn new() -> Self {
        Self::default()
    }

    // === OS operations ===

    /// Get an OS by its full ID (e.g., "http://fedoraproject.org/fedora/40")
    pub fn get_os(&self, id: &str) -> Option<Arc<Os>> {
        self.oses.get(id).cloned()
    }

    /// Get an OS by its short ID (e.g., "fedora40")
    pub fn get_os_by_short_id(&self, short_id: &str) -> Option<Arc<Os>> {
        self.oses.values()
            .find(|os| os.short_ids.iter().any(|s| s.value.as_str() == short_id))
            .cloned()
    }

    /// Iterate over all operating systems
    pub fn all_oses(&self) -> impl Iterator<Item = Arc<Os>> + '_ {
        self.oses.values().cloned()
    }

    /// Find OSes matching a predicate
    pub fn find_os<F>(&self, predicate: F) -> Vec<Arc<Os>>
    where
        F: Fn(&Os) -> bool,
    {
        self.oses.values()
            .filter(|os| predicate(os))
            .cloned()
            .collect()
    }

    // === Platform operations ===

    pub fn get_platform(&self, id: &str) -> Option<Arc<Platform>> {
        self.platforms.get(id).cloned()
    }

    pub fn all_platforms(&self) -> impl Iterator<Item = Arc<Platform>> + '_ {
        self.platforms.values().cloned()
    }

    // === Device operations ===

    pub fn get_device(&self, id: &str) -> Option<Arc<Device>> {
        self.devices.get(id).cloned()
    }

    pub fn all_devices(&self) -> impl Iterator<Item = Arc<Device>> + '_ {
        self.devices.values().cloned()
    }

    // === Install script operations ===

    pub fn get_install_script(&self, id: &str) -> Option<Arc<InstallScript>> {
        self.install_scripts.get(id).cloned()
    }

    pub fn all_install_scripts(&self) -> impl Iterator<Item = Arc<InstallScript>> + '_ {
        self.install_scripts.values().cloned()
    }

    // === Datamap operations ===

    pub fn get_datamap(&self, id: &str) -> Option<Arc<Datamap>> {
        self.datamaps.get(id).cloned()
    }

    // === Deployment operations ===

    pub fn get_deployment(&self, id: &str) -> Option<Arc<Deployment>> {
        self.deployments.get(id).cloned()
    }

    /// Find deployment for a specific OS on a specific platform
    pub fn find_deployment(&self, os_id: &str, platform_id: &str) -> Option<Arc<Deployment>> {
        self.deployments.values()
            .find(|d| d.os.id.as_str() == os_id && d.platform.id.as_str() == platform_id)
            .cloned()
    }

    // === Media identification ===

    /// Identify an OS from ISO media properties
    pub fn identify_media(&self, query: &MediaQuery) -> Vec<MediaMatch> {
        let mut results = Vec::new();

        for os in self.oses.values() {
            for os_media in &os.media {
                if query.matches(os_media) {
                    results.push(MediaMatch {
                        os: os.clone(),
                        media: os_media.clone(),
                    });
                }
            }
        }

        results
    }

    /// Identify an OS from installation tree properties
    pub fn identify_tree(&self, query: &TreeQuery) -> Vec<TreeMatch> {
        let mut results = Vec::new();

        for os in self.oses.values() {
            for os_tree in &os.trees {
                if query.matches(os_tree) {
                    results.push(TreeMatch {
                        os: os.clone(),
                        tree: os_tree.clone(),
                    });
                }
            }
        }

        results
    }

    // === Mutators (used by Loader) ===

    pub(crate) fn add_os(&mut self, os: Os) {
        self.oses.insert(os.id.as_str().to_string(), Arc::new(os));
    }

    pub(crate) fn add_platform(&mut self, platform: Platform) {
        self.platforms.insert(platform.id.as_str().to_string(), Arc::new(platform));
    }

    pub(crate) fn add_device(&mut self, device: Device) {
        self.devices.insert(device.id.as_str().to_string(), Arc::new(device));
    }

    pub(crate) fn add_install_script(&mut self, script: InstallScript) {
        self.install_scripts.insert(script.id.as_str().to_string(), Arc::new(script));
    }

    pub(crate) fn add_datamap(&mut self, datamap: Datamap) {
        self.datamaps.insert(datamap.id.as_str().to_string(), Arc::new(datamap));
    }

    pub(crate) fn add_deployment(&mut self, deployment: Deployment) {
        self.deployments.insert(deployment.id.as_str().to_string(), Arc::new(deployment));
    }

    // === Statistics ===

    pub fn stats(&self) -> DatabaseStats {
        DatabaseStats {
            os_count: self.oses.len(),
            platform_count: self.platforms.len(),
            device_count: self.devices.len(),
            install_script_count: self.install_scripts.len(),
            datamap_count: self.datamaps.len(),
            deployment_count: self.deployments.len(),
        }
    }
}

/// Query parameters for media identification
#[derive(Debug, Clone, Default)]
pub struct MediaQuery {
    pub volume_id: Option<String>,
    pub publisher_id: Option<String>,
    pub application_id: Option<String>,
    pub system_id: Option<String>,
    pub volume_size: Option<i64>,
}

impl MediaQuery {
    /// Check if this query matches the given media from the database
    fn matches(&self, media: &Media) -> bool {
        // Match volume_id as regex pattern
        if let Some(ref iso) = media.iso {
            if let Some(ref db_vol_id) = iso.volume_id {
                if let Some(ref query_vol_id) = self.volume_id {
                    // The database volume_id is a regex pattern
                    if let Ok(re) = regex::Regex::new(db_vol_id.value.as_str()) {
                        if !re.is_match(query_vol_id) {
                            return false;
                        }
                    }
                }
            }
            // Additional field matching...
        }
        true
    }
}

/// Result of media identification
#[derive(Debug, Clone)]
pub struct MediaMatch {
    pub os: Arc<Os>,
    pub media: Media,
}

/// Query parameters for tree identification
#[derive(Debug, Clone, Default)]
pub struct TreeQuery {
    pub treeinfo_family: Option<String>,
    pub treeinfo_variant: Option<String>,
    pub treeinfo_version: Option<String>,
    pub treeinfo_arch: Option<String>,
}

impl TreeQuery {
    fn matches(&self, tree: &Tree) -> bool {
        if let Some(ref treeinfo) = tree.treeinfo {
            // Match treeinfo fields using regex patterns from DB
            // ... implementation
        }
        true
    }
}

/// Result of tree identification
#[derive(Debug, Clone)]
pub struct TreeMatch {
    pub os: Arc<Os>,
    pub tree: Tree,
}

#[derive(Debug, Clone)]
pub struct DatabaseStats {
    pub os_count: usize,
    pub platform_count: usize,
    pub device_count: usize,
    pub install_script_count: usize,
    pub datamap_count: usize,
    pub deployment_count: usize,
}
```

### 11.5 Loader API

```rust
use std::path::{Path, PathBuf};
use std::fs;
use walkdir::WalkDir;
use osinfo_xml::{Libosinfo, libosinfo::entry::Entry};

/// Database loader configuration
#[derive(Debug, Clone)]
pub struct LoaderConfig {
    /// PCI IDs file path (optional override)
    pub pci_ids_path: Option<PathBuf>,
    /// USB IDs file path (optional override)
    pub usb_ids_path: Option<PathBuf>,
    /// Skip missing directories without error
    pub skip_missing: bool,
    /// Emit warnings for invalid files
    pub warn_on_invalid: bool,
}

impl Default for LoaderConfig {
    fn default() -> Self {
        Self {
            pci_ids_path: None,
            usb_ids_path: None,
            skip_missing: true,
            warn_on_invalid: true,
        }
    }
}

/// Database loader
pub struct Loader {
    config: LoaderConfig,
    db: Database,
}

impl Loader {
    pub fn new() -> Self {
        Self::with_config(LoaderConfig::default())
    }

    pub fn with_config(config: LoaderConfig) -> Self {
        Self {
            config,
            db: Database::new(),
        }
    }

    /// Load from a specific path (recursively finds all .xml files)
    pub fn load_path(&mut self, path: impl AsRef<Path>) -> Result<()> {
        let path = path.as_ref();
        if !path.exists() {
            if self.config.skip_missing {
                return Ok(());
            }
            return Err(Error::Path(format!("Path does not exist: {}", path.display())));
        }

        for entry in WalkDir::new(path)
            .follow_links(true)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            let file_path = entry.path();
            if file_path.extension().map(|e| e == "xml").unwrap_or(false) {
                if let Err(e) = self.load_xml_file(file_path) {
                    if self.config.warn_on_invalid {
                        eprintln!("Warning: Failed to load {}: {}", file_path.display(), e);
                    }
                }
            }
        }
        Ok(())
    }

    /// Load a single XML file using osinfo-xml parsing
    fn load_xml_file(&mut self, path: &Path) -> Result<()> {
        let content = fs::read_to_string(path)?;
        let doc = roxmltree::Document::parse(&content)
            .map_err(|e| Error::Xml(osinfo_xml::Error::ParseError("document", Box::new(e))))?;

        let root = doc.root_element();
        if root.tag_name().name() != "libosinfo" {
            return Ok(()); // Not an osinfo file
        }

        let libosinfo = Libosinfo::from_xml(&root)?;

        // Process each entity in the file
        for entry in libosinfo.entries {
            match entry {
                Entry::Os(os) => self.db.add_os(os),
                Entry::Platform(platform) => self.db.add_platform(platform),
                Entry::Device(device) => self.db.add_device(device),
                Entry::InstallScript(script) => self.db.add_install_script(script),
                Entry::Datamap(datamap) => self.db.add_datamap(datamap),
                Entry::Deployment(deployment) => self.db.add_deployment(deployment),
            }
        }
        Ok(())
    }

    /// Load from system location ($OSINFO_SYSTEM_DIR or /usr/share/osinfo)
    pub fn load_system(&mut self) -> Result<()> {
        let path = std::env::var("OSINFO_SYSTEM_DIR")
            .unwrap_or_else(|_| "/usr/share/osinfo".to_string());
        self.load_path(path)
    }

    /// Load from local location ($OSINFO_LOCAL_DIR or /etc/osinfo)
    pub fn load_local(&mut self) -> Result<()> {
        let path = std::env::var("OSINFO_LOCAL_DIR")
            .unwrap_or_else(|_| "/etc/osinfo".to_string());
        self.load_path(path)
    }

    /// Load from user location ($OSINFO_USER_DIR or ~/.config/osinfo)
    pub fn load_user(&mut self) -> Result<()> {
        let path = std::env::var("OSINFO_USER_DIR")
            .unwrap_or_else(|_| {
                dirs::config_dir()
                    .map(|p| p.join("osinfo"))
                    .unwrap_or_else(|| PathBuf::from("~/.config/osinfo"))
                    .to_string_lossy()
                    .to_string()
            });
        self.load_path(path)
    }

    /// Load from all standard locations (system + local + user)
    pub fn load_default(&mut self) -> Result<()> {
        // Load PCI/USB IDs first (lowest priority)
        self.load_pci_ids()?;
        self.load_usb_ids()?;

        // Then load native XML from all locations (in priority order)
        let _ = self.load_system();
        let _ = self.load_local();
        let _ = self.load_user();

        Ok(())
    }

    /// Load PCI IDs from system or configured path
    pub fn load_pci_ids(&mut self) -> Result<()> {
        let paths = self.config.pci_ids_path.as_ref()
            .map(|p| vec![p.clone()])
            .unwrap_or_else(|| vec![
                PathBuf::from("/usr/share/hwdata/pci.ids"),
                PathBuf::from("/usr/share/misc/pci.ids"),
                PathBuf::from("/usr/share/pci.ids"),
            ]);

        for path in paths {
            if path.exists() {
                return self.parse_pci_ids(&path);
            }
        }
        Ok(())
    }

    /// Load USB IDs from system or configured path
    pub fn load_usb_ids(&mut self) -> Result<()> {
        let paths = self.config.usb_ids_path.as_ref()
            .map(|p| vec![p.clone()])
            .unwrap_or_else(|| vec![
                PathBuf::from("/usr/share/hwdata/usb.ids"),
                PathBuf::from("/usr/share/misc/usb.ids"),
                PathBuf::from("/usr/share/usb.ids"),
            ]);

        for path in paths {
            if path.exists() {
                return self.parse_usb_ids(&path);
            }
        }
        Ok(())
    }

    fn parse_pci_ids(&mut self, path: &Path) -> Result<()> {
        // Parse hwdata pci.ids format and create Device entities
        // Format: VENDOR_ID  Vendor Name
        //         \tDEVICE_ID  Device Name
        let content = fs::read_to_string(path)?;
        let mut current_vendor: Option<(String, String)> = None;

        for line in content.lines() {
            if line.starts_with('#') || line.is_empty() {
                continue;
            }

            if !line.starts_with('\t') {
                // Vendor line
                if let Some((id, name)) = line.split_once("  ") {
                    current_vendor = Some((id.trim().to_string(), name.trim().to_string()));
                }
            } else if let Some((vendor_id, vendor_name)) = &current_vendor {
                // Device line
                let line = line.trim_start();
                if let Some((device_id, device_name)) = line.split_once("  ") {
                    let entity_id = format!("http://pcisig.com/pci/{}/{}", vendor_id, device_id.trim());
                    // Create device using osinfo-xml builder
                    let device = osinfo_xml::device::Device::builder()
                        .id(&entity_id)?
                        .name(osinfo_xml::device::name::Name::builder()
                            .value(device_name.trim())?
                            .build()?)?
                        .vendor(osinfo_xml::device::vendor::Vendor::builder()
                            .value(vendor_name)?
                            .build()?)?
                        .build()?;
                    self.db.add_device(device);
                }
            }
        }
        Ok(())
    }

    fn parse_usb_ids(&mut self, path: &Path) -> Result<()> {
        // Similar to parse_pci_ids but for USB
        // Entity ID format: http://usb.org/usb/<vendor_id>/<device_id>
        let content = fs::read_to_string(path)?;
        let mut current_vendor: Option<(String, String)> = None;

        for line in content.lines() {
            if line.starts_with('#') || line.is_empty() {
                continue;
            }

            if !line.starts_with('\t') {
                if let Some((id, name)) = line.split_once("  ") {
                    current_vendor = Some((id.trim().to_string(), name.trim().to_string()));
                }
            } else if let Some((vendor_id, vendor_name)) = &current_vendor {
                let line = line.trim_start();
                if let Some((device_id, device_name)) = line.split_once("  ") {
                    let entity_id = format!("http://usb.org/usb/{}/{}", vendor_id, device_id.trim());
                    let device = osinfo_xml::device::Device::builder()
                        .id(&entity_id)?
                        .name(osinfo_xml::device::name::Name::builder()
                            .value(device_name.trim())?
                            .build()?)?
                        .vendor(osinfo_xml::device::vendor::Vendor::builder()
                            .value(vendor_name)?
                            .build()?)?
                        .build()?;
                    self.db.add_device(device);
                }
            }
        }
        Ok(())
    }

    /// Consume the loader and return the populated database
    pub fn into_database(self) -> Database {
        self.db
    }

    /// Get a reference to the current database state
    pub fn database(&self) -> &Database {
        &self.db
    }
}

impl Default for Loader {
    fn default() -> Self {
        Self::new()
    }
}
```

### 11.6 Convenience Functions

```rust
/// Load database from all default locations
pub fn load_default() -> Result<Database> {
    let mut loader = Loader::new();
    loader.load_default()?;
    Ok(loader.into_database())
}

/// Load database from a specific path only
pub fn load_path(path: impl AsRef<Path>) -> Result<Database> {
    let mut loader = Loader::new();
    loader.load_path(path)?;
    Ok(loader.into_database())
}
```

### 11.7 Usage Examples

```rust
use osinfo::{Database, Loader, MediaQuery};

fn main() -> osinfo::Result<()> {
    // Simple: load from all default locations
    let db = osinfo::load_default()?;

    // Get an OS by ID
    if let Some(os) = db.get_os("http://fedoraproject.org/fedora/40") {
        // Access osinfo-xml types directly
        println!("Found: {} ({})",
            os.names.first().map(|n| n.value.as_str()).unwrap_or("?"),
            os.version.as_ref().map(|v| v.value.as_str()).unwrap_or("?"));
    }

    // Get OS by short ID
    if let Some(os) = db.get_os_by_short_id("fedora40") {
        println!("Found by short-id: {:?}", os.names);
    }

    // Find all Linux OSes
    let linux_oses = db.find_os(|os| {
        os.family.as_ref().map(|f| f.value.as_str() == "linux").unwrap_or(false)
    });
    println!("Found {} Linux operating systems", linux_oses.len());

    // Identify an ISO by volume ID
    let query = MediaQuery {
        volume_id: Some("Fedora-WS-Live-40-1-14".to_string()),
        ..Default::default()
    };
    let matches = db.identify_media(&query);
    for m in matches {
        println!("Matched OS: {:?}", m.os.names);
    }

    // Find deployment configuration
    if let Some(deployment) = db.find_deployment(
        "http://fedoraproject.org/fedora/40",
        "http://qemu.org/qemu/kvm"
    ) {
        if let Some(ref devices) = deployment.devices {
            println!("Found {} devices for this deployment", devices.devices.len());
        }
    }

    // Advanced: custom loader configuration
    let mut loader = Loader::with_config(osinfo::LoaderConfig {
        pci_ids_path: Some("/custom/path/pci.ids".into()),
        skip_missing: false,
        ..Default::default()
    });
    loader.load_path("/my/custom/osinfo")?;
    let db = loader.into_database();

    println!("Database stats: {:?}", db.stats());

    Ok(())
}
```

## 12. Legacy C API Reference

The original C API is documented here for reference during migration.

### 12.1 C Loading Entry Points

```c
// Create loader and database
OsinfoLoader *loader = osinfo_loader_new();

// Load from specific paths
osinfo_loader_process_path(loader, "/path/to/db", &err);
osinfo_loader_process_uri(loader, "file:///path/to/db", &err);

// Load from standard locations
osinfo_loader_process_default_path(loader, &err);  // All locations
osinfo_loader_process_system_path(loader, &err);   // System + PCI/USB
osinfo_loader_process_local_path(loader, &err);    // Local only
osinfo_loader_process_user_path(loader, &err);     // User only

// Get populated database
OsinfoDb *db = osinfo_loader_get_db(loader);
```

### 12.2 C Query Operations

- **By ID**: `osinfo_db_get_os(db, id)`, `osinfo_db_get_device(db, id)`, etc.
- **List all**: `osinfo_db_get_os_list(db)`, `osinfo_db_get_device_list(db)`
- **Media identification**: `osinfo_db_identify_media(db, media)`
- **Tree identification**: `osinfo_db_identify_tree(db, tree)`
- **Find deployment**: `osinfo_db_find_deployment(db, os, platform)`

## 13. Key Implementation Notes

### 13.1 Crate Structure

The implementation consists of three crates:

```
osinfo-rs/
├── osinfo-xml/          # Generated from schema (existing)
│   └── src/
│       ├── lib.rs       # Re-exports and core types
│       ├── os.rs        # Os struct
│       ├── platform.rs  # Platform struct
│       ├── device.rs    # Device struct
│       └── ...          # Other entity types
│
├── osinfo/              # Database/Loader layer (new)
│   └── src/
│       ├── lib.rs       # Re-exports osinfo-xml + Database + Loader
│       ├── db.rs        # Database struct
│       ├── loader.rs    # Loader struct
│       ├── query.rs     # MediaQuery, TreeQuery
│       └── hwdata.rs    # PCI/USB IDs parsing
│
└── osinfo-rs/           # CLI binary (new, see Section 14)
    └── src/
        ├── main.rs      # Entry point, clap setup
        ├── query.rs     # Query subcommand
        └── output.rs    # Output formatting
```

### 13.2 Key Design Decisions

1. **Reuse osinfo-xml types**: All entity structs (`Os`, `Platform`, `Device`, etc.) come from `osinfo-xml`
2. **Use osinfo-xml builders**: Create entities using the generated builder pattern
3. **Use osinfo-xml parsing**: Parse XML files using `Libosinfo::from_xml()` and `Entry` enum
4. **Wrap in Arc**: The `Database` stores entities as `Arc<T>` for efficient sharing
5. **String-based IDs**: Use `&str` for lookups instead of custom ID types

### 13.3 Recommended Crate Dependencies

```toml
[package]
name = "osinfo"
version = "0.1.0"

[dependencies]
osinfo-xml = { path = "../osinfo-xml" }  # Generated entity types
roxmltree = "0.20"       # XML parsing (used by osinfo-xml)
regex = "1"              # Pattern matching for media identification
thiserror = "1"          # Error types
walkdir = "2"            # Directory traversal
dirs = "5"               # XDG directory paths
```

### 13.4 Design Principles

1. **Immutable after load**: Database is populated once, then read-only
2. **Arc for sharing**: All entities returned as `Arc<T>` for cheap cloning
3. **No type duplication**: Reuse osinfo-xml types throughout
4. **Builder pattern**: Use osinfo-xml builders for creating entities (e.g., from pci.ids)
5. **Error propagation**: Wrap osinfo-xml errors in own Error type

### 13.5 osinfo-xml Key Features

| Feature | Description |
|---------|-------------|
| `ToXml` trait | Serialize entities back to XML |
| `from_xml()` | Parse entities from `roxmltree::Node` |
| `*Builder` | Builder pattern for each entity type |
| `ConstrainedString` | Validated strings with length/regex checks |
| `Entry` enum | Discriminated union for entity types in `<libosinfo>` |
| Multilingual | `Name`, `Vendor` etc. support `xml:lang` attribute |

## 14. CLI Tool Specification: osinfo-rs

This section specifies the `osinfo-rs` command-line tool, a Rust implementation providing functionality equivalent to the existing osinfo-* tools.

### 14.1 Overview

The `osinfo-rs` binary provides a unified CLI for querying and working with the osinfo database. It uses subcommands to organize functionality.

```
osinfo-rs <SUBCOMMAND> [OPTIONS] [ARGS]
```

### 14.2 Crate Structure

```
osinfo-rs/
├── osinfo-xml/          # Generated XML types (existing)
├── osinfo/              # Database/Loader library (from Section 11)
└── osinfo-rs/           # CLI binary (new)
    ├── Cargo.toml
    └── src/
        ├── main.rs      # Entry point, clap setup
        ├── query.rs     # Query subcommand
        └── output.rs    # Output formatting
```

### 14.3 Dependencies

```toml
[package]
name = "osinfo-rs"
version = "0.1.0"
edition = "2021"

[[bin]]
name = "osinfo-rs"
path = "src/main.rs"

[dependencies]
osinfo = { path = "../osinfo" }
clap = { version = "4", features = ["derive"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
tabled = "0.16"           # Table formatting
anyhow = "1"              # Error handling
```

### 14.4 Global Options

```
OPTIONS:
    -h, --help       Print help information
    -V, --version    Print version information
```

### 14.5 Query Subcommand

The `query` subcommand replicates `osinfo-query` functionality.

#### 14.5.1 Synopsis

```
osinfo-rs query [OPTIONS] <TYPE> [CONDITION...]
```

#### 14.5.2 Arguments

| Argument | Description |
|----------|-------------|
| `TYPE` | Entity type to query: `os`, `platform`, `device`, `deployment` |
| `CONDITION` | Zero or more `KEY=VALUE` filter conditions |

#### 14.5.3 Options

| Option | Short | Description |
|--------|-------|-------------|
| `--sort-key <PROPERTY>` | `-s` | Sort results by property (default: first displayed column) |
| `--fields <PROPERTY,...>` | `-f` | Comma-separated list of properties to display |
| `--format <FORMAT>` | `-o` | Output format: `table` (default), `json`, `csv` |
| `--all-fields` | `-a` | Show all available fields |

#### 14.5.4 Property Names by Type

**OS properties** (`os`):
| Property | Default | Description |
|----------|---------|-------------|
| `short-id` | Yes | Short identifier (e.g., "fedora40") |
| `name` | Yes | Full name (e.g., "Fedora 40") |
| `version` | Yes | Version string |
| `family` | | Kernel family (linux, winnt, bsd, etc.) |
| `distro` | | Distribution name |
| `vendor` | | Vendor name |
| `release-date` | | Release date (YYYY-MM-DD) |
| `eol-date` | | End-of-life date |
| `codename` | | Code name |
| `id` | Yes | Full URI identifier |
| `release-status` | | Release status (released, prerelease, etc.) |

**Platform properties** (`platform`):
| Property | Default | Description |
|----------|---------|-------------|
| `short-id` | Yes | Short identifier |
| `name` | Yes | Full name |
| `version` | Yes | Version string |
| `vendor` | Yes | Vendor name |
| `release-date` | | Release date |
| `eol-date` | | End-of-life date |
| `codename` | | Code name |
| `id` | Yes | Full URI identifier |

**Device properties** (`device`):
| Property | Default | Description |
|----------|---------|-------------|
| `vendor` | Yes | Vendor name |
| `vendor-id` | Yes | Vendor ID (hex) |
| `product` | Yes | Product name |
| `product-id` | Yes | Product ID (hex) |
| `name` | Yes | Device name |
| `class` | Yes | Device class |
| `bus-type` | Yes | Bus type (pci, usb, etc.) |
| `id` | Yes | Full URI identifier |

**Deployment properties** (`deployment`):
| Property | Default | Description |
|----------|---------|-------------|
| `id` | Yes | Full URI identifier |

#### 14.5.5 Examples

```bash
# List all operating systems
osinfo-rs query os

# List Fedora operating systems
osinfo-rs query os vendor="Fedora Project"

# Show specific fields, sorted by version
osinfo-rs query -f short-id,version -s version os distro=fedora

# Output as JSON
osinfo-rs query -o json os family=linux

# List all PCI devices
osinfo-rs query device bus-type=pci

# Find QEMU platforms
osinfo-rs query platform vendor=QEMU
```

#### 14.5.6 Exit Codes

| Code | Meaning |
|------|---------|
| 0 | Success, matches found |
| 1 | No matches found |
| 2 | Error (invalid arguments, database load failure, etc.) |

### 14.6 Implementation

#### 14.6.1 Main Entry Point

```rust
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "osinfo-rs")]
#[command(about = "Query and manage the osinfo database")]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Query the osinfo database
    Query(QueryArgs),
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Query(args) => query::run(args),
    }
}
```

#### 14.6.2 Query Command

```rust
use clap::{Args, ValueEnum};
use osinfo::{Database, load_default};
use std::sync::Arc;

#[derive(Args)]
pub struct QueryArgs {
    /// Entity type to query
    #[arg(value_enum)]
    entity_type: EntityType,

    /// Filter conditions (KEY=VALUE)
    #[arg(value_parser = parse_condition)]
    conditions: Vec<(String, String)>,

    /// Sort by property
    #[arg(short = 's', long)]
    sort_key: Option<String>,

    /// Fields to display (comma-separated)
    #[arg(short = 'f', long, value_delimiter = ',')]
    fields: Option<Vec<String>>,

    /// Output format
    #[arg(short = 'o', long, default_value = "table")]
    format: OutputFormat,

    /// Show all available fields
    #[arg(short = 'a', long)]
    all_fields: bool,
}

#[derive(Clone, ValueEnum)]
enum EntityType {
    Os,
    Platform,
    Device,
    Deployment,
}

#[derive(Clone, ValueEnum)]
enum OutputFormat {
    Table,
    Json,
    Csv,
}

fn parse_condition(s: &str) -> Result<(String, String), String> {
    let parts: Vec<&str> = s.splitn(2, '=').collect();
    if parts.len() != 2 {
        return Err(format!("Invalid condition '{}', expected KEY=VALUE", s));
    }
    Ok((parts[0].to_string(), parts[1].to_string()))
}

pub fn run(args: QueryArgs) -> anyhow::Result<()> {
    let db = load_default()?;

    match args.entity_type {
        EntityType::Os => query_os(&db, &args),
        EntityType::Platform => query_platform(&db, &args),
        EntityType::Device => query_device(&db, &args),
        EntityType::Deployment => query_deployment(&db, &args),
    }
}
```

#### 14.6.3 Entity Querying

```rust
use osinfo_xml::os::Os;
use std::collections::HashMap;

/// Property accessor for OS entities
fn get_os_property(os: &Os, prop: &str) -> Option<String> {
    match prop {
        "short-id" => os.short_ids.first().map(|s| s.value.to_string()),
        "name" => os.names.first().map(|n| n.value.to_string()),
        "version" => os.version.as_ref().map(|v| v.value.to_string()),
        "family" => os.family.as_ref().map(|f| f.value.to_string()),
        "distro" => os.distro.as_ref().map(|d| d.value.to_string()),
        "vendor" => os.vendors.first().map(|v| v.value.to_string()),
        "release-date" => os.release_date.as_ref().map(|d| d.value.to_string()),
        "eol-date" => os.eol_date.as_ref().map(|d| d.value.to_string()),
        "codename" => os.codename.as_ref().map(|c| c.value.to_string()),
        "id" => Some(os.id.to_string()),
        "release-status" => os.release_status.as_ref().map(|s| s.value.to_string()),
        _ => None,
    }
}

fn query_os(db: &Database, args: &QueryArgs) -> anyhow::Result<()> {
    let default_fields = vec!["short-id", "name", "version", "id"];
    let all_fields = vec![
        "short-id", "name", "version", "family", "distro", "vendor",
        "release-date", "eol-date", "codename", "id", "release-status"
    ];

    let fields: Vec<&str> = if args.all_fields {
        all_fields.clone()
    } else {
        args.fields.as_ref()
            .map(|f| f.iter().map(|s| s.as_str()).collect())
            .unwrap_or(default_fields)
    };

    // Filter entities
    let mut results: Vec<Arc<Os>> = db.all_oses()
        .filter(|os| {
            args.conditions.iter().all(|(key, value)| {
                get_os_property(os, key)
                    .map(|v| v.contains(value))
                    .unwrap_or(false)
            })
        })
        .collect();

    // Sort
    let sort_key = args.sort_key.as_deref().unwrap_or(fields[0]);
    results.sort_by(|a, b| {
        let va = get_os_property(a, sort_key).unwrap_or_default();
        let vb = get_os_property(b, sort_key).unwrap_or_default();
        va.cmp(&vb)
    });

    // Output
    output_results(&results, &fields, &args.format, get_os_property)
}
```

#### 14.6.4 Output Formatting

```rust
use tabled::{Table, Tabled, settings::Style};
use serde::Serialize;

fn output_results<T, F>(
    results: &[Arc<T>],
    fields: &[&str],
    format: &OutputFormat,
    get_prop: F,
) -> anyhow::Result<()>
where
    F: Fn(&T, &str) -> Option<String>,
{
    if results.is_empty() {
        return Err(anyhow::anyhow!("No matches found"));
    }

    match format {
        OutputFormat::Table => {
            // Build table rows
            let mut rows: Vec<Vec<String>> = Vec::new();
            for entity in results {
                let row: Vec<String> = fields.iter()
                    .map(|f| get_prop(entity, f).unwrap_or_default())
                    .collect();
                rows.push(row);
            }

            // Print header
            let header: Vec<&str> = fields.iter().copied().collect();
            print_table(&header, &rows);
        }
        OutputFormat::Json => {
            let data: Vec<HashMap<&str, String>> = results.iter()
                .map(|entity| {
                    fields.iter()
                        .map(|&f| (f, get_prop(entity, f).unwrap_or_default()))
                        .collect()
                })
                .collect();
            println!("{}", serde_json::to_string_pretty(&data)?);
        }
        OutputFormat::Csv => {
            println!("{}", fields.join(","));
            for entity in results {
                let row: Vec<String> = fields.iter()
                    .map(|f| {
                        let val = get_prop(entity, f).unwrap_or_default();
                        if val.contains(',') || val.contains('"') {
                            format!("\"{}\"", val.replace('"', "\"\""))
                        } else {
                            val
                        }
                    })
                    .collect();
                println!("{}", row.join(","));
            }
        }
    }

    Ok(())
}

fn print_table(headers: &[&str], rows: &[Vec<String>]) {
    use tabled::{builder::Builder, settings::Style};

    let mut builder = Builder::default();
    builder.push_record(headers.iter().map(|h| h.to_uppercase()));

    for row in rows {
        builder.push_record(row.iter());
    }

    let table = builder.build().with(Style::sharp()).to_string();
    println!("{}", table);
}
```

### 14.7 Sample Output

#### 14.7.1 Table Format (default)

```
$ osinfo-rs query os vendor="Fedora Project"
┌──────────────────────┬────────────────┬─────────┬──────────────────────────────────────────┐
│ SHORT-ID             │ NAME           │ VERSION │ ID                                       │
├──────────────────────┼────────────────┼─────────┼──────────────────────────────────────────┤
│ fedora38             │ Fedora 38      │ 38      │ http://fedoraproject.org/fedora/38       │
│ fedora39             │ Fedora 39      │ 39      │ http://fedoraproject.org/fedora/39       │
│ fedora40             │ Fedora 40      │ 40      │ http://fedoraproject.org/fedora/40       │
│ fedora-rawhide       │ Fedora Rawhide │ Rawhide │ http://fedoraproject.org/fedora/rawhide  │
└──────────────────────┴────────────────┴─────────┴──────────────────────────────────────────┘
```

#### 14.7.2 JSON Format

```
$ osinfo-rs query -o json os short-id=fedora40
[
  {
    "short-id": "fedora40",
    "name": "Fedora 40",
    "version": "40",
    "id": "http://fedoraproject.org/fedora/40"
  }
]
```

#### 14.7.3 CSV Format

```
$ osinfo-rs query -o csv -f short-id,name,version os distro=fedora
short-id,name,version
fedora38,Fedora 38,38
fedora39,Fedora 39,39
fedora40,Fedora 40,40
```

### 14.8 Future Subcommands

The following subcommands may be added to replicate other osinfo-* tools:

| Subcommand | C Equivalent | Description |
|------------|--------------|-------------|
| `detect` | `osinfo-detect` | Detect OS from media/tree |
| `install-script` | `osinfo-install-script` | Generate install scripts |
| `db validate` | `osinfo-db-validate` | Validate database files |

---

## Summary of Critical Files

### Reference Documentation
| File | Purpose |
|------|---------|
| `docs/database-layout.txt` | Official database layout specification |
| `osinfo-db/data/schema/osinfo.rng.in` | RelaxNG XML schema |

### Original C Implementation (for reference)
| File | Purpose |
|------|---------|
| `osinfo/osinfo_loader.c` | Database loading implementation |
| `osinfo/osinfo_db.c` | Database query implementation |
| `osinfo/osinfo_entity.c` | Base entity class |
| `osinfo/osinfo_os.c` | OS entity class |
| `osinfo/osinfo_device.c` | Device entity class |
| `osinfo/osinfo_platform.c` | Platform entity class |
| `osinfo/osinfo_install_script.c` | Install script entity class |
| `osinfo/osinfo_datamap.c` | Datamap entity class |
| `osinfo/osinfo_deployment.c` | Deployment entity class |

### Existing osinfo-xml Crate (reuse)
| File | Purpose |
|------|---------|
| `osinfo-rs/osinfo-xml/src/lib.rs` | Core types: Error, ToXml, ConstrainedString |
| `osinfo-rs/osinfo-xml/src/os.rs` | Os struct and OsBuilder |
| `osinfo-rs/osinfo-xml/src/platform.rs` | Platform struct |
| `osinfo-rs/osinfo-xml/src/device.rs` | Device struct |
| `osinfo-rs/osinfo-xml/src/libosinfo.rs` | Libosinfo root element and Entry enum |
| `osinfo-rs/osinfo-xml/src/install_script.rs` | InstallScript struct |
| `osinfo-rs/osinfo-xml/src/datamap.rs` | Datamap struct |
| `osinfo-rs/osinfo-xml/src/deployment.rs` | Deployment struct |

### New osinfo Crate (to create)
| File | Purpose |
|------|---------|
| `osinfo-rs/osinfo/src/lib.rs` | Public API re-exports, convenience functions |
| `osinfo-rs/osinfo/src/db.rs` | Database struct and query methods |
| `osinfo-rs/osinfo/src/loader.rs` | Loader struct and loading logic |
| `osinfo-rs/osinfo/src/query.rs` | MediaQuery, TreeQuery, match types |
| `osinfo-rs/osinfo/src/hwdata.rs` | PCI/USB IDs parsing |
| `osinfo-rs/osinfo/src/error.rs` | Error types |

### New osinfo-rs CLI Crate (to create)
| File | Purpose |
|------|---------|
| `osinfo-rs/osinfo-rs/Cargo.toml` | CLI binary dependencies (clap, tabled, etc.) |
| `osinfo-rs/osinfo-rs/src/main.rs` | Entry point, clap CLI setup |
| `osinfo-rs/osinfo-rs/src/query.rs` | Query subcommand implementation |
| `osinfo-rs/osinfo-rs/src/output.rs` | Output formatting (table, JSON, CSV) |
