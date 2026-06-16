use crate::cloud::PointCloud;

pub fn slice_by_z(cloud: &PointCloud, z_min: f64, z_max: f64) -> PointCloud {
    if cloud.points.is_empty() {
        return cloud.clone();
    }

    let lo = z_min.min(z_max);
    let hi = z_max.max(z_min);

    let mut result = PointCloud::new(&format!("{}_切片", cloud.name));
    result.points = cloud
        .points
        .iter()
        .filter(|p| p.z >= lo && p.z <= hi)
        .cloned()
        .collect();

    result
}
