use std::path::Path;
fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        println!("cargo:rerun-if-changed=src/ui/macos.m");
        println!("cargo:rerun-if-changed=src/ui/native_dialog/macos.m");
        let mut appkit = cc::Build::new();
        appkit
            .file("src/ui/macos.m")
            .file("src/ui/native_dialog/macos.m")
            .flag("-fobjc-arc")
            .flag("-fblocks")
            .compile("nsh_appkit");
        println!("cargo:rustc-link-lib=framework=AppKit");
        // Rust 最终链接时使用 -nodefaultlibs，需显式提供 @available 的版本检查。
        // 跟随编译 AppKit 的 Clang 查找运行库，只在最终链接时提取所需对象。
        let output = appkit
            .get_compiler()
            .to_command()
            .arg("--print-file-name=libclang_rt.osx.a")
            .output()
            .expect("无法查询 Clang 的 macOS 运行库");
        let path = String::from_utf8(output.stdout).expect("Clang 运行库路径无效");
        let runtime = Path::new(path.trim());
        assert!(
            output.status.success() && runtime.is_file(),
            "未找到 Clang 的 macOS 运行库 libclang_rt.osx.a，请检查 Xcode 工具链"
        );
        println!(
            "cargo:rustc-link-search=native={}",
            runtime.parent().unwrap().display()
        );
        println!("cargo:rustc-link-lib=static:-bundle=clang_rt.osx");
        return;
    }
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("ios") {
        return;
    }
    let root = Path::new(file!()).parent().unwrap();
    println!("cargo:rerun-if-changed=src/ui/native_select/Select.h");
    println!("cargo:rerun-if-changed=src/ui/native_sheet.h");
    println!("cargo:rerun-if-changed=src/ui/nav_header.h");
    for (name, path) in [
        ("nsh_toast", "src/ui/toast/swipe.m"),
        ("nsh_banner", "src/ui/native_toast/Banner.m"),
        ("nsh_nav_header", "src/ui/nav_header.m"),
        ("nsh_sheet", "src/ui/native_sheet.m"),
        ("nsh_table", "src/ui/native_list/table.m"),
        ("nsh_basic", "src/ui/native_list/basic.m"),
        ("nsh_select", "src/ui/native_select/Select.m"),
        ("nsh_tab_bar", "src/ui/tab_bar_ios.m"),
        ("nsh_launch", "src/theme/launch.m"),
    ] {
        let source = root.join(path);
        println!("cargo:rerun-if-changed={}", source.display());
        if source.exists() {
            cc::Build::new()
                .file(source)
                .flag("-fobjc-arc")
                .compile(name);
        }
    }
    println!("cargo:rustc-link-lib=framework=UIKit");
}
