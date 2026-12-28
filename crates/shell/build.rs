//! Gives the program its icon, its manifest and what Explorer says about it.
fn main() {
    println!("cargo:rerun-if-changed=res");
    let mut r = winresource::WindowsResource::new();
    r.set_icon("res/silk.ico")
        .set_manifest_file("res/silk.manifest")
        .set("ProductName", "Silk Taskbar")
        .set("FileDescription", "Silk Taskbar")
        .set("CompanyName", "Silk Taskbar contributors")
        .set("OriginalFilename", "silk-taskbar.exe")
        .set("InternalName", "silk-taskbar")
        .set("LegalCopyright", "Silk Taskbar contributors, GPL-3.0; based on Smooth by Smooth contributors");
    if let Err(e) = r.compile() {
        // The program works without it, for those who build without the resource compiler.
        println!("cargo:warning=no icon: {e}");
    }
}
