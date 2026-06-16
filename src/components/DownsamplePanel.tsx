import { useState } from "react";
import { CloudInfo } from "../types";

interface DownsamplePanelProps {
  cloudInfo: CloudInfo | null;
  onDownsample: (voxelSize: number) => void;
  isProcessing: boolean;
}

function formatNumber(n: number): string {
  if (n >= 1_000_000) return (n / 1_000_000).toFixed(2) + "M";
  if (n >= 1_000) return (n / 1_000).toFixed(1) + "K";
  return n.toString();
}

function DownsamplePanel({ cloudInfo, onDownsample, isProcessing }: DownsamplePanelProps) {
  const [voxelSize, setVoxelSize] = useState(0.1);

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
  const maxRange = Math.max(rangeX, rangeY, rangeZ);
  const suggestedMin = (maxRange / 500).toFixed(4);
  const suggestedMax = (maxRange / 50).toFixed(4);

  const voxelCountX = Math.ceil(rangeX / voxelSize);
  const voxelCountY = Math.ceil(rangeY / voxelSize);
  const voxelCountZ = Math.ceil(rangeZ / voxelSize);
  const totalVoxels = voxelCountX * voxelCountY * voxelCountZ;
  const estimatedPoints = Math.min(cloudInfo.pointCount, totalVoxels);
  const compressionRatio = cloudInfo.pointCount > 0
    ? ((1 - estimatedPoints / cloudInfo.pointCount) * 100).toFixed(1)
    : "0";

  return (
    <div>
      <div className="panel-section">
        <div className="panel-section-title">体素网格下采样</div>
        <p style={{ fontSize: 11, color: "var(--text-muted)", marginBottom: 12, lineHeight: 1.5 }}>
          将空间划分为等大立方体（体素），每个体素内的点取质心替代。体素越大，点数越少。
        </p>
      </div>

      <div className="panel-section">
        <div className="form-group">
          <label>体素尺寸</label>
          <input
            type="number"
            min={0.001}
            max={1000}
            step={0.01}
            value={voxelSize}
            onChange={(e) => setVoxelSize(parseFloat(e.target.value) || 0.1)}
          />
          <input
            type="range"
            className="range-input"
            min={parseFloat(suggestedMin)}
            max={parseFloat(suggestedMax)}
            step={parseFloat(suggestedMin)}
            value={voxelSize}
            onChange={(e) => setVoxelSize(parseFloat(e.target.value))}
            style={{ marginTop: 6 }}
          />
        </div>

        <div className="info-card" style={{ fontSize: 11 }}>
          <div className="info-row">
            <span className="info-label">建议范围</span>
            <span className="info-value">{suggestedMin} ~ {suggestedMax}</span>
          </div>
        </div>
      </div>

      <div className="panel-section">
        <div className="info-card" style={{ fontSize: 11 }}>
          <div className="info-row">
            <span className="info-label">当前点数</span>
            <span className="info-value">{formatNumber(cloudInfo.pointCount)}</span>
          </div>
          <div className="info-row">
            <span className="info-label">体素网格数</span>
            <span className="info-value">{voxelCountX} x {voxelCountY} x {voxelCountZ}</span>
          </div>
          <div className="info-row">
            <span className="info-label">预估结果点数</span>
            <span className="info-value" style={{ color: "var(--accent)" }}>~{formatNumber(estimatedPoints)}</span>
          </div>
          <div className="info-row">
            <span className="info-label">预估压缩率</span>
            <span className="info-value">{compressionRatio}%</span>
          </div>
        </div>
      </div>

      <button
        className="btn-primary btn-block"
        onClick={() => onDownsample(voxelSize)}
        disabled={isProcessing}
      >
        {isProcessing ? (
          <>
            <span className="spinner" />
            处理中...
          </>
        ) : (
          "执行下采样"
        )}
      </button>
    </div>
  );
}

export default DownsamplePanel;
