fn main() {
    let icon = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../assets/taycam.res");
    println!("cargo:rerun-if-changed={}",icon.display());
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref()==Ok("msvc") {
        println!("cargo:rustc-link-arg-bin=TayCamViet={}",icon.display());
    }
}
