use crate::cloud::{Point3D, PointCloud};
use byteorder::{LittleEndian, ReadBytesExt, WriteBytesExt, ByteOrder};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};

pub fn load_las(path: &str) -> Result<PointCloud, String> {
    let mut file = File::open(path).map_err(|e| format!("打开文件失败: {}", e))?;
    let mut header_buf = [0u8; 227];
    file.read_exact(&mut header_buf).map_err(|e| format!("读取LAS头失败: {}", e))?;

    let mut cursor = std::io::Cursor::new(&header_buf);

    let mut magic = [0u8; 4];
    cursor.read_exact(&mut magic).map_err(|e| format!("读取失败: {}", e))?;
    if &magic != b"LASF" {
        return Err("不是有效的LAS文件".to_string());
    }

    cursor.set_position(94);
    let _version_major = cursor.read_u8().map_err(|e| format!("读取失败: {}", e))?;
    let _version_minor = cursor.read_u8().map_err(|e| format!("读取失败: {}", e))?;

    cursor.set_position(96);
    let mut _system_id = [0u8; 32];
    cursor.read_exact(&mut _system_id).ok();

    let mut _gen_software = [0u8; 32];
    cursor.read_exact(&mut _gen_software).ok();

    let _creation_day = cursor.read_u16::<LittleEndian>().ok();
    let _creation_year = cursor.read_u16::<LittleEndian>().ok();
    let _header_size = cursor.read_u16::<LittleEndian>().map_err(|e| format!("读取失败: {}", e))?;
    let offset_to_point_data = cursor.read_u32::<LittleEndian>().map_err(|e| format!("读取失败: {}", e))?;
    let _num_vlrs = cursor.read_u32::<LittleEndian>().map_err(|e| format!("读取失败: {}", e))?;

    let point_format = cursor.read_u8().map_err(|e| format!("读取失败: {}", e))?;
    let point_data_record_length = cursor.read_u16::<LittleEndian>().map_err(|e| format!("读取失败: {}", e))?;
    let num_points = cursor.read_u32::<LittleEndian>().map_err(|e| format!("读取失败: {}", e))?;

    cursor.set_position(131);
    let scale_x = cursor.read_f64::<LittleEndian>().map_err(|e| format!("读取失败: {}", e))?;
    let scale_y = cursor.read_f64::<LittleEndian>().map_err(|e| format!("读取失败: {}", e))?;
    let scale_z = cursor.read_f64::<LittleEndian>().map_err(|e| format!("读取失败: {}", e))?;
    let offset_x = cursor.read_f64::<LittleEndian>().map_err(|e| format!("读取失败: {}", e))?;
    let offset_y = cursor.read_f64::<LittleEndian>().map_err(|e| format!("读取失败: {}", e))?;
    let offset_z = cursor.read_f64::<LittleEndian>().map_err(|e| format!("读取失败: {}", e))?;

    let has_color = matches!(point_format, 2 | 3 | 5 | 7 | 8);

    file.seek(SeekFrom::Start(offset_to_point_data as u64))
        .map_err(|e| format!("定位数据失败: {}", e))?;

    let file_name = std::path::Path::new(path)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("unknown")
        .to_string();

    let mut cloud = PointCloud::new(&file_name);
    cloud.points.reserve(num_points as usize);

    for _ in 0..num_points {
        let mut record_buf = vec![0u8; point_data_record_length as usize];
        if file.read_exact(&mut record_buf).is_err() {
            break;
        }

        let mut rc = std::io::Cursor::new(&record_buf);
        let ix = rc.read_i32::<LittleEndian>().unwrap_or(0);
        let iy = rc.read_i32::<LittleEndian>().unwrap_or(0);
        let iz = rc.read_i32::<LittleEndian>().unwrap_or(0);

        let x = (ix as f64) * scale_x + offset_x;
        let y = (iy as f64) * scale_y + offset_y;
        let z = (iz as f64) * scale_z + offset_z;

        let mut point = Point3D::new(x, y, z);

        if has_color {
            let color_offset = match point_format {
                2 | 3 => 20,
                5 => 28,
                7 => 30,
                8 => 30,
                _ => 20,
            };
            if record_buf.len() > color_offset + 5 {
                let r = LittleEndian::read_u16(&record_buf[color_offset..color_offset + 2]);
                let g = LittleEndian::read_u16(&record_buf[color_offset + 2..color_offset + 4]);
                let b = LittleEndian::read_u16(&record_buf[color_offset + 4..color_offset + 6]);
                point = point.with_color(
                    (r >> 8) as u8,
                    (g >> 8) as u8,
                    (b >> 8) as u8,
                );
            }
        }

        cloud.points.push(point);
    }

    Ok(cloud)
}

