fn main() {
    println!("cargo:rerun-if-changed=assets/TrueMouseScroll.ico");
    println!("cargo:rerun-if-changed=README.md");
    println!("cargo:rerun-if-changed=LICENSE");
    println!("cargo:rerun-if-changed=dist/TrueMouseScroll.exe");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/TrueMouseScroll.ico");
        res.set("ProductName", "True Mouse Scroll");
        res.set("FileDescription", "Stops a worn Windows mouse wheel from randomly scrolling the wrong way");
        res.set("CompanyName", "Rewdzi");
        res.set("LegalCopyright", "Copyright (c) 2026 Rewdzi");
        res.compile().expect("failed to compile Windows icon/version resource");
    }
}
