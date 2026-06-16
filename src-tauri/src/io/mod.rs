pub mod las;
pub mod ply;
pub mod txt;

use crate::cloud::PointCloud;
use std::path::Path;

pub fn load_file(path: &str) -> Result<PointCloud, String> {
    let ext = Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    match ext.as_str() {
        "ply" => ply::load_ply(path),
        "las" => las::load_las(path),
        "txt" | "xyz" | "pts" => txt::load_txt(path),
        _ => Err(format!("不支持的文件格式: {}", ext)),
    }
}

pub fn save_file(cloud: &PointCloud, path: &str) -> Result<(), String> {
    let ext = Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    match ext.as_str() {
        "ply" => ply::save_ply(cloud, path),
        "las" => las::save_las(cloud, path),
        "txt" | "xyz" | "pts" => txt::save_txt(cloud, path),
        _ => Err(format!("不支持的导出格式: {}", ext)),
    }
}
