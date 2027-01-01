//! Puts the icon and the name into the Windows program. Only Windows has the
//! tool for it, so a check of the Windows side on the Mac goes without.

fn main() {
    println!("cargo::rerun-if-changed=assets/icons/app-windows.ico");
    #[cfg(windows)]
    winresource::WindowsResource::new()
        .set_icon("assets/icons/app-windows.ico")
        .set("ProductName", "Kangaroo")
        .set("FileDescription", "Kangaroo")
        .compile()
        .expect("the icon can't be put into the program");
}
