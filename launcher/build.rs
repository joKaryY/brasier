// Icône du launcher (Windows uniquement).
fn main() {
    println!("cargo:rerun-if-changed=launcher.rc");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let _ = embed_resource::compile("launcher.rc", embed_resource::NONE);
    }
}
