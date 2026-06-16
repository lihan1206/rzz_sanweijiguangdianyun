use crate::cloud::{Point3D, PointCloud};
use std::collections::HashMap;

pub fn voxel_grid_downsample(cloud: &PointCloud, voxel_size: f64) -> PointCloud {
    if cloud.points.is_empty() || voxel_size <= 0.0 {
        return cloud.clone();
    }

    let (min, _max) = cloud.bounds();

    let mut voxels: HashMap<(i64, i64, i64), Vec<usize>> = HashMap::new();

    for (i, p) in cloud.points.iter().enumerate() {
        let cx = ((p.x - min[0]) / voxel_size).floor() as i64;
        let cy = ((p.y - min[1]) / voxel_size).floor() as i64;
        let cz = ((p.z - min[2]) / voxel_size).floor() as i64;
        voxels.entry((cx, cy, cz)).or_default().push(i);
    }

    let mut result = PointCloud::new(&format!("{}_下采样", cloud.name));
    result.points.reserve(voxels.len());

    for indices in voxels.values() {
        let count = indices.len() as f64;
        let mut sum_x = 0.0f64;
        let mut sum_y = 0.0f64;
        let mut sum_z = 0.0f64;
        let mut sum_r = 0.0f64;
        let mut sum_g = 0.0f64;
        let mut sum_b = 0.0f64;
        let mut has_color = false;

        for &idx in indices {
            let p = &cloud.points[idx];
            sum_x += p.x;
            sum_y += p.y;
            sum_z += p.z;
            if let (Some(r), Some(g), Some(b)) = (p.r, p.g, p.b) {
                sum_r += r as f64;
                sum_g += g as f64;
                sum_b += b as f64;
                has_color = true;
            }
        }

        let mut point = Point3D::new(sum_x / count, sum_y / count, sum_z / count);
        if has_color {
            point = point.with_color(
                (sum_r / count) as u8,
                (sum_g / count) as u8,
                (sum_b / count) as u8,
            );
        }
        result.points.push(point);
    }

    result
}
