//! Query types for media and tree identification.

use osinfo_xml::media::Media;
use osinfo_xml::os::Os;
use osinfo_xml::tree::Tree;
use std::sync::Arc;

/// Query parameters for media (ISO) identification.
#[derive(Debug, Clone, Default)]
pub struct MediaQuery {
    /// Volume ID to match (matched as substring against DB regex patterns)
    pub volume_id: Option<String>,
    /// Publisher ID to match
    pub publisher_id: Option<String>,
    /// Application ID to match
    pub application_id: Option<String>,
    /// System ID to match
    pub system_id: Option<String>,
    /// Volume size in bytes
    pub volume_size: Option<i64>,
}

impl MediaQuery {
    /// Create a new empty media query.
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the volume ID to match.
    pub fn with_volume_id(mut self, volume_id: impl Into<String>) -> Self {
        self.volume_id = Some(volume_id.into());
        self
    }

    /// Set the publisher ID to match.
    pub fn with_publisher_id(mut self, publisher_id: impl Into<String>) -> Self {
        self.publisher_id = Some(publisher_id.into());
        self
    }

    /// Set the application ID to match.
    pub fn with_application_id(mut self, application_id: impl Into<String>) -> Self {
        self.application_id = Some(application_id.into());
        self
    }

    /// Set the system ID to match.
    pub fn with_system_id(mut self, system_id: impl Into<String>) -> Self {
        self.system_id = Some(system_id.into());
        self
    }

    /// Set the volume size to match.
    pub fn with_volume_size(mut self, volume_size: i64) -> Self {
        self.volume_size = Some(volume_size);
        self
    }

    /// Check if this query matches the given media from the database.
    pub fn matches(&self, media: &Media) -> bool {
        // If no query parameters are set, don't match
        if self.volume_id.is_none()
            && self.publisher_id.is_none()
            && self.application_id.is_none()
            && self.system_id.is_none()
            && self.volume_size.is_none()
        {
            return false;
        }

        // Match against ISO metadata if present
        if let Some(ref iso) = media.iso {
            // Match volume_id - the database value is a regex pattern
            if let Some(ref query_vol_id) = self.volume_id {
                if let Some(ref db_vol_id) = iso.volume_id {
                    let pattern = format!("^{}$", db_vol_id.value.as_str());
                    if let Ok(re) = regex::Regex::new(&pattern) {
                        if !re.is_match(query_vol_id) {
                            return false;
                        }
                    } else {
                        // Fallback to substring match if regex fails
                        if !query_vol_id.contains(db_vol_id.value.as_str()) {
                            return false;
                        }
                    }
                }
            }

            // Match publisher_id
            if let Some(ref query_pub_id) = self.publisher_id {
                if let Some(ref db_pub_id) = iso.publisher_id {
                    let pattern = format!("^{}$", db_pub_id.value.as_str());
                    if let Ok(re) = regex::Regex::new(&pattern) {
                        if !re.is_match(query_pub_id) {
                            return false;
                        }
                    }
                }
            }

            // Match application_id
            if let Some(ref query_app_id) = self.application_id {
                if let Some(ref db_app_id) = iso.application_id {
                    let pattern = format!("^{}$", db_app_id.value.as_str());
                    if let Ok(re) = regex::Regex::new(&pattern) {
                        if !re.is_match(query_app_id) {
                            return false;
                        }
                    }
                }
            }

            // Match system_id
            if let Some(ref query_sys_id) = self.system_id {
                if let Some(ref db_sys_id) = iso.system_id {
                    let pattern = format!("^{}$", db_sys_id.value.as_str());
                    if let Ok(re) = regex::Regex::new(&pattern) {
                        if !re.is_match(query_sys_id) {
                            return false;
                        }
                    }
                }
            }

            // Match volume_size (exact match)
            if let Some(query_size) = self.volume_size {
                if let Some(ref db_size) = iso.volume_size {
                    if let Ok(db_size_val) = db_size.value.as_str().parse::<i64>() {
                        if query_size != db_size_val {
                            return false;
                        }
                    }
                }
            }
        }

        true
    }
}

/// Result of media identification.
#[derive(Debug, Clone)]
pub struct MediaMatch {
    /// The matched operating system
    pub os: Arc<Os>,
    /// The matched media definition
    pub media: Media,
}

/// Query parameters for installation tree identification.
#[derive(Debug, Clone, Default)]
pub struct TreeQuery {
    /// Family from .treeinfo
    pub treeinfo_family: Option<String>,
    /// Variant from .treeinfo
    pub treeinfo_variant: Option<String>,
    /// Version from .treeinfo
    pub treeinfo_version: Option<String>,
    /// Architecture from .treeinfo
    pub treeinfo_arch: Option<String>,
}

impl TreeQuery {
    /// Create a new empty tree query.
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the treeinfo family to match.
    pub fn with_family(mut self, family: impl Into<String>) -> Self {
        self.treeinfo_family = Some(family.into());
        self
    }

    /// Set the treeinfo variant to match.
    pub fn with_variant(mut self, variant: impl Into<String>) -> Self {
        self.treeinfo_variant = Some(variant.into());
        self
    }

    /// Set the treeinfo version to match.
    pub fn with_version(mut self, version: impl Into<String>) -> Self {
        self.treeinfo_version = Some(version.into());
        self
    }

    /// Set the treeinfo architecture to match.
    pub fn with_arch(mut self, arch: impl Into<String>) -> Self {
        self.treeinfo_arch = Some(arch.into());
        self
    }

    /// Check if this query matches the given tree from the database.
    pub fn matches(&self, tree: &Tree) -> bool {
        // If no query parameters are set, don't match
        if self.treeinfo_family.is_none()
            && self.treeinfo_variant.is_none()
            && self.treeinfo_version.is_none()
            && self.treeinfo_arch.is_none()
        {
            return false;
        }

        if let Some(ref treeinfo) = tree.treeinfo {
            // Match family
            if let Some(ref query_family) = self.treeinfo_family {
                if let Some(ref db_family) = treeinfo.family {
                    let pattern = format!("^{}$", db_family.value.as_str());
                    if let Ok(re) = regex::Regex::new(&pattern) {
                        if !re.is_match(query_family) {
                            return false;
                        }
                    }
                }
            }

            // Match variant
            if let Some(ref query_variant) = self.treeinfo_variant {
                if let Some(ref db_variant) = treeinfo.variant {
                    let pattern = format!("^{}$", db_variant.value.as_str());
                    if let Ok(re) = regex::Regex::new(&pattern) {
                        if !re.is_match(query_variant) {
                            return false;
                        }
                    }
                }
            }

            // Match version
            if let Some(ref query_version) = self.treeinfo_version {
                if let Some(ref db_version) = treeinfo.version {
                    let pattern = format!("^{}$", db_version.value.as_str());
                    if let Ok(re) = regex::Regex::new(&pattern) {
                        if !re.is_match(query_version) {
                            return false;
                        }
                    }
                }
            }

            // Match arch
            if let Some(ref query_arch) = self.treeinfo_arch {
                if let Some(ref db_arch) = treeinfo.arch {
                    let pattern = format!("^{}$", db_arch.value.as_str());
                    if let Ok(re) = regex::Regex::new(&pattern) {
                        if !re.is_match(query_arch) {
                            return false;
                        }
                    }
                }
            }
        }

        true
    }
}

/// Result of tree identification.
#[derive(Debug, Clone)]
pub struct TreeMatch {
    /// The matched operating system
    pub os: Arc<Os>,
    /// The matched tree definition
    pub tree: Tree,
}
