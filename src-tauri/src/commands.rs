use crate::cloud::{CloudInfo, PointCloud, Point3D};
use crate::io;
use crate::processing::{denoise, downsample, slice};
use rand::Rng;
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::sync::Mutex;
use tauri::State;

pub struct AppState {
    pub cloud: Mutex<Option<PointCloud>>,
}

#[derive(Serialize)]
pub struct CommandResult<T: Serialize> {
    pub success: bool,
    pub data: Option<T>,
    pub message: Option<String>,
}

impl<T: Serialize> CommandResult<T> {
    pub fn ok(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            message: None,
        }
    }

    pub fn err(msg: &str) -> Self {
        Self {
            success: false,
            data: None,
            message: Some(msg.to_string()),
        }
    }
}

#[tauri::command]
pub async fn open_file_dialog() -> CommandResult<String> {
    let file_path = rfd::AsyncFileDialog::new()
        .add_filter("点云文件", &["ply", "las", "txt", "xyz", "pts"])
        .pick_file()
        .await;

    match file_path {
        Some(path) => CommandResult::ok(path.path().to_string_lossy().to_string()),
        None => CommandResult::err("未选择文件"),
    }
}

#[tauri::command]
pub async fn save_file_dialog() -> CommandResult<String> {
    let file_path = rfd::AsyncFileDialog::new()
        .add_filter("PLY格式", &["ply"])
        .add_filter("LAS格式", &["las"])
        .add_filter("TXT格式", &["txt"])
        .save_file()
        .await;

    match file_path {
        Some(path) => CommandResult::ok(path.path().to_string_lossy().to_string()),
        None => CommandResult::err("未选择保存位置"),
    }
}

