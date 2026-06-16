import { CloudInfo } from "../types";

interface ImportPanelProps {
  cloudInfo: CloudInfo | null;
  onLoadSample: (scene: string) => void;
}

const SAMPLE_SCENES = [
  {
    id: "building",
    name: "建筑立面扫描",
    desc: "L型建筑，含墙体、窗户、屋顶",
    points: "~5.5K",
    icon: (
      <svg width="28" height="28" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.5">
        <rect x="3" y="3" width="8" height="18" />
        <rect x="11" y="10" width="10" height="11" />
        <rect x="5" y="5" width="2" height="2" />
        <rect x="5" y="9" width="2" height="2" />
        <rect x="5" y="13" width="2" height="2" />
        <rect x="13" y="12" width="2" height="2" />
        <rect x="17" y="12" width="2" height="2" />
        <rect x="13" y="16" width="2" height="2" />
      </svg>
    ),
  },
  {
    id: "terrain",
    name: "地形表面扫描",
    desc: "起伏山丘地形，含植被、水域、道路",
    points: "~4.7K",
    icon: (
      <svg width="28" height="28" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.5">
        <path d="M2 20L6 14L10 16L14 10L18 12L22 6" />
        <line x1="2" y1="20" x2="22" y2="20" />
        <path d="M2 20L6 14L10 16L14 10L18 12L22 6L22 20Z" fill="none" />
      </svg>
    ),
  },
  {
    id: "bridge",
    name: "桥梁结构扫描",
    desc: "拱桥，含桥面、桥墩、栏杆、拱形",
    points: "~4.5K",
    icon: (
      <svg width="28" height="28" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.5">
        <path d="M2 10Q7 4 12 10Q17 4 22 10" />
        <line x1="2" y1="10" x2="22" y2="10" />
        <line x1="2" y1="10" x2="2" y2="18" />
        <line x1="22" y1="10" x2="22" y2="18" />
        <line x1="2" y1="18" x2="22" y2="18" />
        <line x1="12" y1="10" x2="12" y2="18" />
      </svg>
    ),
  },
  {
    id: "tunnel",
    name: "隧道断面扫描",
    desc: "圆形隧道轮廓，含岩壁、衬砌、路面",
    points: "~3.8K",
    icon: (
      <svg width="28" height="28" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.5">
        <path d="M3 18Q3 6 12 6Q21 6 21 18" />
        <line x1="3" y1="18" x2="21" y2="18" />
        <path d="M6 18Q6 9 12 9Q18 9 18 18" strokeDasharray="2 2" />
      </svg>
    ),
  },
];

function formatNumber(n: number): string {
  if (n >= 1_000_000) return (n / 1_000_000).toFixed(2) + "M";
  if (n >= 1_000) return (n / 1_000).toFixed(1) + "K";
  return n.toString();
}

function ImportPanel({ cloudInfo, onLoadSample }: ImportPanelProps) {
  if (!cloudInfo) {
    return (
      <div>
        <div className="panel-section">
          <div className="panel-section-title">示例数据</div>
          <div className="sample-grid">
            {SAMPLE_SCENES.map((scene) => (
              <button
                key={scene.id}
                className="sample-card"
                onClick={() => onLoadSample(scene.id)}
              >
                <div className="sample-icon">{scene.icon}</div>
                <div className="sample-info">
                  <div className="sample-name">{scene.name}</div>
                  <div className="sample-desc">{scene.desc}</div>
                  <div style={{ fontSize: 10, color: "var(--text-muted)", marginTop: 2 }}>
                    {scene.points} 点
                  </div>
                </div>
              </button>
            ))}
          </div>
        </div>

        <div className="divider" />

        <div className="empty-state" style={{ minHeight: 80 }}>
          <svg width="32" height="32" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.5">
            <path d="M3 7v10a2 2 0 002 2h14a2 2 0 002-2V9a2 2 0 00-2-2h-6l-2-2H5a2 2 0 00-2 2z" />
          </svg>
          <p>或打开 / 拖入点云文件</p>
          <p style={{ fontSize: 11, color: "var(--text-muted)" }}>支持 PLY / LAS / TXT / XYZ / PTS</p>
        </div>
      </div>
    );
  }

  const rangeX = cloudInfo.boundsMax[0] - cloudInfo.boundsMin[0];
  const rangeY = cloudInfo.boundsMax[1] - cloudInfo.boundsMin[1];
  const rangeZ = cloudInfo.boundsMax[2] - cloudInfo.boundsMin[2];
  const volume = rangeX * rangeY * rangeZ;
  const density = volume > 0 ? (cloudInfo.pointCount / volume).toFixed(2) : "0";
  const surfaceArea = 2 * (rangeX * rangeY + rangeY * rangeZ + rangeX * rangeZ);
  const surfaceDensity = surfaceArea > 0 ? (cloudInfo.pointCount / surfaceArea).toFixed(1) : "0";

  return (
    <div>
      <div className="panel-section">
        <div className="panel-section-title">点云信息</div>
        <div className="info-card">
          <div className="info-row">
            <span className="info-label">文件名</span>
            <span className="info-value">{cloudInfo.fileName}</span>
          </div>
          <div className="info-row">
            <span className="info-label">点数量</span>
            <span className="info-value">{formatNumber(cloudInfo.pointCount)}</span>
          </div>
          <div className="info-row">
            <span className="info-label">颜色信息</span>
            <span className="info-value">{cloudInfo.hasColor ? "有" : "无"}</span>
          </div>
          <div className="info-row">
            <span className="info-label">体积密度</span>
            <span className="info-value">{density} 点/m3</span>
          </div>
          <div className="info-row">
            <span className="info-label">表面积密度</span>
            <span className="info-value">{surfaceDensity} 点/m2</span>
          </div>
        </div>
      </div>

      <div className="panel-section">
        <div className="panel-section-title">空间范围</div>
        <div className="info-card">
          <div className="info-row">
            <span className="info-label">X 轴</span>
            <span className="info-value">
              {cloudInfo.boundsMin[0].toFixed(3)} ~ {cloudInfo.boundsMax[0].toFixed(3)}
            </span>
          </div>
          <div className="info-row">
            <span className="info-label">Y 轴</span>
            <span className="info-value">
              {cloudInfo.boundsMin[1].toFixed(3)} ~ {cloudInfo.boundsMax[1].toFixed(3)}
            </span>
          </div>
          <div className="info-row">
            <span className="info-label">Z 轴</span>
            <span className="info-value">
              {cloudInfo.boundsMin[2].toFixed(3)} ~ {cloudInfo.boundsMax[2].toFixed(3)}
            </span>
          </div>
        </div>
      </div>

      <div className="panel-section">
        <div className="panel-section-title">几何尺寸</div>
        <div className="info-card">
          <div className="info-row">
            <span className="info-label">宽度 (X)</span>
            <span className="info-value">{rangeX.toFixed(3)} m</span>
          </div>
          <div className="info-row">
            <span className="info-label">深度 (Y)</span>
            <span className="info-value">{rangeY.toFixed(3)} m</span>
          </div>
          <div className="info-row">
            <span className="info-label">高度 (Z)</span>
            <span className="info-value">{rangeZ.toFixed(3)} m</span>
          </div>
          <div className="info-row">
            <span className="info-label">包围体积</span>
            <span className="info-value">{volume.toFixed(2)} m3</span>
          </div>
          <div className="info-row">
            <span className="info-label">包围面积</span>
            <span className="info-value">{surfaceArea.toFixed(2)} m2</span>
          </div>
        </div>
      </div>
    </div>
  );
}

export default ImportPanel;
