#[cfg(target_os = "linux")]
pub fn get_runtime_dir() -> String {
    std::env::var("XDG_RUNTIME_DIR").expect("Runtime dir not set")
}

#[cfg(target_os = "macos")]
pub fn get_runtime_dir() -> String {
    runtime_dir_or_tmp(std::env::var("XDG_RUNTIME_DIR").ok())
}

#[cfg(target_os = "macos")]
fn runtime_dir_or_tmp(runtime_dir: Option<String>) -> String {
    runtime_dir.filter(|dir| !dir.is_empty()).unwrap_or_else(|| "/tmp/".to_string())
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::runtime_dir_or_tmp;

    #[test]
    fn macos_runtime_dir_honours_xdg_runtime_dir() {
        assert_eq!(runtime_dir_or_tmp(Some("/tmp/macxus-1".into())), "/tmp/macxus-1");
        assert_eq!(runtime_dir_or_tmp(Some(String::new())), "/tmp/");
        assert_eq!(runtime_dir_or_tmp(None), "/tmp/");
    }
}