pub fn save_las(cloud: &PointCloud, path: &str) -> Result<(), String> {
    let mut file = File::create(path).map_err(|e| format!("创建文件失败: {}", e))?;
    let has_color = cloud.points.iter().any(|p| p.r.is_some());

    let (min, max) = cloud.bounds();
    let scale = 0.001f64;

    let offset_x = min[0];
    let offset_y = min[1];
    let offset_z = min[2];

    let point_format: u8 = if has_color { 2 } else { 0 };
    let point_record_length: u16 = if has_color { 26 } else { 14 };
    let header_size: u16 = 227;
    let offset_to_point_data: u32 = header_size as u32;

    let mut header = Vec::with_capacity(227);
    header.extend_from_slice(b"LASF");
    header.extend_from_slice(&[0u8; 4]);
    header.extend_from_slice(&[0u8; 8]);
    header.extend_from_slice(&[1, 2]);
    header.extend_from_slice(&[0u8; 32]);
    header.extend_from_slice(&[0u8; 32]);
    header.extend_from_slice(&[0u8; 2]);
    header.extend_from_slice(&[0u8; 2]);
    header.extend_from_slice(&header_size.to_le_bytes());
    header.extend_from_slice(&offset_to_point_data.to_le_bytes());
    header.extend_from_slice(&0u32.to_le_bytes());
    header.push(point_format);
    header.extend_from_slice(&point_record_length.to_le_bytes());
    header.extend_from_slice(&(cloud.points.len() as u32).to_le_bytes());
    header.extend_from_slice(&0u32.to_le_bytes());

    for _ in 0..5 {
        header.extend_from_slice(&0u32.to_le_bytes());
    }

    header.extend_from_slice(&scale.to_le_bytes());
    header.extend_from_slice(&scale.to_le_bytes());
    header.extend_from_slice(&scale.to_le_bytes());
    header.extend_from_slice(&offset_x.to_le_bytes());
    header.extend_from_slice(&offset_y.to_le_bytes());
    header.extend_from_slice(&offset_z.to_le_bytes());

    header.extend_from_slice(&((max[0] - offset_x) / scale).to_le_bytes());
    header.extend_from_slice(&((max[1] - offset_y) / scale).to_le_bytes());
    header.extend_from_slice(&((max[2] - offset_z) / scale).to_le_bytes());

    while header.len() < 227 {
        header.push(0);
    }

    file.write_all(&header).map_err(|e| format!("写入失败: {}", e))?;

    for p in &cloud.points {
        let ix = ((p.x - offset_x) / scale) as i32;
        let iy = ((p.y - offset_y) / scale) as i32;
        let iz = ((p.z - offset_z) / scale) as i32;

        file.write_i32::<LittleEndian>(ix).map_err(|e| format!("写入失败: {}", e))?;
        file.write_i32::<LittleEndian>(iy).map_err(|e| format!("写入失败: {}", e))?;
        file.write_i32::<LittleEndian>(iz).map_err(|e| format!("写入失败: {}", e))?;

        file.write_u16::<LittleEndian>(0).map_err(|e| format!("写入失败: {}", e))?;
        file.write_u8(0).map_err(|e| format!("写入失败: {}", e))?;
        file.write_u8(1).map_err(|e| format!("写入失败: {}", e))?;

        if has_color {
            let r = (p.r.unwrap_or(255) as u16) << 8;
            let g = (p.g.unwrap_or(255) as u16) << 8;
            let b = (p.b.unwrap_or(255) as u16) << 8;
            file.write_u16::<LittleEndian>(r).map_err(|e| format!("写入失败: {}", e))?;
            file.write_u16::<LittleEndian>(g).map_err(|e| format!("写入失败: {}", e))?;
            file.write_u16::<LittleEndian>(b).map_err(|e| format!("写入失败: {}", e))?;
        }
    }

    Ok(())
}
