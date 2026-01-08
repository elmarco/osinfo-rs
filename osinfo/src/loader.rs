//! Database loader for osinfo data.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use osinfo_xml::Libosinfo;
use osinfo_xml::libosinfo::entry::Entry;
use rayon::prelude::*;
use tracing::{debug, info, instrument, trace, warn};
use walkdir::WalkDir;

use crate::db::Database;
use crate::error::{Error, Result};

// ============================================================================
// Data Structures for Three-Phase Loading
// ============================================================================

/// Supported entity types with their directory names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EntityType {
    Os,
    Platform,
    Device,
    InstallScript,
    Datamap,
    Deployment,
}

impl EntityType {
    /// Returns the directory name for this entity type.
    pub fn dir_name(&self) -> &'static str {
        match self {
            EntityType::Os => "os",
            EntityType::Platform => "platform",
            EntityType::Device => "device",
            EntityType::InstallScript => "install-script",
            EntityType::Datamap => "datamap",
            EntityType::Deployment => "deployment",
        }
    }

    /// Parse entity type from directory name.
    pub fn from_dir_name(name: &str) -> Option<Self> {
        match name {
            "os" => Some(EntityType::Os),
            "platform" => Some(EntityType::Platform),
            "device" => Some(EntityType::Device),
            "install-script" => Some(EntityType::InstallScript),
            "datamap" => Some(EntityType::Datamap),
            "deployment" => Some(EntityType::Deployment),
            _ => None,
        }
    }

    /// All entity types for iteration.
    pub fn all() -> &'static [EntityType] {
        &[
            EntityType::Os,
            EntityType::Platform,
            EntityType::Device,
            EntityType::InstallScript,
            EntityType::Datamap,
            EntityType::Deployment,
        ]
    }
}

/// Priority level for database locations.
/// Higher priority overrides lower priority.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Priority {
    /// External data (pci.ids, usb.ids) - lowest priority
    External = 0,
    /// System location (/usr/share/osinfo)
    System = 1,
    /// Local location (/etc/osinfo)
    Local = 2,
    /// User location (~/.config/osinfo) - highest priority
    User = 3,
}

/// Status of a gathered file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileStatus {
    /// Normal file with content to load.
    Normal,
    /// Black-out file (zero-length or symlink to /dev/null).
    /// Suppresses loading from lower-priority locations.
    Blackout,
}

/// A file gathered during Phase 1.
#[derive(Debug, Clone)]
pub struct GatheredFile {
    /// Full path to the file.
    pub path: PathBuf,
    /// Priority level of this file's location.
    pub priority: Priority,
    /// Whether this is a base file or extension file.
    pub is_extension: bool,
    /// For extension files, the alphabetical sort order.
    pub extension_order: Option<String>,
    /// File status (normal or blackout).
    pub status: FileStatus,
}

/// Unique key for an entity, combining type and expected ID.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct EntityPath {
    /// The entity type.
    pub entity_type: EntityType,
    /// The domain (e.g., "fedoraproject.org").
    pub domain: String,
    /// The entity name without extension (e.g., "fedora-40").
    pub entity_name: String,
}

impl EntityPath {
    /// Derive the expected entity ID from the path.
    ///
    /// Example: EntityPath { Os, "fedoraproject.org", "fedora-40" }
    ///       -> "http://fedoraproject.org/fedora/40"
    pub fn expected_id(&self) -> String {
        // Replace '-' back to '/' in entity name to reconstruct URI path
        let path_part = self.entity_name.replace('-', "/");
        format!("http://{}/{}", self.domain, path_part)
    }
}

/// All files associated with a single entity.
#[derive(Debug, Clone, Default)]
pub struct EntityFiles {
    /// The base entity file (if present and not blackout).
    pub base_file: Option<GatheredFile>,
    /// Extension files from .d/ directory, sorted alphabetically.
    pub extension_files: Vec<GatheredFile>,
    /// Whether this entity is blacked out (suppressed).
    pub is_blacked_out: bool,
}

/// Result of Phase 1: all gathered files organized by entity.
#[derive(Debug, Default)]
pub struct GatheredDatabase {
    /// Map from entity path to its files.
    pub entities: HashMap<EntityPath, EntityFiles>,
    /// Set of entity IDs that are blacked out.
    pub blackouts: HashSet<String>,
}

