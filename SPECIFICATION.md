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

### 14.3 Dependencies

### 14.4 Global Options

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
