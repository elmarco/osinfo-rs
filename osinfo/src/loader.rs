//! Database loader for osinfo data.

use std::fs;
use std::path::{Path, PathBuf};

use osinfo_xml::libosinfo::entry::Entry;
use osinfo_xml::Libosinfo;
use rayon::prelude::*;
use tracing::{debug, info, instrument, trace, warn};
use walkdir::WalkDir;

use crate::db::Database;
use crate::error::{Error, Result};

/// Database loader configuration.
#[derive(Debug, Clone)]
pub struct LoaderConfig {
    /// PCI IDs file path (optional override).
    pub pci_ids_path: Option<PathBuf>,
    /// USB IDs file path (optional override).
    pub usb_ids_path: Option<PathBuf>,
    /// Skip missing directories without error.
    pub skip_missing: bool,
    /// Emit warnings for invalid files.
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

/// Database loader.
///
/// Loads osinfo data from XML files and external data sources (pci.ids, usb.ids).
pub struct Loader {
    config: LoaderConfig,
    db: Database,
}

impl Loader {
    /// Create a new loader with default configuration.
    pub fn new() -> Self {
        Self::with_config(LoaderConfig::default())
    }

    /// Create a new loader with custom configuration.
    pub fn with_config(config: LoaderConfig) -> Self {
        Self {
            config,
            db: Database::new(),
        }
    }

    /// Load from a specific path (recursively finds all .xml files).
    #[instrument(skip(self), fields(path = %path.as_ref().display()))]
    pub fn load_path(&mut self, path: impl AsRef<Path>) -> Result<()> {
        let path = path.as_ref();
        if !path.exists() {
            if self.config.skip_missing {
                debug!("Path does not exist, skipping");
                return Ok(());
            }
            return Err(Error::Path(format!(
                "Path does not exist: {}",
                path.display()
            )));
        }

        info!("Loading XML files from path");

        // Collect all XML file paths first
        let xml_files: Vec<PathBuf> = WalkDir::new(path)
            .follow_links(true)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().is_some_and(|ext| ext == "xml"))
            .map(|e| e.path().to_path_buf())
            .collect();

        let file_count = xml_files.len();
        debug!(file_count, "Found XML files to process");

        // Parse all XML files in parallel
        let warn_on_invalid = self.config.warn_on_invalid;
        let parsed_entries: Vec<Vec<Entry>> = xml_files
            .par_iter()
            .filter_map(|file_path| {
                trace!(file = %file_path.display(), "Loading XML file");
                match parse_xml_file(file_path) {
                    Ok(entries) => Some(entries),
                    Err(e) => {
                        if warn_on_invalid {
                            warn!(file = %file_path.display(), error = %e, "Failed to load file");
                        }
                        None
                    }
                }
            })
            .collect();

        // Merge all entries into database (sequential to avoid contention)
        for entries in parsed_entries {
            for entry in entries {
                match entry {
                    Entry::Os(os) => self.db.add_os(os),
                    Entry::Platform(platform) => self.db.add_platform(platform),
                    Entry::Device(device) => self.db.add_device(device),
                    Entry::InstallScript(script) => self.db.add_install_script(script),
                    Entry::Datamap(datamap) => self.db.add_datamap(datamap),
                    Entry::Deployment(deployment) => self.db.add_deployment(deployment),
                }
            }
        }

        info!(file_count, "Finished loading XML files from path");
        Ok(())
    }

    /// Load from system location ($OSINFO_SYSTEM_DIR or /usr/share/osinfo).
    pub fn load_system(&mut self) -> Result<()> {
        let path = std::env::var("OSINFO_SYSTEM_DIR")
            .unwrap_or_else(|_| "/usr/share/osinfo".to_string());
        self.load_path(path)
    }

    /// Load from local location ($OSINFO_LOCAL_DIR or /etc/osinfo).
    pub fn load_local(&mut self) -> Result<()> {
        let path =
            std::env::var("OSINFO_LOCAL_DIR").unwrap_or_else(|_| "/etc/osinfo".to_string());
        self.load_path(path)
    }

