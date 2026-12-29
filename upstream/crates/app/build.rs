const MANIFEST: &str = r#"<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
<compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1"><application>
<supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/>
</application></compatibility>
<trustInfo xmlns="urn:schemas-microsoft-com:asm.v3"><security><requestedPrivileges>
<requestedExecutionLevel level="asInvoker" uiAccess="false"/>
</requestedPrivileges></security></trustInfo>
</assembly>"#;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../../assets/pitterpat.ico");
    let target = |key: &str| std::env::var(key).unwrap_or_default();
    if target("CARGO_CFG_TARGET_OS") != "windows" {
        return;
    }
    let mut details = winresource::WindowsResource::new();
    details
        .set_icon("../../assets/pitterpat.ico")
        .set_manifest(MANIFEST)
        .set("ProductName", "Pitterpat")
        .set("FileDescription", "Pitterpat, a small animal that follows your cursor")
        .set("CompanyName", "Pitterpat, open source")
        .set("InternalName", "pitterpat")
        .set("OriginalFilename", "pitterpat.exe")
        .set("LegalCopyright", "Free software under the GNU GPL, version 3")
        .set("Comments", "https://github.com/RephlexZero/pitterpat");
    let done = details.compile();
    if target("CARGO_CFG_TARGET_ENV") == "msvc" {
        done.expect("the program's name, version and icon");
    }
}
