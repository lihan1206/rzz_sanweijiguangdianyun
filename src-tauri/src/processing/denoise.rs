use crate::cloud::PointCloud;
use std::collections::HashMap;

pub fn statistical_outlier_removal(cloud: &PointCloud, neighbors: usize, std_ratio: f64) -> PointCloud {
    if cloud.points.len() < 3 {
        return cloud.clone();
    }

    let n = cloud.points.len();
    let k = neighbors.min(n - 1).max(1);

    let (min, max) = cloud.bounds();
    let range_x = (max[0] - min[0]).max(1e-10);
    let range_y = (max[1] - min[1]).max(1e-10);
    let range_z = (max[2] - min[2]).max(1e-10);

    let avg_spacing = ((range_x * range_y * range_z) / (n as f64)).cbrt();
    let cell_size = avg_spacing * (k as f64).sqrt().max(2.0);

    let mut grid: HashMap<(i64, i64, i64), Vec<usize>> = HashMap::new();
    for (i, p) in cloud.points.iter().enumerate() {
        let cx = ((p.x - min[0]) / cell_size).floor() as i64;
        let cy = ((p.y - min[1]) / cell_size).floor() as i64;
        let cz = ((p.z - min[2]) / cell_size).floor() as i64;
        grid.entry((cx, cy, cz)).or_default().push(i);
    }

    let mut mean_distances: Vec<f64> = Vec::with_capacity(n);

    for (i, p) in cloud.points.iter().enumerate() {
        let cx = ((p.x - min[0]) / cell_size).floor() as i64;
        let cy = ((p.y - min[1]) / cell_size).floor() as i64;
        let cz = ((p.z - min[2]) / cell_size).floor() as i64;

        let mut dists: Vec<f64> = Vec::with_capacity(k * 2);

        let search_range = 3i64;
        for dx in -search_range..=search_range {
            for dy in -search_range..=search_range {
                for dz in -search_range..=search_range {
                    if let Some(indices) = grid.get(&(cx + dx, cy + dy, cz + dz)) {
                        for &j in indices {
                            if i == j {
                                continue;
                            }
                            let q = &cloud.points[j];
                            let d = ((p.x - q.x).powi(2)
                                + (p.y - q.y).powi(2)
                                + (p.z - q.z).powi(2))
                            .sqrt();
                            dists.push(d);
                        }
                    }
                }
            }
        }

        dists.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let k_actual = k.min(dists.len());
        if k_actual == 0 {
            mean_distances.push(0.0);
            continue;
        }
        let sum: f64 = dists[..k_actual].iter().sum();
        mean_distances.push(sum / k_actual as f64);
    }

    let n_f64 = n as f64;
    let global_mean: f64 = mean_distances.iter().sum::<f64>() / n_f64;
    let variance: f64 = mean_distances
        .iter()
        .map(|d| (d - global_mean).powi(2))
        .sum::<f64>()
        / n_f64;
    let std_dev = variance.sqrt();
    let threshold = global_mean + std_ratio * std_dev;

    let mut result = PointCloud::new(&format!("{}_去噪", cloud.name));
    result.points.reserve(n);

    for (i, dist) in mean_distances.iter().enumerate() {
        if *dist <= threshold {
            result.points.push(cloud.points[i].clone());
        }
    }

    result
}
