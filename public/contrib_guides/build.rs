use std::fmt::Write as _;
use std::fs;
use std::path::Path;

fn main() {
    if std::env::var_os("CARGO_FEATURE_NAPI").is_some() {
        napi_build::setup();
    }

    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR");
    let contents = Path::new(&manifest_dir).join("contents");
    println!("cargo:rerun-if-changed=contents");

    let mut names = fs::read_dir(&contents)
        .expect("read contents directory")
        .filter_map(|entry| entry.ok())
        .filter(|entry| {
            entry
                .path()
                .extension()
                .and_then(|extension| extension.to_str())
                == Some("md")
        })
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect::<Vec<_>>();
    names.sort();

    let mut source = String::from("pub static GUIDES: &[(&str, &str)] = &[\n");
    for name in &names {
        println!("cargo:rerun-if-changed=contents/{name}");
        let path = format!("\"/contents/{name}\"");
        writeln!(
            source,
            "    ({name:?}, include_str!(concat!(env!(\"CARGO_MANIFEST_DIR\"), {path}))),"
        )
        .expect("write generated guide source");
    }
    source.push_str("];\n");

    let out_dir = std::env::var("OUT_DIR").expect("OUT_DIR");
    fs::write(Path::new(&out_dir).join("guides.rs"), source).expect("write generated guide source");
}