#[tauri::command]
pub fn load_file(path: String, state: State<AppState>) -> CommandResult<CloudInfo> {
    match io::load_file(&path) {
        Ok(cloud) => {
            let file_name = Path::new(&path)
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| path.clone());
            let info = cloud.info(&file_name);
            *state.cloud.lock().unwrap() = Some(cloud);
            CommandResult::ok(info)
        }
        Err(e) => CommandResult::err(&e),
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DenoiseParams {
    pub neighbors: usize,
    pub std_ratio: f64,
}

#[tauri::command]
pub fn denoise_cloud(params: DenoiseParams, state: State<AppState>) -> CommandResult<CloudInfo> {
    let cloud_lock = state.cloud.lock().unwrap();
    let cloud = match cloud_lock.as_ref() {
        Some(c) => c,
        None => return CommandResult::err("未加载点云数据"),
    };

    let result = denoise::statistical_outlier_removal(cloud, params.neighbors, params.std_ratio);
    let info = result.info(&cloud.name);
    drop(cloud_lock);
    *state.cloud.lock().unwrap() = Some(result);
    CommandResult::ok(info)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownsampleParams {
    pub voxel_size: f64,
}

#[tauri::command]
pub fn downsample_cloud(params: DownsampleParams, state: State<AppState>) -> CommandResult<CloudInfo> {
    let cloud_lock = state.cloud.lock().unwrap();
    let cloud = match cloud_lock.as_ref() {
        Some(c) => c,
        None => return CommandResult::err("未加载点云数据"),
    };

    let result = downsample::voxel_grid_downsample(cloud, params.voxel_size);
    let info = result.info(&cloud.name);
    drop(cloud_lock);
    *state.cloud.lock().unwrap() = Some(result);
    CommandResult::ok(info)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SliceParams {
    pub z_min: f64,
    pub z_max: f64,
}

#[tauri::command]
pub fn slice_cloud(params: SliceParams, state: State<AppState>) -> CommandResult<CloudInfo> {
    let cloud_lock = state.cloud.lock().unwrap();
    let cloud = match cloud_lock.as_ref() {
        Some(c) => c,
        None => return CommandResult::err("未加载点云数据"),
    };

    let result = slice::slice_by_z(cloud, params.z_min, params.z_max);
    let info = result.info(&cloud.name);
    drop(cloud_lock);
    *state.cloud.lock().unwrap() = Some(result);
    CommandResult::ok(info)
}

#[tauri::command]
pub fn export_file(path: String, state: State<AppState>) -> CommandResult<()> {
    let cloud_lock = state.cloud.lock().unwrap();
    let cloud = match cloud_lock.as_ref() {
        Some(c) => c,
        None => return CommandResult::err("未加载点云数据"),
    };

    match io::save_file(cloud, &path) {
        Ok(()) => CommandResult::ok(()),
        Err(e) => CommandResult::err(&e),
    }
}

#[tauri::command]
pub fn get_cloud_info(state: State<AppState>) -> CommandResult<CloudInfo> {
    let cloud_lock = state.cloud.lock().unwrap();
    match cloud_lock.as_ref() {
        Some(c) => CommandResult::ok(c.info(&c.name)),
        None => CommandResult::err("未加载点云数据"),
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderData {
    pub positions: Vec<f32>,
    pub colors: Vec<f32>,
    pub point_count: usize,
}

#[tauri::command]
pub fn get_point_data_for_rendering(state: State<AppState>) -> CommandResult<RenderData> {
    let cloud_lock = state.cloud.lock().unwrap();
    let cloud = match cloud_lock.as_ref() {
        Some(c) => c,
        None => return CommandResult::err("未加载点云数据"),
    };

    let n = cloud.points.len();
    let mut positions = Vec::with_capacity(n * 3);
    let mut colors = Vec::with_capacity(n * 3);
    let has_color = cloud.points.iter().any(|p| p.r.is_some());

    for p in &cloud.points {
        positions.push(p.x as f32);
        positions.push(p.y as f32);
        positions.push(p.z as f32);

        if has_color {
            colors.push(p.r.unwrap_or(180) as f32 / 255.0);
            colors.push(p.g.unwrap_or(180) as f32 / 255.0);
            colors.push(p.b.unwrap_or(180) as f32 / 255.0);
        } else {
            let (min, max) = cloud.bounds();
            let range = (max[2] - min[2]).max(1e-10);
            let t = ((p.z - min[2]) / range) as f32;
            let (r, g, b) = height_color(t);
            colors.push(r);
            colors.push(g);
            colors.push(b);
        }
    }

    CommandResult::ok(RenderData {
        positions,
        colors,
        point_count: n,
    })
}

#[tauri::command]
pub fn generate_sample_cloud(scene: String, state: State<AppState>) -> CommandResult<CloudInfo> {
    let cloud = match scene.as_str() {
        "building" => generate_building(),
        "terrain" => generate_terrain(),
        "bridge" => generate_bridge(),
        "tunnel" => generate_tunnel(),
        _ => return CommandResult::err("未知场景类型"),
    };
    let info = cloud.info(&scene);
    *state.cloud.lock().unwrap() = Some(cloud);
    CommandResult::ok(info)
}

// 扫描噪声偏移
fn noise(rng: &mut impl Rng, scale: f64) -> f64 {
    (rng.gen::<f64>() - 0.5) * 2.0 * scale
}

fn generate_building() -> PointCloud {
    let mut cloud = PointCloud::new("building");
    let mut rng = rand::thread_rng();
    let noise_scale = 0.02;

    // 第一段正面长边
    for _ in 0..800 {
        let x = rng.gen_range(0.0..8.0) + noise(&mut rng, noise_scale);
        let y = noise(&mut rng, noise_scale);
        let z = rng.gen_range(0.0..8.0) + noise(&mut rng, noise_scale);
        cloud.points.push(Point3D::new(x, y, z).with_color(180, 180, 175));
    }
    // 第一段正面短边
    for _ in 0..500 {
        let x = noise(&mut rng, noise_scale);
        let y = rng.gen_range(0.0..6.0) + noise(&mut rng, noise_scale);
        let z = rng.gen_range(0.0..8.0) + noise(&mut rng, noise_scale);
        cloud.points.push(Point3D::new(x, y, z).with_color(180, 180, 175));
    }
    // 第一段背面
    for _ in 0..600 {
        let x = rng.gen_range(0.0..8.0) + noise(&mut rng, noise_scale);
        let y = 6.0 + noise(&mut rng, noise_scale);
        let z = rng.gen_range(0.0..8.0) + noise(&mut rng, noise_scale);
        cloud.points.push(Point3D::new(x, y, z).with_color(172, 172, 168));
    }
    // L延伸正面
    for _ in 0..600 {
        let x = rng.gen_range(8.0..15.0) + noise(&mut rng, noise_scale);
        let y = noise(&mut rng, noise_scale);
        let z = rng.gen_range(0.0..8.0) + noise(&mut rng, noise_scale);
        cloud.points.push(Point3D::new(x, y, z).with_color(175, 175, 170));
    }
    // L延伸侧面
    for _ in 0..400 {
        let x = 15.0 + noise(&mut rng, noise_scale);
        let y = rng.gen_range(0.0..6.0) + noise(&mut rng, noise_scale);
        let z = rng.gen_range(0.0..8.0) + noise(&mut rng, noise_scale);
        cloud.points.push(Point3D::new(x, y, z).with_color(175, 175, 170));
    }
    // L延伸背面
    for _ in 0..400 {
        let x = rng.gen_range(8.0..15.0) + noise(&mut rng, noise_scale);
        let y = 6.0 + noise(&mut rng, noise_scale);
        let z = rng.gen_range(0.0..8.0) + noise(&mut rng, noise_scale);
        cloud.points.push(Point3D::new(x, y, z).with_color(172, 172, 168));
    }
    // 内角
    for _ in 0..300 {
        let x = 8.0 + noise(&mut rng, noise_scale);
        let y = rng.gen_range(0.0..6.0) + noise(&mut rng, noise_scale);
        let z = rng.gen_range(0.0..8.0) + noise(&mut rng, noise_scale);
        cloud.points.push(Point3D::new(x, y, z).with_color(170, 170, 165));
    }
    // 地面
    for _ in 0..400 {
        let x = rng.gen_range(-1.0..16.0) + noise(&mut rng, noise_scale);
        let y = rng.gen_range(-1.0..7.0) + noise(&mut rng, noise_scale);
        let z = noise(&mut rng, 0.01);
        cloud.points.push(Point3D::new(x, y, z).with_color(120, 115, 100));
    }

    // 窗户凹槽
    let windows = [
        (2.0, 0.0, 2.0), (4.0, 0.0, 2.0), (6.0, 0.0, 2.0),
        (2.0, 0.0, 5.0), (4.0, 0.0, 5.0), (6.0, 0.0, 5.0),
        (10.0, 0.0, 2.0), (12.0, 0.0, 2.0),
        (10.0, 0.0, 5.0), (12.0, 0.0, 5.0),
        (2.0, 6.0, 2.0), (4.0, 6.0, 2.0), (6.0, 6.0, 2.0),
        (2.0, 6.0, 5.0), (4.0, 6.0, 5.0), (6.0, 6.0, 5.0),
    ];
    for &(wx, wy, wz) in &windows {
        for _ in 0..15 {
            let x = wx + rng.gen_range(-0.6..0.6) + noise(&mut rng, noise_scale);
            let y = wy + rng.gen_range(-0.15..0.15) + noise(&mut rng, noise_scale);
            let z = wz + rng.gen_range(-0.8..0.8) + noise(&mut rng, noise_scale);
            cloud.points.push(Point3D::new(x, y, z).with_color(60, 65, 75));
        }
    }

    // 屋顶
    for _ in 0..400 {
        let x = rng.gen_range(0.0..15.0) + noise(&mut rng, noise_scale);
        let y = rng.gen_range(0.0..6.0) + noise(&mut rng, noise_scale);
        let z = 8.0 + noise(&mut rng, noise_scale);
        cloud.points.push(Point3D::new(x, y, z).with_color(165, 55, 45));
    }

    // 散粒噪声
    for _ in 0..80 {
        let x = rng.gen_range(-2.0..17.0);
        let y = rng.gen_range(-2.0..8.0);
        let z = rng.gen_range(-1.0..10.0);
        cloud.points.push(Point3D::new(x, y, z).with_color(200, 200, 195));
    }

    cloud
}

fn generate_terrain() -> PointCloud {
    let mut cloud = PointCloud::new("terrain");
    let mut rng = rand::thread_rng();
    let noise_scale = 0.15;

    // 主体地形
    for _ in 0..3000 {
        let x = rng.gen_range(0.0..50.0);
        let y = rng.gen_range(0.0..50.0);
        let z = 3.0_f64 * (x * 0.15_f64).sin() * (y * 0.12_f64).cos()
            + 2.0_f64 * (x * 0.08_f64 + 1.0_f64).cos() * (y * 0.1_f64).sin()
            + 1.5_f64 * (x * 0.2_f64).sin() * (y * 0.18_f64).cos()
            + 7.5_f64
            + noise(&mut rng, noise_scale);

        let t = ((z - 4.0) / 11.0).clamp(0.0, 1.0);
        let (r, g, b) = if t < 0.35 {
            let s = t / 0.35;
            (40 + (s * 80.0) as u8, 160 - (s * 30.0) as u8, 50)
        } else if t < 0.65 {
            let s = (t - 0.35) / 0.3;
            (120 + (s * 60.0) as u8, 130 + (s * 50.0) as u8, 50 + (s * 20.0) as u8)
        } else {
            let s = (t - 0.65) / 0.35;
            (180 + (s * 40.0) as u8, 180 - (s * 80.0) as u8, 70 - (s * 20.0) as u8)
        };

        cloud.points.push(Point3D::new(x, y, z).with_color(r, g, b));
    }

    // 植被区域
    for _ in 0..500 {
        let x = rng.gen_range(5.0..20.0);
        let y = rng.gen_range(10.0..30.0);
        let base_z = 3.0_f64 * (x * 0.15_f64).sin() * (y * 0.12_f64).cos()
            + 2.0_f64 * (x * 0.08_f64 + 1.0_f64).cos() * (y * 0.1_f64).sin()
            + 1.5_f64 * (x * 0.2_f64).sin() * (y * 0.18_f64).cos()
            + 7.5_f64;
        let z = base_z + rng.gen_range(0.1..0.8);
        cloud.points.push(Point3D::new(x, y, z).with_color(30, 120 + rng.gen_range(0..40), 25));
    }

    // 水域低洼区域
    for _ in 0..400 {
        let x = rng.gen_range(30.0..45.0);
        let y = rng.gen_range(5.0..20.0);
        let z = 4.5 + noise(&mut rng, 0.05);
        cloud.points.push(Point3D::new(x, y, z).with_color(50, 80, 160 + rng.gen_range(0..30)));
    }

    // 道路
    for _ in 0..600 {
        let x = rng.gen_range(0.0..50.0);
        let y = 25.0 + rng.gen_range(-0.8..0.8);
        let base_z = 3.0_f64 * (x * 0.15_f64).sin() * (25.0_f64 * 0.12_f64).cos()
            + 2.0_f64 * (x * 0.08_f64 + 1.0_f64).cos() * (25.0_f64 * 0.1_f64).sin()
            + 1.5_f64 * (x * 0.2_f64).sin() * (25.0_f64 * 0.18_f64).cos()
            + 7.5_f64;
        let z = base_z + noise(&mut rng, 0.03);
        cloud.points.push(Point3D::new(x, y, z).with_color(90, 90, 85));
    }

    // 散粒噪声
    for _ in 0..150 {
        let x = rng.gen_range(-2.0..52.0);
        let y = rng.gen_range(-2.0..52.0);
        let z = rng.gen_range(3.0..15.0);
        cloud.points.push(Point3D::new(x, y, z).with_color(150, 150, 145));
    }

    cloud
}

fn generate_bridge() -> PointCloud {
    let mut cloud = PointCloud::new("bridge");
    let mut rng = rand::thread_rng();
    let noise_scale = 0.03;

    // 桥面
    for _ in 0..1200 {
        let x = rng.gen_range(2.0..28.0) + noise(&mut rng, noise_scale);
        let y = rng.gen_range(0.0..10.0) + noise(&mut rng, noise_scale);
        let z = 10.0 + noise(&mut rng, noise_scale);
        cloud.points.push(Point3D::new(x, y, z).with_color(190, 190, 185));
    }

    // 桥面侧面边缘
    for _ in 0..200 {
        let x = rng.gen_range(2.0..28.0) + noise(&mut rng, noise_scale);
        let y = noise(&mut rng, noise_scale);
        let z = rng.gen_range(9.5..10.5) + noise(&mut rng, noise_scale);
        cloud.points.push(Point3D::new(x, y, z).with_color(170, 170, 165));
    }
    for _ in 0..200 {
        let x = rng.gen_range(2.0..28.0) + noise(&mut rng, noise_scale);
        let y = 10.0 + noise(&mut rng, noise_scale);
        let z = rng.gen_range(9.5..10.5) + noise(&mut rng, noise_scale);
        cloud.points.push(Point3D::new(x, y, z).with_color(170, 170, 165));
    }

    // 桥面底部
    for _ in 0..400 {
        let x = rng.gen_range(2.0..28.0) + noise(&mut rng, noise_scale);
        let y = rng.gen_range(0.0..10.0) + noise(&mut rng, noise_scale);
        let z = 9.5 + noise(&mut rng, noise_scale);
        cloud.points.push(Point3D::new(x, y, z).with_color(160, 160, 155));
    }

    // 桥墩
    for &px in &[5.0, 25.0] {
        for _ in 0..300 {
            let x = px + rng.gen_range(-0.8..0.8) + noise(&mut rng, noise_scale);
            let y = rng.gen_range(0.0..10.0) + noise(&mut rng, noise_scale);
            let z = rng.gen_range(0.0..10.0) + noise(&mut rng, noise_scale);
            cloud.points.push(Point3D::new(x, y, z).with_color(100, 100, 100));
        }
    }

    // 拱形结构
    let arch_centers_x = [10.0, 20.0];
    for &cx in &arch_centers_x {
        let radius = 5.0;
        for _ in 0..300 {
            let angle = rng.gen_range(0.0..std::f64::consts::PI);
            let x = cx + radius * angle.cos() + noise(&mut rng, noise_scale);
            let y = rng.gen_range(0.0..10.0) + noise(&mut rng, noise_scale);
            let z = radius * angle.sin() + noise(&mut rng, noise_scale);
            cloud.points.push(Point3D::new(x, y, z).with_color(210, 210, 205));
        }
    }

    // 栏杆
    for _ in 0..300 {
        let x = rng.gen_range(2.0..28.0) + noise(&mut rng, noise_scale);
        let y = noise(&mut rng, noise_scale);
        let z = rng.gen_range(10.0..11.0) + noise(&mut rng, noise_scale);
        cloud.points.push(Point3D::new(x, y, z).with_color(140, 140, 135));
    }
    for _ in 0..300 {
        let x = rng.gen_range(2.0..28.0) + noise(&mut rng, noise_scale);
        let y = 10.0 + noise(&mut rng, noise_scale);
        let z = rng.gen_range(10.0..11.0) + noise(&mut rng, noise_scale);
        cloud.points.push(Point3D::new(x, y, z).with_color(140, 140, 135));
    }

    // 地面
    for _ in 0..300 {
        let x = rng.gen_range(0.0..30.0) + noise(&mut rng, noise_scale);
        let y = rng.gen_range(-1.0..11.0) + noise(&mut rng, noise_scale);
        let z = noise(&mut rng, 0.02);
        cloud.points.push(Point3D::new(x, y, z).with_color(100, 95, 80));
    }

    // 散粒噪声
    for _ in 0..100 {
        let x = rng.gen_range(-1.0..31.0);
        let y = rng.gen_range(-1.0..11.0);
        let z = rng.gen_range(-0.5..12.0);
        cloud.points.push(Point3D::new(x, y, z).with_color(200, 200, 195));
    }

    cloud
}

fn generate_tunnel() -> PointCloud {
    let mut cloud = PointCloud::new("tunnel");
    let mut rng = rand::thread_rng();
    let noise_scale = 0.04;

    let radius = 5.0;
    let lining_thickness = 0.6;
    let z_length = 30.0;

    // 主体隧道壁
    for _ in 0..2500 {
        let angle = rng.gen_range(0.0..2.0 * std::f64::consts::PI);
        let z = rng.gen_range(0.0..z_length) + noise(&mut rng, noise_scale);

        let is_lining = rng.gen::<f64>() < 0.4;
        let r = if is_lining {
            radius - lining_thickness + rng.gen_range(-0.2..0.2)
        } else {
            radius + rng.gen_range(-0.1..0.3)
        };

        let x = r * angle.cos() + noise(&mut rng, noise_scale);
        let y = r * angle.sin() + noise(&mut rng, noise_scale);

        let (cr, cg, cb) = if is_lining {
            (195, 195, 190)
        } else {
            (90, 90, 85)
        };

        cloud.points.push(Point3D::new(x, y, z).with_color(cr, cg, cb));
    }

    // 隧道底部路面
    for _ in 0..800 {
        let x = rng.gen_range(-4.0..4.0) + noise(&mut rng, noise_scale);
        let z = rng.gen_range(0.0..z_length) + noise(&mut rng, noise_scale);
        let y = -radius + rng.gen_range(-0.1..0.1);
        cloud.points.push(Point3D::new(x, y, z).with_color(80, 80, 75));
    }

    // 照明灯具
    let mut lz = 2.0_f64;
    while lz < z_length {
        for _ in 0..8 {
            let x = rng.gen_range(-0.3..0.3);
            let y = radius - 0.2 + rng.gen_range(-0.1..0.1);
            let z = lz + rng.gen_range(-0.1..0.1);
            cloud.points.push(Point3D::new(x, y, z).with_color(255, 240, 200));
        }
        lz += 4.0;
    }

    // 通风管道
    for _ in 0..300 {
        let z = rng.gen_range(0.0..z_length);
        let x = 3.5 + rng.gen_range(-0.15..0.15);
        let y = 3.5 + rng.gen_range(-0.15..0.15);
        cloud.points.push(Point3D::new(x, y, z).with_color(110, 110, 120));
    }

    // 散粒噪声
    for _ in 0..120 {
        let angle = rng.gen_range(0.0..2.0 * std::f64::consts::PI);
        let z = rng.gen_range(-1.0..z_length + 1.0);
        let r = radius + rng.gen_range(0.5..2.0);
        let x = r * angle.cos();
        let y = r * angle.sin();
        cloud.points.push(Point3D::new(x, y, z).with_color(150, 150, 145));
    }

    cloud
}

fn height_color(t: f32) -> (f32, f32, f32) {
    let t = t.clamp(0.0, 1.0);
    if t < 0.25 {
        let s = t / 0.25;
        (0.0, s, 1.0)
    } else if t < 0.5 {
        let s = (t - 0.25) / 0.25;
        (0.0, 1.0, 1.0 - s)
    } else if t < 0.75 {
        let s = (t - 0.5) / 0.25;
        (s, 1.0, 0.0)
    } else {
        let s = (t - 0.75) / 0.25;
        (1.0, 1.0 - s, 0.0)
    }
}
