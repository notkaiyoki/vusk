fn main() {
    // Embed the Windows icon into the executable.
    #[cfg(target_os = "windows")]
    {
        let mut res = winres::WindowsResource::new();
        res.set_icon("assets/vscode.ico");
        res.compile().expect("failed to embed icon");
    }
}
