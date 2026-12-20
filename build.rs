fn main() {
    println!("cargo:rerun-if-changed=assets/cadence.ico");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut resource = winres::WindowsResource::new();
        resource.set_icon("assets/cadence.ico");
        resource
            .compile()
            .expect("failed to embed the Cadence Windows icon");
    }
}
