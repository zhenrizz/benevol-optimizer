fn main() {
    // BENEVOL_NO_ADMIN=1 gera um build de teste que abre sem pedir administrador.
    println!("cargo:rerun-if-env-changed=BENEVOL_NO_ADMIN");
    println!("cargo:rerun-if-changed=manifest.xml");
    let mut manifest = include_str!("manifest.xml").to_string();
    if std::env::var("BENEVOL_NO_ADMIN").is_ok() {
        manifest = manifest.replace("requireAdministrator", "asInvoker");
    }
    let windows = tauri_build::WindowsAttributes::new().app_manifest(manifest);
    tauri_build::try_build(tauri_build::Attributes::new().windows_attributes(windows))
        .expect("falha no tauri-build");
}
