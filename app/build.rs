fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        winresource::WindowsResource::new()
            .set_icon("../assets/icons/icon.ico")
            .set("ProductName", "Font Converter 3.0")
            .set("FileDescription", "Font Converter 3.0")
            .compile()
            .expect("Windows application icon");
    }
    println!("cargo:rerun-if-changed=../assets/icons/icon.ico");
}
