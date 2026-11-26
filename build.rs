fn main() {
    println!("cargo:rerun-if-changed=assets/taycam.res");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let root = std::env::var("CARGO_MANIFEST_DIR").unwrap();
        let resource = std::path::Path::new(&root).join("assets/taycam.res");
        println!("cargo:rustc-link-arg={}", resource.display());
    }
}
