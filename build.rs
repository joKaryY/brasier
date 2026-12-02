// Icône et informations du fichier Brasier.exe (Windows uniquement).
fn main() {
    println!("cargo:rerun-if-changed=assets/logo/brasier.rc");
    println!("cargo:rerun-if-changed=assets/logo/brasier.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_resource::compile("assets/logo/brasier.rc", embed_resource::NONE);
    }
}
