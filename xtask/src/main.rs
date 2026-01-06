use std::{env, fs, path::PathBuf};

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    match args.first().map(String::as_str) {
        Some("update-rng") => update_rng(),
        Some(cmd) => {
            eprintln!("Unknown command: {cmd}");
            eprintln!("Available commands: update-rng");
            std::process::exit(1);
        }
        None => {
            eprintln!("Usage: cargo xtask <command>");
            eprintln!("Available commands: update-rng");
            std::process::exit(1);
        }
    }
}

fn project_root() -> PathBuf {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    PathBuf::from(manifest_dir).parent().unwrap().to_path_buf()
}

fn update_rng() {
    const URL: &str =
        "https://gitlab.com/libosinfo/osinfo-db/-/raw/main/data/schema/osinfo.rng.in";

    println!("Downloading {URL}...");

    let body = ureq::get(URL).call().expect("Failed to fetch osinfo.rng.in");
    let content = body
        .into_body()
        .read_to_string()
        .expect("Failed to read response body");

    let dest = project_root().join("data/osinfo.rng.in");
    fs::write(&dest, content).expect("Failed to write osinfo.rng.in");

    println!("Saved to {}", dest.display());
}
