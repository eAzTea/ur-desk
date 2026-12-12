use std::path::Path;

fn main() {
    let brand_path = Path::new("../../brand.json");
    let brand: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(brand_path).expect("brand.json missing"))
            .expect("brand.json invalid");
    for (key, env) in [("name", "BRAND_NAME"), ("id", "BRAND_ID"), ("firewallRule", "BRAND_FIREWALL_RULE")] {
        let v = brand[key].as_str().unwrap_or_else(|| panic!("brand.json: missing {key}"));
        println!("cargo:rustc-env={env}={v}");
    }
    println!("cargo:rerun-if-changed=../../brand.json");

    // The mobile bundle is embedded in release builds; the folder must exist even before the first web build.
    let dist = Path::new("../../apps/mobile/dist");
    std::fs::create_dir_all(dist).ok();
    println!("cargo:rerun-if-changed=../../apps/mobile/dist");
}
