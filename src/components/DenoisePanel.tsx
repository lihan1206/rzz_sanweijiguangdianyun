import { useState } from "react";
import { CloudInfo } from "../types";

interface DenoisePanelProps {
  cloudInfo: CloudInfo | null;
  onDenoise: (neighbors: number, stdRatio: number) => void;
  isProcessing: boolean;
}

function formatNumber(n: number): string {
  if (n >= 1_000_000) return (n / 1_000_000).toFixed(2) + "M";
  if (n >= 1_000) return (n / 1_000).toFixed(1) + "K";
  return n.toString();
}

function DenoisePanel({ cloudInfo, onDenoise, isProcessing }: DenoisePanelProps) {
  const [neighbors, setNeighbors] = useState(30);
  const [stdRatio, setStdRatio] = useState(2.0);

  if (!cloudInfo) {
    return (
      <div className="empty-state" style={{ minHeight: 120 }}>
        <p style={{ fontSize: 12 }}>请先加载点云数据</p>
      </div>
    );
  }

  const rangeX = cloudInfo.boundsMax[0] - cloudInfo.boundsMin[0];
  const rangeY = cloudInfo.boundsMax[1] - cloudInfo.boundsMin[1];
  const rangeZ = cloudInfo.boundsMax[2] - cloudInfo.boundsMin[2];
  const volume = rangeX * rangeY * rangeZ;
  const density = volume > 0 ? cloudInfo.pointCount / volume : 0;
  const avgSpacing = Math.pow(1.0 / density, 1.0 / 3.0);
  const estimatedRemoval = Math.max(1, Math.min(40, Math.round((1.0 / stdRatio) * 15)));
  const estimatedRemaining = Math.round(cloudInfo.pointCount * (1 - estimatedRemoval / 100));

  return (
    <div>
      <div className="panel-section">
        <div className="panel-section-title">统计滤波去噪</div>
        <p style={{ fontSize: 11, color: "var(--text-muted)", marginBottom: 12, lineHeight: 1.5 }}>
          基于邻域距离统计，移除偏离整体分布的离群点。邻居数越大滤波越平滑，标准差倍数越小去除越激进。
        </p>
      </div>

      <div className="panel-section">
        <div className="form-group">
          <label>邻居数量 (K)</label>
          <input
            type="number"
            min={2}
            max={200}
            value={neighbors}
            onChange={(e) => setNeighbors(parseInt(e.target.value) || 30)}
          />
          <input
            type="range"
            className="range-input"
            min={2}
            max={200}
            value={neighbors}
            onChange={(e) => setNeighbors(parseInt(e.target.value))}
            style={{ marginTop: 6 }}
          />
        </div>

        <div className="form-group">
          <label>标准差倍数</label>
          <input
            type="number"
            min={0.1}
            max={10}
            step={0.1}
            value={stdRatio}
            onChange={(e) => setStdRatio(parseFloat(e.target.value) || 2.0)}
          />
          <input
            type="range"
            className="range-input"
            min={0.1}
            max={10}
            step={0.1}
            value={stdRatio}
            onChange={(e) => setStdRatio(parseFloat(e.target.value))}
            style={{ marginTop: 6 }}
          />
        </div>
      </div>

      <div className="panel-section">
        <div className="info-card" style={{ fontSize: 11 }}>
          <div className="info-row">
            <span className="info-label">当前点数</span>
            <span className="info-value">{formatNumber(cloudInfo.pointCount)}</span>
          </div>
          <div className="info-row">
            <span className="info-label">平均间距</span>
            <span className="info-value">{isFinite(avgSpacing) ? avgSpacing.toFixed(4) + " m" : "—"}</span>
          </div>
          <div className="info-row">
            <span className="info-label">预估去除率</span>
            <span className="info-value" style={{ color: "var(--accent)" }}>~{estimatedRemoval}%</span>
          </div>
          <div className="info-row">
            <span className="info-label">预估保留点数</span>
            <span className="info-value">~{formatNumber(estimatedRemaining)}</span>
          </div>
        </div>
      </div>

      <button
        className="btn-primary btn-block"
        onClick={() => onDenoise(neighbors, stdRatio)}
        disabled={isProcessing}
      >
        {isProcessing ? (
          <>
            <span className="spinner" />
            处理中...
          </>
        ) : (
          "执行去噪"
        )}
      </button>
    </div>
  );
}

export default DenoisePanel;
