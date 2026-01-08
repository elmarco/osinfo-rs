//! Osinfo database library.
//!
//! This crate provides a database and loader for osinfo data, which contains
//! metadata about operating systems, virtualization platforms, devices,
//! installation scripts, and more.
//!
//! # Quick Start
//!
//! ```no_run
//! use osinfo::{load_default, MediaQuery};
//!
//! fn main() -> osinfo::Result<()> {
//!     // Load from all default locations
//!     let db = load_default()?;
//!
//!     // Get an OS by ID
//!     if let Some(os) = db.get_os("http://fedoraproject.org/fedora/40") {
//!         println!("Found: {:?}", os.names.first());
//!     }
//!
//!     // Get OS by short ID
//!     if let Some(os) = db.get_os_by_short_id("fedora40") {
//!         println!("Found by short-id: {:?}", os.names);
//!     }
//!
//!     // Identify an ISO by volume ID
//!     let query = MediaQuery::new()
//!         .with_volume_id("Fedora-WS-Live-40-1-14");
//!     let matches = db.identify_media(&query);
//!     for m in matches {
//!         println!("Matched OS: {:?}", m.os.names);
//!     }
//!
//!     Ok(())
//! }
//! ```

pub mod db;
pub mod error;
pub mod loader;
pub mod query;

// Re-export main types at crate root
pub use db::{Database, DatabaseStats};
pub use error::{Error, Result};
pub use loader::{Loader, LoaderConfig, load_default, load_path};
pub use query::{MediaMatch, MediaQuery, TreeMatch, TreeQuery};

// Re-export entity types from osinfo-xml for convenience
pub use osinfo_xml::{
    // Core types
    ConstrainedString,
    ToXml,
    // Entity types
    datamap::Datamap,
    deployment::Deployment,
    device::Device,
    // Supporting types
    driver::Driver,
    firmware::Firmware,
    image::Image,
    install_script::InstallScript,
    iso::Iso,
    media::Media,
    os::Os,
    platform::Platform,
    resources::Resources,
    tree::Tree,
    treeinfo::Treeinfo,
    variant::Variant,
};
