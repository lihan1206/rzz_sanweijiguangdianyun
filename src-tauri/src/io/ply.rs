use crate::cloud::{Point3D, PointCloud};
use byteorder::{BigEndian, ByteOrder, LittleEndian};
use std::fs::File;
use std::io::{BufRead, BufReader, Read, Write};

pub fn load_ply(path: &str) -> Result<PointCloud, String> {
    let file = File::open(path).map_err(|e| format!("打开文件失败: {}", e))?;
    let mut reader = BufReader::new(file);

    let mut line = String::new();
    reader.read_line(&mut line).map_err(|e| format!("读取失败: {}", e))?;
    if !line.trim().eq_ignore_ascii_case("ply") {
        return Err("不是有效的PLY文件".to_string());
    }

    let mut format = String::new();
    let mut vertex_count = 0usize;
    let mut properties: Vec<String> = Vec::new();
    let mut in_header = true;

    while in_header {
        line.clear();
        reader.read_line(&mut line).map_err(|e| format!("读取失败: {}", e))?;
        let trimmed = line.trim();

        if trimmed.starts_with("format") {
            let parts: Vec<&str> = trimmed.split_whitespace().collect();
            if parts.len() >= 2 {
                format = parts[1].to_lowercase();
            }
        } else if trimmed.starts_with("element vertex") {
            let parts: Vec<&str> = trimmed.split_whitespace().collect();
            if parts.len() >= 3 {
                vertex_count = parts[2].parse::<usize>().map_err(|e| format!("解析顶点数失败: {}", e))?;
            }
        } else if trimmed.starts_with("property") {
            let parts: Vec<&str> = trimmed.split_whitespace().collect();
            if parts.len() >= 3 {
                properties.push(parts[2].to_lowercase());
            }
        } else if trimmed == "end_header" {
            in_header = false;
        }
    }

    let x_idx = properties.iter().position(|p| p == "x").unwrap_or(0);
    let y_idx = properties.iter().position(|p| p == "y").unwrap_or(1);
    let z_idx = properties.iter().position(|p| p == "z").unwrap_or(2);
    let r_idx = properties.iter().position(|p| p == "red" || p == "r");
    let g_idx = properties.iter().position(|p| p == "green" || p == "g");
    let b_idx = properties.iter().position(|p| p == "blue" || p == "b");

    let file_name = std::path::Path::new(path)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("unknown")
        .to_string();

    let mut cloud = PointCloud::new(&file_name);
    cloud.points.reserve(vertex_count);

    match format.as_str() {
        "ascii" => {
            for _ in 0..vertex_count {
                line.clear();
                if reader.read_line(&mut line).is_err() {
                    break;
                }
                let values: Vec<&str> = line.split_whitespace().collect();
                if values.len() < 3 {
                    continue;
                }

                let x = values.get(x_idx).and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0);
                let y = values.get(y_idx).and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0);
                let z = values.get(z_idx).and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0);

                let mut point = Point3D::new(x, y, z);

                if let (Some(ri), Some(gi), Some(bi)) = (r_idx, g_idx, b_idx) {
                    let r = values.get(ri).and_then(|v| v.parse::<u8>().ok());
                    let g = values.get(gi).and_then(|v| v.parse::<u8>().ok());
                    let b = values.get(bi).and_then(|v| v.parse::<u8>().ok());
                    if let (Some(rv), Some(gv), Some(bv)) = (r, g, b) {
                        point = point.with_color(rv, gv, bv);
                    }
                }

                cloud.points.push(point);
            }
        }
        "binary_little_endian" | "binary_big_endian" => {
            let is_le = format == "binary_little_endian";
            let mut remaining = Vec::new();
            reader.read_to_end(&mut remaining).map_err(|e| format!("读取二进制数据失败: {}", e))?;

            let prop_count = properties.len();
            let mut prop_sizes: Vec<usize> = Vec::with_capacity(prop_count);
            for (i, _prop) in properties.iter().enumerate() {
                prop_sizes.push(guess_prop_size(i, &properties));
            }
            let row_size: usize = prop_sizes.iter().sum();

            let mut offset = 0usize;
            for _ in 0..vertex_count {
                if offset + row_size > remaining.len() {
                    break;
                }

                let mut values: Vec<f64> = Vec::with_capacity(prop_count);
                let mut cur = offset;
                for (i, _prop) in properties.iter().enumerate() {
                    let sz = prop_sizes[i];
                    let v = if sz == 4 {
                        let bytes: [u8; 4] = remaining[cur..cur + 4].try_into().unwrap_or([0; 4]);
                        if is_le {
                            LittleEndian::read_f32(&bytes) as f64
                        } else {
                            BigEndian::read_f32(&bytes) as f64
                        }
                    } else if sz == 8 {
                        let bytes: [u8; 8] = remaining[cur..cur + 8].try_into().unwrap_or([0; 8]);
                        if is_le {
                            LittleEndian::read_f64(&bytes)
                        } else {
                            BigEndian::read_f64(&bytes)
                        }
                    } else if sz == 1 {
                        remaining[cur] as f64
                    } else {
                        let bytes: [u8; 4] = remaining[cur..cur + 4].try_into().unwrap_or([0; 4]);
                        if is_le {
                            LittleEndian::read_u32(&bytes) as f64
                        } else {
                            BigEndian::read_u32(&bytes) as f64
                        }
                    };
                    values.push(v);
                    cur += sz;
                }

                let x = values.get(x_idx).copied().unwrap_or(0.0);
                let y = values.get(y_idx).copied().unwrap_or(0.0);
                let z = values.get(z_idx).copied().unwrap_or(0.0);
                let mut point = Point3D::new(x, y, z);

                if let (Some(ri), Some(gi), Some(bi)) = (r_idx, g_idx, b_idx) {
                    let rv = values.get(ri).map(|v| *v as u8);
                    let gv = values.get(gi).map(|v| *v as u8);
                    let bv = values.get(bi).map(|v| *v as u8);
                    if let (Some(rv), Some(gv), Some(bv)) = (rv, gv, bv) {
                        point = point.with_color(rv, gv, bv);
                    }
                }

                cloud.points.push(point);
                offset += row_size;
            }
        }
        _ => return Err(format!("不支持的PLY格式: {}", format)),
    }

    Ok(cloud)
}

