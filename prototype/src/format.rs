use std::path::Path;
pub fn label(p: &Path) -> String {
    p.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}
pub fn display(p: &Path) -> String {
    p.to_string_lossy().trim_start_matches(r"\\?\").to_owned()
}
pub fn size(n: u64) -> String {
    if n >= 1048576 {
        format!("{:.2} MB", n as f64 / 1048576.)
    } else {
        format!("{:.1} KB", n as f64 / 1024.)
    }
}
