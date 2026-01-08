//! Database storage for osinfo entities.

use std::collections::HashMap;
use std::sync::Arc;

use osinfo_xml::bool::Bool;
use osinfo_xml::datamap::Datamap;
use osinfo_xml::deployment::Deployment;
use osinfo_xml::device::Device;
use osinfo_xml::install_script::InstallScript;
use osinfo_xml::media::Media;
use osinfo_xml::os::Os;
use osinfo_xml::platform::Platform;

use crate::query::{MediaMatch, MediaQuery, TreeMatch, TreeQuery};

/// Statistics about the database contents.
#[derive(Debug, Clone)]
pub struct DatabaseStats {
    /// Number of operating systems
    pub os_count: usize,
    /// Number of platforms
    pub platform_count: usize,
    /// Number of devices
    pub device_count: usize,
    /// Number of install scripts
    pub install_script_count: usize,
    /// Number of datamaps
    pub datamap_count: usize,
    /// Number of deployments
    pub deployment_count: usize,
}

/// The main database containing all osinfo entities.
///
/// Uses `Arc<T>` for efficient cloning and sharing of entities.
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
    /// Create a new empty database.
    pub fn new() -> Self {
        Self::default()
    }

    // === OS operations ===

    /// Get an OS by its full ID (e.g., "http://fedoraproject.org/fedora/40").
    pub fn get_os(&self, id: &str) -> Option<Arc<Os>> {
        self.oses.get(id).cloned()
    }

    /// Get an OS by its short ID (e.g., "fedora40").
    pub fn get_os_by_short_id(&self, short_id: &str) -> Option<Arc<Os>> {
        self.oses
            .values()
            .find(|os| os.short_ids.iter().any(|s| s.value.as_str() == short_id))
            .cloned()
    }

    /// Iterate over all operating systems.
    pub fn all_oses(&self) -> impl Iterator<Item = Arc<Os>> + '_ {
        self.oses.values().cloned()
    }

    /// Find OSes matching a predicate.
    pub fn find_os<F>(&self, predicate: F) -> Vec<Arc<Os>>
    where
        F: Fn(&Os) -> bool,
    {
        self.oses
            .values()
            .filter(|os| predicate(os))
            .cloned()
            .collect()
    }

    /// Get the number of operating systems in the database.
    pub fn os_count(&self) -> usize {
        self.oses.len()
    }

    // === Platform operations ===

    /// Get a platform by its full ID.
    pub fn get_platform(&self, id: &str) -> Option<Arc<Platform>> {
        self.platforms.get(id).cloned()
    }

    /// Get a platform by its short ID.
    pub fn get_platform_by_short_id(&self, short_id: &str) -> Option<Arc<Platform>> {
        self.platforms
            .values()
            .find(|p| p.short_ids.iter().any(|s| s.value.as_str() == short_id))
            .cloned()
    }

    /// Iterate over all platforms.
    pub fn all_platforms(&self) -> impl Iterator<Item = Arc<Platform>> + '_ {
        self.platforms.values().cloned()
    }

    /// Find platforms matching a predicate.
    pub fn find_platform<F>(&self, predicate: F) -> Vec<Arc<Platform>>
    where
        F: Fn(&Platform) -> bool,
    {
        self.platforms
            .values()
            .filter(|p| predicate(p))
            .cloned()
            .collect()
    }

    /// Get the number of platforms in the database.
    pub fn platform_count(&self) -> usize {
        self.platforms.len()
    }

    // === Device operations ===

    /// Get a device by its full ID.
    pub fn get_device(&self, id: &str) -> Option<Arc<Device>> {
        self.devices.get(id).cloned()
    }

    /// Iterate over all devices.
    pub fn all_devices(&self) -> impl Iterator<Item = Arc<Device>> + '_ {
        self.devices.values().cloned()
    }

    /// Find devices matching a predicate.
    pub fn find_device<F>(&self, predicate: F) -> Vec<Arc<Device>>
    where
        F: Fn(&Device) -> bool,
    {
        self.devices
            .values()
            .filter(|d| predicate(d))
            .cloned()
            .collect()
    }

    /// Get the number of devices in the database.
    pub fn device_count(&self) -> usize {
        self.devices.len()
    }

    // === Install script operations ===

    /// Get an install script by its full ID.
    pub fn get_install_script(&self, id: &str) -> Option<Arc<InstallScript>> {
        self.install_scripts.get(id).cloned()
    }

    /// Iterate over all install scripts.
    pub fn all_install_scripts(&self) -> impl Iterator<Item = Arc<InstallScript>> + '_ {
        self.install_scripts.values().cloned()
    }

    /// Get the number of install scripts in the database.
    pub fn install_script_count(&self) -> usize {
        self.install_scripts.len()
    }

    // === Datamap operations ===

    /// Get a datamap by its full ID.
    pub fn get_datamap(&self, id: &str) -> Option<Arc<Datamap>> {
        self.datamaps.get(id).cloned()
    }

    /// Iterate over all datamaps.
    pub fn all_datamaps(&self) -> impl Iterator<Item = Arc<Datamap>> + '_ {
        self.datamaps.values().cloned()
    }

    /// Get the number of datamaps in the database.
    pub fn datamap_count(&self) -> usize {
        self.datamaps.len()
    }

    // === Deployment operations ===

    /// Get a deployment by its full ID.
    pub fn get_deployment(&self, id: &str) -> Option<Arc<Deployment>> {
        self.deployments.get(id).cloned()
    }

    /// Iterate over all deployments.
    pub fn all_deployments(&self) -> impl Iterator<Item = Arc<Deployment>> + '_ {
        self.deployments.values().cloned()
    }

    /// Find deployment for a specific OS on a specific platform.
    pub fn find_deployment(&self, os_id: &str, platform_id: &str) -> Option<Arc<Deployment>> {
        self.deployments
            .values()
            .find(|d| d.os.id.as_str() == os_id && d.platform.id.as_str() == platform_id)
            .cloned()
    }

    /// Get the number of deployments in the database.
    pub fn deployment_count(&self) -> usize {
        self.deployments.len()
    }

    // === Media identification ===

    /// Identify an OS from ISO media properties.
    ///
    /// Returns all matching OS/media pairs. The query fields are matched
    /// against database regex patterns.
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

    /// Identify an OS from installation tree properties.
    ///
    /// Returns all matching OS/tree pairs. The query fields are matched
    /// against database regex patterns.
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

    /// Add an OS to the database.
    ///
    /// Normalizes media entries by applying default values for boolean properties
    /// to match C libosinfo behavior.
    pub(crate) fn add_os(&mut self, mut os: Os) {
        // Normalize media entries with default boolean values
        for media in &mut os.media {
            normalize_media(media);
        }
        self.oses.insert(os.id.as_str().to_string(), Arc::new(os));
    }

    /// Add a platform to the database.
    pub(crate) fn add_platform(&mut self, platform: Platform) {
        self.platforms
            .insert(platform.id.as_str().to_string(), Arc::new(platform));
    }

    /// Add a device to the database.
    ///
    /// If a device with the same ID already exists, the new device's information
    /// is merged with the existing one. This allows XML files to augment device
    /// entries from pci.ids/usb.ids with additional metadata like class, subsystem, etc.
    /// while preserving vendor/product information from the hardware IDs database.
    pub(crate) fn add_device(&mut self, device: Device) {
        use std::collections::hash_map::Entry;

        match self.devices.entry(device.id.as_str().to_string()) {
            Entry::Occupied(mut entry) => {
                // Merge the new device info with the existing one
                let existing = entry.get();
                let merged = merge_devices(existing, &device);
                entry.insert(Arc::new(merged));
            }
            Entry::Vacant(entry) => {
                entry.insert(Arc::new(device));
            }
        }
    }

    /// Add an install script to the database.
    pub(crate) fn add_install_script(&mut self, script: InstallScript) {
        self.install_scripts
            .insert(script.id.as_str().to_string(), Arc::new(script));
    }

    /// Add a datamap to the database.
    pub(crate) fn add_datamap(&mut self, datamap: Datamap) {
        self.datamaps
            .insert(datamap.id.as_str().to_string(), Arc::new(datamap));
    }

    /// Add a deployment to the database.
    pub(crate) fn add_deployment(&mut self, deployment: Deployment) {
        self.deployments
            .insert(deployment.id.as_str().to_string(), Arc::new(deployment));
    }

    /// Check if a device ID exists in the database.
    pub(crate) fn has_device(&self, id: &str) -> bool {
        self.devices.contains_key(id)
    }

    // === Statistics ===

    /// Get statistics about the database contents.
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