fn guess_prop_size(idx: usize, properties: &[String]) -> usize {
    let name = properties.get(idx).map(|s| s.as_str()).unwrap_or("");
    match name {
        "x" | "y" | "z" | "nx" | "ny" | "nz" => 4,
        "red" | "green" | "blue" | "r" | "g" | "b" | "alpha" => 1,
        _ => 4,
    }
}

pub fn save_ply(cloud: &PointCloud, path: &str) -> Result<(), String> {
    let mut file = File::create(path).map_err(|e| format!("创建文件失败: {}", e))?;
    let has_color = cloud.points.iter().any(|p| p.r.is_some());

    let w = |f: &mut File, s: &str| -> Result<(), String> {
        writeln!(f, "{}", s).map_err(|e| format!("写入失败: {}", e))
    };

    w(&mut file, "ply")?;
    w(&mut file, "format ascii 1.0")?;
    w(&mut file, &format!("element vertex {}", cloud.points.len()))?;
    w(&mut file, "property float x")?;
    w(&mut file, "property float y")?;
    w(&mut file, "property float z")?;
    if has_color {
        w(&mut file, "property uchar red")?;
        w(&mut file, "property uchar green")?;
        w(&mut file, "property uchar blue")?;
    }
    w(&mut file, "end_header")?;

    for p in &cloud.points {
        if has_color {
            let r = p.r.unwrap_or(255);
            let g = p.g.unwrap_or(255);
            let b = p.b.unwrap_or(255);
            w(&mut file, &format!("{} {} {} {} {} {}", p.x, p.y, p.z, r, g, b))?;
        } else {
            w(&mut file, &format!("{} {} {}", p.x, p.y, p.z))?;
        }
    }

    Ok(())
}
