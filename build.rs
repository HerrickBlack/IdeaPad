fn main() {
    #[cfg(target_os = "windows")]
    {
        let mut resource = winres::WindowsResource::new();
        resource.set_icon("icon.ico");
        resource.compile().expect("failed to embed icon.ico");
    }
}
