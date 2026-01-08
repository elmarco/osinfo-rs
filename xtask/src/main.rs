use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    match args.first().map(String::as_str) {
        Some("update-rng") => update_rng(),
        Some("generate") => generate(),
        Some(cmd) => {
            eprintln!("Unknown command: {cmd}");
            eprintln!("Available commands: update-rng, generate");
            std::process::exit(1);
        }
        None => {
            eprintln!("Usage: cargo xtask <command>");
            eprintln!("Available commands: update-rng, generate");
            std::process::exit(1);
        }
    }
}

fn project_root() -> PathBuf {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    PathBuf::from(manifest_dir).parent().unwrap().to_path_buf()
}

fn update_rng() {
    const URL: &str = "https://gitlab.com/libosinfo/osinfo-db/-/raw/main/data/schema/osinfo.rng.in";

    println!("Downloading {URL}...");

    let body = ureq::get(URL)
        .call()
        .expect("Failed to fetch osinfo.rng.in");
    let content = body
        .into_body()
        .read_to_string()
        .expect("Failed to read response body");

    let dest = project_root().join("data/osinfo.rng");
    fs::write(&dest, content).expect("Failed to write osinfo.rng");

    println!("Saved to {}", dest.display());
}

fn generate() {
    let root = project_root();
    let src_dir = root.join("osinfo-xml/src");

    if src_dir.exists() {
        println!("Removing {}...", src_dir.display());
        fs::remove_dir_all(&src_dir).expect("Failed to remove osinfo-xml/src");
    }

    println!("Running relaxng-gen...");
    let status = Command::new("relaxng-gen")
        .arg(root.join("data/osinfo.rng"))
        .arg(root.join("osinfo-xml"))
        .arg("--print-missing-doc")
        .status()
        .expect("Failed to run relaxng-gen");

    if !status.success() {
        std::process::exit(status.code().unwrap_or(1));
    }
}
