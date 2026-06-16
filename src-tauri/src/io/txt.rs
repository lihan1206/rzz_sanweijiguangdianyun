use crate::cloud::{Point3D, PointCloud};
use std::fs::File;
use std::io::{BufRead, BufReader, Write};

pub fn load_txt(path: &str) -> Result<PointCloud, String> {
    let file = File::open(path).map_err(|e| format!("打开文件失败: {}", e))?;
    let reader = BufReader::new(file);

    let file_name = std::path::Path::new(path)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("unknown")
        .to_string();

    let mut cloud = PointCloud::new(&file_name);

    for line in reader.lines() {
        let line = line.map_err(|e| format!("读取行失败: {}", e))?;
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with("//") {
            continue;
        }

        let parts: Vec<&str> = trimmed
            .split(|c: char| c.is_whitespace() || c == ',' || c == ';' || c == '\t')
            .filter(|s| !s.is_empty())
            .collect();

        if parts.len() < 3 {
            continue;
        }

        let x = parts[0].parse::<f64>().ok();
        let y = parts[1].parse::<f64>().ok();
        let z = parts[2].parse::<f64>().ok();

        let (x, y, z) = match (x, y, z) {
            (Some(a), Some(b), Some(c)) => (a, b, c),
            _ => continue,
        };

        let mut point = Point3D::new(x, y, z);

        if parts.len() >= 6 {
            let r = parts[3].parse::<f64>().ok().map(|v| v as u8);
            let g = parts[4].parse::<f64>().ok().map(|v| v as u8);
            let b = parts[5].parse::<f64>().ok().map(|v| v as u8);
            if let (Some(rv), Some(gv), Some(bv)) = (r, g, b) {
                point = point.with_color(rv, gv, bv);
            }
        }

        cloud.points.push(point);
    }

    if cloud.points.is_empty() {
        return Err("文件中未找到有效点数据".to_string());
    }

    Ok(cloud)
}

pub fn save_txt(cloud: &PointCloud, path: &str) -> Result<(), String> {
    let mut file = File::create(path).map_err(|e| format!("创建文件失败: {}", e))?;
    let has_color = cloud.points.iter().any(|p| p.r.is_some());

    let w = |f: &mut File, s: &str| -> Result<(), String> {
        writeln!(f, "{}", s).map_err(|e| format!("写入失败: {}", e))
    };

    for p in &cloud.points {
        if has_color {
            let r = p.r.unwrap_or(255);
            let g = p.g.unwrap_or(255);
            let b = p.b.unwrap_or(255);
            w(&mut file, &format!("{:.6} {:.6} {:.6} {} {} {}", p.x, p.y, p.z, r, g, b))?;
        } else {
            w(&mut file, &format!("{:.6} {:.6} {:.6}", p.x, p.y, p.z))?;
        }
    }

    Ok(())
}
