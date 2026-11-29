fn main() {
    println!("cargo:rerun-if-changed=../../assets/quickshot.ico");
    if std::env::var_os("CARGO_CFG_WINDOWS").is_some() {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../../assets/quickshot.ico");
        let _ = res.compile();
    }
}