    /// Load from user location ($OSINFO_USER_DIR or ~/.config/osinfo).
    pub fn load_user(&mut self) -> Result<()> {
        let path = std::env::var("OSINFO_USER_DIR").unwrap_or_else(|_| {
            dirs::config_dir()
                .map(|p| p.join("osinfo"))
                .unwrap_or_else(|| PathBuf::from("~/.config/osinfo"))
                .to_string_lossy()
                .to_string()
        });
        self.load_path(path)
    }

    /// Load from all standard locations (system + local + user).
    #[instrument(skip(self))]
    pub fn load_default(&mut self) -> Result<()> {
        info!("Loading database from default locations");

        // Load PCI/USB IDs first (lowest priority)
        info!("Loading PCI IDs...");
        self.load_pci_ids()?;
        info!("Loading USB IDs...");
        self.load_usb_ids()?;

        // Then load native XML from all locations (in priority order)
        info!("Loading system osinfo...");
        let _ = self.load_system();
        info!("Loading local osinfo...");
        let _ = self.load_local();
        info!("Loading user osinfo...");
        let _ = self.load_user();

        info!("Finished loading default database");
        Ok(())
    }

    /// Load PCI IDs from system or configured path.
    #[instrument(skip(self))]
    pub fn load_pci_ids(&mut self) -> Result<()> {
        let paths = self
            .config
            .pci_ids_path
            .as_ref()
            .map(|p| vec![p.clone()])
            .unwrap_or_else(|| {
                vec![
                    PathBuf::from("/usr/share/hwdata/pci.ids"),
                    PathBuf::from("/usr/share/misc/pci.ids"),
                    PathBuf::from("/usr/share/pci.ids"),
                ]
            });

        for path in paths {
            if path.exists() {
                info!(path = %path.display(), "Found PCI IDs file");
                return self.parse_pci_ids(&path);
            }
        }
        debug!("No PCI IDs file found");
        Ok(())
    }

    /// Load USB IDs from system or configured path.
    #[instrument(skip(self))]
    pub fn load_usb_ids(&mut self) -> Result<()> {
        let paths = self
            .config
            .usb_ids_path
            .as_ref()
            .map(|p| vec![p.clone()])
            .unwrap_or_else(|| {
                vec![
                    PathBuf::from("/usr/share/hwdata/usb.ids"),
                    PathBuf::from("/usr/share/misc/usb.ids"),
                    PathBuf::from("/usr/share/usb.ids"),
                ]
            });

        for path in paths {
            if path.exists() {
                info!(path = %path.display(), "Found USB IDs file");
                return self.parse_usb_ids(&path);
            }
        }
        debug!("No USB IDs file found");
        Ok(())
    }

    /// Parse PCI IDs file and create Device entities.
    #[instrument(skip(self), fields(path = %path.display()))]
    fn parse_pci_ids(&mut self, path: &Path) -> Result<()> {
        info!("Parsing PCI IDs file");
        let content = fs::read_to_string(path)?;
        debug!(size = content.len(), "Read PCI IDs file");

        // Phase 1: Parse all device entries (fast, sequential)
        let device_entries = parse_hwdata_pci(&content);
        debug!(entries = device_entries.len(), "Parsed PCI device entries");

        // Phase 2: Filter out existing devices
        let new_entries: Vec<_> = device_entries
            .into_iter()
            .filter(|entry| !self.db.has_device(&entry.entity_id))
            .collect();
        debug!(new_entries = new_entries.len(), "New PCI devices to add");

        // Phase 3: Create Device objects in parallel
        let devices: Vec<_> = new_entries
            .par_iter()
            .filter_map(|entry| create_hw_device(entry, HwBusType::Pci).ok())
            .collect();

        // Phase 4: Add to database (sequential)
        let device_count = devices.len();
        for device in devices {
            self.db.add_device(device);
        }

        info!(device_count, "Finished parsing PCI IDs");
        Ok(())
    }