// ============================================================================
// Loader Configuration
// ============================================================================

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
        let path =
            std::env::var("OSINFO_SYSTEM_DIR").unwrap_or_else(|_| "/usr/share/osinfo".to_string());
        self.load_path(path)
    }

    /// Load from local location ($OSINFO_LOCAL_DIR or /etc/osinfo).
    pub fn load_local(&mut self) -> Result<()> {
        let path = std::env::var("OSINFO_LOCAL_DIR").unwrap_or_else(|_| "/etc/osinfo".to_string());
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

    // ========================================================================
    // Path Helpers
    // ========================================================================

    /// Get system path.
    fn get_system_path(&self) -> PathBuf {
        std::env::var("OSINFO_SYSTEM_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("/usr/share/osinfo"))
    }

    /// Get local path.
    fn get_local_path(&self) -> PathBuf {
        std::env::var("OSINFO_LOCAL_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("/etc/osinfo"))
    }

    /// Get user path.
    fn get_user_path(&self) -> PathBuf {
        std::env::var("OSINFO_USER_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|_| {
                dirs::config_dir()
                    .map(|p| p.join("osinfo"))
                    .unwrap_or_else(|| PathBuf::from("~/.config/osinfo"))
            })
    }

    /// Get native locations with their priorities.
    fn get_native_locations(&self) -> Vec<(Priority, PathBuf)> {
        vec![
            (Priority::System, self.get_system_path()),
            (Priority::Local, self.get_local_path()),
            (Priority::User, self.get_user_path()),
        ]
    }

    // ========================================================================
    // Phase 1: Gathering
    // ========================================================================

    /// Detect if a file is a black-out file.
    fn detect_file_status(&self, path: &Path) -> Result<FileStatus> {
        // Check if it's a symlink to /dev/null
        if path.is_symlink() {
            if let Ok(target) = fs::read_link(path) {
                if target == Path::new("/dev/null") {
                    return Ok(FileStatus::Blackout);
                }
            }
        }

        // Check if it's a zero-length file
        let metadata = fs::metadata(path)?;
        if metadata.len() == 0 {
            return Ok(FileStatus::Blackout);
        }

        Ok(FileStatus::Normal)
    }

    /// Phase 1: Gather all native files from all locations.
    #[instrument(skip(self))]
    fn gather_native_files(&self) -> Result<GatheredDatabase> {
        let mut gathered = GatheredDatabase::default();

        // Gather from each location in priority order
        // Later locations can override or blackout earlier ones
        for (priority, path) in self.get_native_locations() {
            if path.exists() {
                debug!(path = %path.display(), ?priority, "Gathering from location");
                self.gather_from_location(&mut gathered, &path, priority)?;
            } else {
                debug!(path = %path.display(), "Location does not exist, skipping");
            }
        }

        info!(
            entities = gathered.entities.len(),
            blackouts = gathered.blackouts.len(),
            "Finished gathering native files"
        );

        Ok(gathered)
    }

    /// Gather files from a single location.
    fn gather_from_location(
        &self,
        gathered: &mut GatheredDatabase,
        root: &Path,
        priority: Priority,
    ) -> Result<()> {
        // Iterate over entity type directories
        for entity_type in EntityType::all() {
            let type_dir = root.join(entity_type.dir_name());
            if type_dir.exists() && type_dir.is_dir() {
                self.gather_entity_type_dir(gathered, &type_dir, *entity_type, priority)?;
            }
        }

        Ok(())
    }

    /// Gather files from an entity type directory.
    fn gather_entity_type_dir(
        &self,
        gathered: &mut GatheredDatabase,
        type_dir: &Path,
        entity_type: EntityType,
        priority: Priority,
    ) -> Result<()> {
        // Iterate over domain directories
        let entries = match fs::read_dir(type_dir) {
            Ok(entries) => entries,
            Err(e) => {
                warn!(path = %type_dir.display(), error = %e, "Failed to read entity type directory");
                return Ok(());
            }
        };

        for domain_entry in entries.filter_map(|e| e.ok()) {
            let domain_path = domain_entry.path();

            if !domain_path.is_dir() {
                continue;
            }

            let domain = domain_entry.file_name().to_string_lossy().to_string();
            self.gather_domain_dir(gathered, &domain_path, entity_type, &domain, priority)?;
        }

        Ok(())
    }

    /// Gather files from a domain directory.
    fn gather_domain_dir(
        &self,
        gathered: &mut GatheredDatabase,
        domain_dir: &Path,
        entity_type: EntityType,
        domain: &str,
        priority: Priority,
    ) -> Result<()> {
        let entries = match fs::read_dir(domain_dir) {
            Ok(entries) => entries,
            Err(e) => {
                warn!(path = %domain_dir.display(), error = %e, "Failed to read domain directory");
                return Ok(());
            }
        };

        for entry in entries.filter_map(|e| e.ok()) {
            let path = entry.path();
            let file_name = entry.file_name().to_string_lossy().to_string();

            if path.is_file() && file_name.ends_with(".xml") {
                // This is a base entity file
                let entity_name = file_name.strip_suffix(".xml").unwrap().to_string();
                let entity_path = EntityPath {
                    entity_type,
                    domain: domain.to_string(),
                    entity_name,
                };

                let status = self.detect_file_status(&path).unwrap_or(FileStatus::Normal);
                let gathered_file = GatheredFile {
                    path: path.clone(),
                    priority,
                    is_extension: false,
                    extension_order: None,
                    status,
                };

                self.add_base_file(gathered, entity_path, gathered_file);
            } else if path.is_dir() && file_name.ends_with(".d") {
                // This is an extension directory
                let entity_name = file_name.strip_suffix(".d").unwrap().to_string();
                let entity_path = EntityPath {
                    entity_type,
                    domain: domain.to_string(),
                    entity_name,
                };

                self.gather_extension_dir(gathered, &path, entity_path, priority)?;
            }
        }

        Ok(())
    }

    /// Add a base file, handling priority and blackout logic.
    fn add_base_file(
        &self,
        gathered: &mut GatheredDatabase,
        entity_path: EntityPath,
        file: GatheredFile,
    ) {
        let entry = gathered.entities.entry(entity_path.clone()).or_default();

        // If this is a blackout, mark the entity as blacked out
        if file.status == FileStatus::Blackout {
            entry.is_blacked_out = true;
            entry.base_file = None;
            entry.extension_files.clear();
            gathered.blackouts.insert(entity_path.expected_id());
            debug!(
                entity = %entity_path.expected_id(),
                path = %file.path.display(),
                "Entity blacked out"
            );
            return;
        }

        // If already blacked out by higher priority, check if we should clear it
        if entry.is_blacked_out {
            if let Some(existing) = &entry.base_file {
                if existing.priority >= file.priority {
                    // Existing blackout is higher or equal priority, ignore this file
                    return;
                }
            }
            // This is a higher priority file, clear the blackout
            entry.is_blacked_out = false;
            gathered.blackouts.remove(&entity_path.expected_id());
        }

        // Higher priority replaces lower priority completely
        if let Some(existing) = &entry.base_file {
            if file.priority > existing.priority {
                // Higher priority: replace base file and clear extensions
                entry.base_file = Some(file);
                entry.extension_files.clear();
            }
            // Same or lower priority: keep existing (first wins at same level)
        } else {
            entry.base_file = Some(file);
        }
    }

    /// Gather extension files from a .d/ directory.
    fn gather_extension_dir(
        &self,
        gathered: &mut GatheredDatabase,
        ext_dir: &Path,
        entity_path: EntityPath,
        priority: Priority,
    ) -> Result<()> {
        let entry = gathered.entities.entry(entity_path.clone()).or_default();

        // If entity is blacked out, don't gather extensions
        if entry.is_blacked_out {
            return Ok(());
        }

        // Only gather extensions for the same or higher priority level as the base file
        if let Some(base) = &entry.base_file {
            if priority < base.priority {
                // Extensions from lower priority are ignored
                return Ok(());
            }
        }

        // Gather all .xml files in the extension directory
        let mut ext_files: Vec<GatheredFile> = Vec::new();

        let entries = match fs::read_dir(ext_dir) {
            Ok(entries) => entries,
            Err(e) => {
                warn!(path = %ext_dir.display(), error = %e, "Failed to read extension directory");
                return Ok(());
            }
        };

        for file_entry in entries.filter_map(|e| e.ok()) {
            let path = file_entry.path();
            let file_name = file_entry.file_name().to_string_lossy().to_string();

            if path.is_file() && file_name.ends_with(".xml") {
                let status = self.detect_file_status(&path).unwrap_or(FileStatus::Normal);

                // Extension blackout files suppress that extension only
                if status == FileStatus::Blackout {
                    continue;
                }

                ext_files.push(GatheredFile {
                    path,
                    priority,
                    is_extension: true,
                    extension_order: Some(file_name.clone()),
                    status,
                });
            }
        }

        // Sort extensions alphabetically
        ext_files.sort_by(|a, b| a.extension_order.cmp(&b.extension_order));

        // Add to entity's extension files
        entry.extension_files.extend(ext_files);

        Ok(())
    }

    // ========================================================================
    // Phase 2: External Data
    // ========================================================================

    /// Phase 2: Load external data (pci.ids, usb.ids), filtering blackouts.
    ///
    /// Parses PCI and USB files in parallel for better performance.
    fn load_external_data(&mut self, blackouts: &HashSet<String>) -> Result<()> {
        // Find the PCI and USB files
        let pci_path = self.find_pci_ids_path();
        let usb_path = self.find_usb_ids_path();

        // Parse both files in parallel
        let (pci_devices, usb_devices) = rayon::join(
            || {
                pci_path.and_then(|path| {
                    info!(path = %path.display(), "Found PCI IDs file");
                    parse_hwdata_file(&path, HwBusType::Pci, blackouts)
                })
            },
            || {
                usb_path.and_then(|path| {
                    info!(path = %path.display(), "Found USB IDs file");
                    parse_hwdata_file(&path, HwBusType::Usb, blackouts)
                })
            },
        );

        // Add devices to database (sequential to avoid contention)
        if let Some(devices) = pci_devices {
            debug!(count = devices.len(), "Adding PCI devices");
            for device in devices {
                self.db.add_device(device);
            }
        }

        if let Some(devices) = usb_devices {
            debug!(count = devices.len(), "Adding USB devices");
            for device in devices {
                self.db.add_device(device);
            }
        }

        Ok(())
    }

    /// Find the PCI IDs file path.
    fn find_pci_ids_path(&self) -> Option<PathBuf> {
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

        paths.into_iter().find(|p| p.exists())
    }

    /// Find the USB IDs file path.
    fn find_usb_ids_path(&self) -> Option<PathBuf> {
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

        paths.into_iter().find(|p| p.exists())
    }

    // ========================================================================
    // Phase 3: Load Native XML Files
    // ========================================================================

    /// Phase 3: Load native XML files in proper order.
    ///
    /// This uses parallel parsing for performance while maintaining correct
    /// ordering for augmentation (base files before extensions).
    fn load_native_files(&mut self, gathered: &GatheredDatabase) -> Result<()> {
        // Collect all files to parse with their metadata
        let mut files_to_parse: Vec<(&EntityPath, &GatheredFile, bool)> = Vec::new();
        let mut skipped_count = 0;

        for (entity_path, entity_files) in &gathered.entities {
            if entity_files.is_blacked_out {
                skipped_count += 1;
                continue;
            }

            // Base file (not augmenting)
            if let Some(base_file) = &entity_files.base_file {
                files_to_parse.push((entity_path, base_file, false));
            }

            // Extension files (augmenting)
            for ext_file in &entity_files.extension_files {
                files_to_parse.push((entity_path, ext_file, true));
            }
        }

        let file_count = files_to_parse.len();
        debug!(files = file_count, "Parsing XML files in parallel");

        // Parse all files in parallel
        let parsed_results: Vec<_> = files_to_parse
            .par_iter()
            .filter_map(
                |(entity_path, file, is_augmenting)| match parse_entity_file(&file.path) {
                    Some(entries) => Some(((*entity_path).clone(), entries, *is_augmenting)),
                    None => None,
                },
            )
            .collect();

        debug!(parsed = parsed_results.len(), "Finished parallel parsing");

        // Insert into database sequentially (to maintain augmentation order)
        // Group by entity path to ensure base files are processed before extensions
        let mut by_entity: HashMap<EntityPath, Vec<(Vec<Entry>, bool)>> = HashMap::new();
        for (entity_path, entries, is_augmenting) in parsed_results {
            by_entity
                .entry(entity_path)
                .or_default()
                .push((entries, is_augmenting));
        }

        let mut loaded_count = 0;
        for (entity_path, mut entries_list) in by_entity {
            // Sort so non-augmenting (base) comes before augmenting (extensions)
            entries_list.sort_by_key(|(_, is_aug)| *is_aug);

            for (entries, is_augmenting) in entries_list {
                for entry in entries {
                    self.process_entry(&entity_path, entry, is_augmenting)?;
                }
                loaded_count += 1;
            }
        }

        info!(
            loaded = loaded_count,
            skipped = skipped_count,
            "Finished loading native files"
        );

        Ok(())
    }

    /// Process a single entry, handling augmentation.
    fn process_entry(
        &mut self,
        entity_path: &EntityPath,
        entry: Entry,
        is_augmenting: bool,
    ) -> Result<()> {
        match entry {
            Entry::Os(os) => {
                self.validate_entity_id(entity_path, os.id.as_str());
                if is_augmenting {
                    self.db.augment_os(os);
                } else {
                    self.db.add_os(os);
                }
            }
            Entry::Platform(platform) => {
                self.validate_entity_id(entity_path, platform.id.as_str());
                if is_augmenting {
                    self.db.augment_platform(platform);
                } else {
                    self.db.add_platform(platform);
                }
            }
            Entry::Device(device) => {
                self.validate_entity_id(entity_path, device.id.as_str());
                // Device already has merge logic in add_device
                self.db.add_device(device);
            }
            Entry::InstallScript(script) => {
                self.validate_entity_id(entity_path, script.id.as_str());
                if is_augmenting {
                    self.db.augment_install_script(script);
                } else {
                    self.db.add_install_script(script);
                }
            }
            Entry::Datamap(datamap) => {
                self.validate_entity_id(entity_path, datamap.id.as_str());
                if is_augmenting {
                    self.db.augment_datamap(datamap);
                } else {
                    self.db.add_datamap(datamap);
                }
            }
            Entry::Deployment(deployment) => {
                self.validate_entity_id(entity_path, deployment.id.as_str());
                if is_augmenting {
                    self.db.augment_deployment(deployment);
                } else {
                    self.db.add_deployment(deployment);
                }
            }
        }

        Ok(())
    }

    /// Validate that an entity's ID matches its expected path.
    fn validate_entity_id(&self, entity_path: &EntityPath, actual_id: &str) {
        let expected_id = entity_path.expected_id();

        // The actual ID should match the expected ID derived from path
        // However, there may be edge cases with URL encoding, etc.
        // For now, we warn but don't fail
        if actual_id != expected_id {
            trace!(
                expected = %expected_id,
                actual = %actual_id,
                "Entity ID does not match expected path-derived ID"
            );
        }
    }

    // ========================================================================
    // Three-Phase Loading
    // ========================================================================

    /// Load from all standard locations using three-phase algorithm.
    ///
    /// Phase 1: Gather native files (respecting priority and blackouts)
    /// Phase 2: Load external data (PCI/USB IDs)
    /// Phase 3: Load native XML files
    #[instrument(skip(self))]
    pub fn load_default(&mut self) -> Result<()> {
        info!("Loading database from default locations (three-phase)");

        // Phase 1: Gather native files
        info!("Phase 1: Gathering native files...");
        let gathered = self.gather_native_files()?;

        // Phase 2: Load external data (PCI/USB IDs)
        // Pass blackouts so we can filter them out
        info!("Phase 2: Loading external data (PCI/USB IDs)...");
        self.load_external_data(&gathered.blackouts)?;

        // Phase 3: Load native XML files
        info!("Phase 3: Loading native XML files...");
        self.load_native_files(&gathered)?;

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
                        let entity_id =
                            format!("http://pcisig.com/pci/{}/{}", vendor_id, device_id);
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

/// Parse an entity file and return entries, or None on error.
/// This is a standalone function for parallel processing with filter_map.
fn parse_entity_file(path: &Path) -> Option<Vec<Entry>> {
    let content = fs::read_to_string(path).ok()?;

    // Skip empty files
    if content.trim().is_empty() {
        return None;
    }

    let doc = roxmltree::Document::parse(&content).ok()?;
    let root = doc.root_element();

    if root.tag_name().name() != "libosinfo" {
        return None;
    }

    let libosinfo = Libosinfo::from_xml(&root).ok()?;
    if libosinfo.entries.is_empty() {
        return None;
    }

    Some(libosinfo.entries)
}

/// Bus type for device creation.
#[derive(Clone, Copy)]
enum HwBusType {
    Pci,
    Usb,
}

/// Parse a hwdata file (pci.ids or usb.ids) and return Device entities.
///
/// This is a standalone function for parallel processing. It:
/// 1. Reads the file content
/// 2. Parses device entries
/// 3. Filters out blacklisted entries
/// 4. Creates Device objects in parallel
fn parse_hwdata_file(
    path: &Path,
    bus_type: HwBusType,
    blackouts: &HashSet<String>,
) -> Option<Vec<osinfo_xml::device::Device>> {
    let content = fs::read_to_string(path).ok()?;

    // Parse device entries based on bus type
    let device_entries = match bus_type {
        HwBusType::Pci => parse_hwdata_pci(&content),
        HwBusType::Usb => parse_hwdata_usb(&content),
    };

    // Filter out blacklisted entries and create devices in parallel
    let devices: Vec<_> = device_entries
        .into_par_iter()
        .filter(|entry| !blackouts.contains(&entry.entity_id))
        .filter_map(|entry| create_hw_device(&entry, bus_type).ok())
        .collect();

    Some(devices)
}

/// Create a Device entity from hwdata information.
fn create_hw_device(
    entry: &HwDeviceEntry,
    bus_type: HwBusType,
) -> std::result::Result<osinfo_xml::device::Device, osinfo_xml::Error> {
    use osinfo_xml::ToXml;
    use osinfo_xml::device::Device;
    use osinfo_xml::device::bus_type::BusType;
    use osinfo_xml::device::bus_type::bus_type_choice::BusTypeChoice;
    use osinfo_xml::device::name::Name;
    use osinfo_xml::device::product::Product;
    use osinfo_xml::device::product_id::ProductId;
    use osinfo_xml::device::product_id::product_id_choice::ProductIdChoice;
    use osinfo_xml::device::vendor::Vendor;
    use osinfo_xml::device::vendor_id::VendorId;

    let name_elem = Name::builder().value(entry.device_name.trim())?.build()?;
    let vendor_elem = Vendor::builder()
        .value(entry.vendor_name.as_str())?
        .build()?;

    // Create vendor_id element
    let vendor_id_elem = VendorId::builder()
        .value(entry.vendor_id.as_str())?
        .build()?;

    // Create product element (same as device name from pci.ids/usb.ids)
    let product_elem = Product::builder()
        .value(entry.device_name.trim())?
        .build()?;

    // Create product_id element
    let product_id_elem = ProductId::builder()
        .product_id_choice(ProductIdChoice::Value(entry.product_id.clone()))?
        .build()?;

    // Create bus_type element
    let bus_type_choice = match bus_type {
        HwBusType::Pci => BusTypeChoice::Pci,
        HwBusType::Usb => BusTypeChoice::Usb,
    };
    let bus_type_elem = BusType::builder()
        .bus_type_choice(bus_type_choice)?
        .build()?;

    let mut device = Device::builder()
        .id(entry.entity_id.as_str())?
        // the schema should probably allow no-name, `osinfo-query device` doesn't have
        .name(name_elem)?
        .vendor(vendor_elem)?
        .vendor_id(Some(vendor_id_elem))?
        .product(Some(product_elem))?
        .product_id(Some(product_id_elem))?
        .bus_type(Some(bus_type_elem))?
        .build()?;

    device.names = vec![];
    Ok(device)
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
