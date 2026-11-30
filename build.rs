fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    // Embeds the app icon in the Windows executable; GPUI uses it for the window too.
    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=packaging/icons/cube-solver.ico");
        winresource::WindowsResource::new()
            .set_icon("packaging/icons/cube-solver.ico")
            .compile()
            .expect("embed the Windows icon");
    }
}
