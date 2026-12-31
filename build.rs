fn main() {
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set("ProductName", "agy-top")
            .set(
                "FileDescription",
                "agy-top Real-time (TUI) for Google Antigravity CLI",
            )
            .set("CompanyName", "Massbim Dev")
            .set("OriginalFilename", "agy-top.exe")
            .set("InternalName", "agy-top")
            .set("LegalCopyright", "Copyright (c) 2026 massbimdev");

        res.set_icon("assets/icon.ico");

        res.compile().expect("failed to compile Windows resources");
    }
}