/// Merge two device entries, preferring non-empty values.
///
/// This function combines device information from two sources:
/// - `existing`: typically from pci.ids/usb.ids with vendor/product info
/// - `new`: typically from XML files with class, subsystem, and other metadata
///
/// For each field, the non-empty/Some value is preferred, with `new` taking
/// precedence when both have values.
fn merge_devices(existing: &Device, new: &Device) -> Device {
    Device {
        id: existing.id.clone(),
        // Prefer existing names if new has none, otherwise use new (XML names are often localized)
        names: if new.names.is_empty() {
            existing.names.clone()
        } else {
            new.names.clone()
        },
        // Use new bus_type if present, otherwise keep existing
        bus_type: new.bus_type.clone().or_else(|| existing.bus_type.clone()),
        // Use new class if present, otherwise keep existing
        class: new.class.clone().or_else(|| existing.class.clone()),
        // Prefer existing vendors (from pci.ids) if new has none
        vendors: if new.vendors.is_empty() {
            existing.vendors.clone()
        } else if existing.vendors.is_empty() {
            new.vendors.clone()
        } else {
            // Keep existing vendor info from pci.ids
            existing.vendors.clone()
        },
        // Prefer existing vendor_id (from pci.ids)
        vendor_id: existing.vendor_id.clone().or_else(|| new.vendor_id.clone()),
        // Prefer existing product (from pci.ids)
        product: existing.product.clone().or_else(|| new.product.clone()),
        // Prefer existing product_id (from pci.ids)
        product_id: existing.product_id.clone().or_else(|| new.product_id.clone()),
        // Use new subsystem if present, otherwise keep existing
        subsystem: new.subsystem.clone().or_else(|| existing.subsystem.clone()),
    }
}

/// Normalize media entry by applying default values for boolean properties.
///
/// This matches C libosinfo behavior where:
/// - `installer` defaults to `true`
/// - `live` defaults to `false`
/// - `installer_script` defaults to `true`
/// - `eject_after_install` defaults to `true`
fn normalize_media(media: &mut Media) {
    // installer defaults to true
    if media.installer_attr.is_none() {
        media.installer_attr = "true".parse::<Bool>().ok();
    }

    // live defaults to false
    if media.live.is_none() {
        media.live = "false".parse::<Bool>().ok();
    }

    // installer_script defaults to true
    if media.installer_script.is_none() {
        media.installer_script = "true".parse::<Bool>().ok();
    }

    // eject_after_install defaults to true
    if media.eject_after_install.is_none() {
        media.eject_after_install = "true".parse::<Bool>().ok();
    }
}