    /// Parse USB IDs file and create Device entities.
    #[instrument(skip(self), fields(path = %path.display()))]
    fn parse_usb_ids(&mut self, path: &Path) -> Result<()> {
        info!("Parsing USB IDs file");
        let content = fs::read_to_string(path)?;
        debug!(size = content.len(), "Read USB IDs file");

        // Phase 1: Parse all device entries (fast, sequential)
        let device_entries = parse_hwdata_usb(&content);
        debug!(entries = device_entries.len(), "Parsed USB device entries");

        // Phase 2: Filter out existing devices
        let new_entries: Vec<_> = device_entries
            .into_iter()
            .filter(|entry| !self.db.has_device(&entry.entity_id))
            .collect();
        debug!(new_entries = new_entries.len(), "New USB devices to add");

        // Phase 3: Create Device objects in parallel
        let devices: Vec<_> = new_entries
            .par_iter()
            .filter_map(|entry| create_hw_device(entry, HwBusType::Usb).ok())
            .collect();

        // Phase 4: Add to database (sequential)
        let device_count = devices.len();
        for device in devices {
            self.db.add_device(device);
        }

        info!(device_count, "Finished parsing USB IDs");
        Ok(())
    }

    /// Consume the loader and return the populated database.
    pub fn into_database(self) -> Database {
        self.db
    }

    /// Get a reference to the current database state.
    pub fn database(&self) -> &Database {
        &self.db
    }

    /// Get a mutable reference to the current database state.
    pub fn database_mut(&mut self) -> &mut Database {
        &mut self.db
    }
}

impl Default for Loader {
    fn default() -> Self {
        Self::new()
    }
}

/// Parsed hardware device entry with all IDs.
struct HwDeviceEntry {
    entity_id: String,
    device_name: String,
    vendor_name: String,
    vendor_id: String,
    product_id: String,
}

/// Parse PCI IDs file content and return device entries.
/// This is a fast parsing pass that doesn't create Device objects.
fn parse_hwdata_pci(content: &str) -> Vec<HwDeviceEntry> {
    let mut entries = Vec::new();
    let mut current_vendor: Option<(String, String)> = None;

    for line in content.lines() {
        // Skip comments and empty lines
        if line.starts_with('#') || line.is_empty() {
            continue;
        }

        // Skip class definitions (lines starting with 'C')
        if line.starts_with('C') {
            break; // Classes come after devices, we can stop
        }

        if !line.starts_with('\t') {
            // Vendor line: "XXXX  Vendor Name"
            if let Some((id, name)) = line.split_once("  ") {
                let id = id.trim();
                // Validate it looks like a hex ID
                if id.len() == 4 && id.chars().all(|c| c.is_ascii_hexdigit()) {
                    current_vendor = Some((id.to_string(), name.trim().to_string()));
                }
            }
        } else if !line.starts_with("\t\t") {
            // Device line (single tab): "\tXXXX  Device Name"
            if let Some((vendor_id, vendor_name)) = &current_vendor {
                let line = line.trim_start_matches('\t');
                if let Some((device_id, device_name)) = line.split_once("  ") {
                    let device_id = device_id.trim();
                    if device_id.len() == 4 && device_id.chars().all(|c| c.is_ascii_hexdigit()) {
                        let entity_id = format!("http://pcisig.com/pci/{}/{}", vendor_id, device_id);
                        entries.push(HwDeviceEntry {
                            entity_id,
                            device_name: device_name.trim().to_string(),
                            vendor_name: vendor_name.clone(),
                            vendor_id: vendor_id.clone(),
                            product_id: device_id.to_string(),
                        });
                    }
                }
            }
        }
        // Skip subsystem lines (double tab)
    }

    entries
}

/// Parse USB IDs file content and return device entries.
/// This is a fast parsing pass that doesn't create Device objects.
fn parse_hwdata_usb(content: &str) -> Vec<HwDeviceEntry> {
    let mut entries = Vec::new();
    let mut current_vendor: Option<(String, String)> = None;

    for line in content.lines() {
        // Skip comments and empty lines
        if line.starts_with('#') || line.is_empty() {
            continue;
        }

        // Skip class definitions and other sections
        if line.starts_with('C')
            || line.starts_with("AT ")
            || line.starts_with("HID ")
            || line.starts_with("R ")
            || line.starts_with("BIAS ")
            || line.starts_with("PHY ")
            || line.starts_with("HUT ")
            || line.starts_with("L ")
            || line.starts_with("HCC ")
            || line.starts_with("VT ")
        {
            current_vendor = None;
            continue;
        }

        if !line.starts_with('\t') {
            // Vendor line: "XXXX  Vendor Name"
            if let Some((id, name)) = line.split_once("  ") {
                let id = id.trim();
                // Validate it looks like a hex ID
                if id.len() == 4 && id.chars().all(|c| c.is_ascii_hexdigit()) {
                    current_vendor = Some((id.to_string(), name.trim().to_string()));
                }
            }
        } else if !line.starts_with("\t\t") {
            // Device line (single tab): "\tXXXX  Device Name"
            if let Some((vendor_id, vendor_name)) = &current_vendor {
                let line = line.trim_start_matches('\t');
                if let Some((device_id, device_name)) = line.split_once("  ") {
                    let device_id = device_id.trim();
                    if device_id.len() == 4 && device_id.chars().all(|c| c.is_ascii_hexdigit()) {
                        let entity_id = format!("http://usb.org/usb/{}/{}", vendor_id, device_id);
                        entries.push(HwDeviceEntry {
                            entity_id,
                            device_name: device_name.trim().to_string(),
                            vendor_name: vendor_name.clone(),
                            vendor_id: vendor_id.clone(),
                            product_id: device_id.to_string(),
                        });
                    }
                }
            }
        }
        // Skip interface lines (double tab)
    }

    entries
}

/// Parse a single XML file and return all entries.
/// This is a standalone function for parallel processing.
fn parse_xml_file(path: &Path) -> Result<Vec<Entry>> {
    let content = fs::read_to_string(path)?;

    // Check for empty/blackout files
    if content.trim().is_empty() {
        return Ok(Vec::new());
    }

    let doc = roxmltree::Document::parse(&content)
        .map_err(|e| Error::XmlParse(format!("{}: {}", path.display(), e)))?;

    let root = doc.root_element();
    if root.tag_name().name() != "libosinfo" {
        return Ok(Vec::new()); // Not an osinfo file
    }

    let libosinfo = Libosinfo::from_xml(&root)?;
    Ok(libosinfo.entries)
}

/// Bus type for device creation.
enum HwBusType {
    Pci,
    Usb,
}

/// Create a Device entity from hwdata information.
fn create_hw_device(
    entry: &HwDeviceEntry,
    bus_type: HwBusType,
) -> std::result::Result<osinfo_xml::device::Device, osinfo_xml::Error> {
    use osinfo_xml::device::bus_type::bus_type_choice::BusTypeChoice;
    use osinfo_xml::device::bus_type::BusType;
    use osinfo_xml::device::name::Name;
    use osinfo_xml::device::product::Product;
    use osinfo_xml::device::product_id::product_id_choice::ProductIdChoice;
    use osinfo_xml::device::product_id::ProductId;
    use osinfo_xml::device::vendor::Vendor;
    use osinfo_xml::device::vendor_id::VendorId;
    use osinfo_xml::device::Device;
    use osinfo_xml::ToXml;

    let name_elem = Name::builder().value(entry.device_name.trim())?.build()?;
    let vendor_elem = Vendor::builder().value(entry.vendor_name.as_str())?.build()?;

    // Create vendor_id element
    let vendor_id_elem = VendorId::builder().value(entry.vendor_id.as_str())?.build()?;

    // Create product element (same as device name from pci.ids/usb.ids)
    let product_elem = Product::builder().value(entry.device_name.trim())?.build()?;

    // Create product_id element
    let product_id_elem = ProductId::builder()
        .product_id_choice(ProductIdChoice::Value(entry.product_id.clone()))?
        .build()?;

    // Create bus_type element
    let bus_type_choice = match bus_type {
        HwBusType::Pci => BusTypeChoice::Pci,
        HwBusType::Usb => BusTypeChoice::Usb,
    };
    let bus_type_elem = BusType::builder().bus_type_choice(bus_type_choice)?.build()?;

    Device::builder()
        .id(entry.entity_id.as_str())?
        .name(name_elem)?
        .vendor(vendor_elem)?
        .vendor_id(Some(vendor_id_elem))?
        .product(Some(product_elem))?
        .product_id(Some(product_id_elem))?
        .bus_type(Some(bus_type_elem))?
        .build()
}

/// Load database from all default locations.
pub fn load_default() -> Result<Database> {
    let mut loader = Loader::new();
    loader.load_default()?;
    Ok(loader.into_database())
}

/// Load database from a specific path only.
pub fn load_path(path: impl AsRef<Path>) -> Result<Database> {
    let mut loader = Loader::new();
    loader.load_path(path)?;
    Ok(loader.into_database())
}
