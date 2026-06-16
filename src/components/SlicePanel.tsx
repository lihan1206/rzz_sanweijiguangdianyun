import { useState, useEffect } from "react";
import { CloudInfo } from "../types";

interface SlicePanelProps {
  cloudInfo: CloudInfo | null;
  onSlice: (zMin: number, zMax: number) => void;
  isProcessing: boolean;
}

function formatNumber(n: number): string {
  if (n >= 1_000_000) return (n / 1_000_000).toFixed(2) + "M";
  if (n >= 1_000) return (n / 1_000).toFixed(1) + "K";
  return n.toString();
}

function SlicePanel({ cloudInfo, onSlice, isProcessing }: SlicePanelProps) {
  const zMinBound = cloudInfo ? cloudInfo.boundsMin[2] : 0;
  const zMaxBound = cloudInfo ? cloudInfo.boundsMax[2] : 1;

  const [zMin, setZMin] = useState(zMinBound);
  const [zMax, setZMax] = useState(zMaxBound);

  useEffect(() => {
    if (cloudInfo) {
      setZMin(cloudInfo.boundsMin[2]);
      setZMax(cloudInfo.boundsMax[2]);
    }
  }, [cloudInfo]);

  const handleReset = () => {
    setZMin(zMinBound);
    setZMax(zMaxBound);
  };

  if (!cloudInfo) {
    return (
      <div className="empty-state" style={{ minHeight: 120 }}>
        <p style={{ fontSize: 12 }}>请先加载点云数据</p>
      </div>
    );
  }

  const totalRange = zMaxBound - zMinBound;
  const sliceRange = zMax - zMin;
  const estimatedRatio = totalRange > 0 ? sliceRange / totalRange : 1;
  const estimatedPoints = Math.round(cloudInfo.pointCount * estimatedRatio);

  return (
    <div>
      <div className="panel-section">
        <div className="panel-section-title">Z轴高度切片</div>
        <p style={{ fontSize: 11, color: "var(--text-muted)", marginBottom: 12, lineHeight: 1.5 }}>
          按Z轴高度范围提取点云子集，用于提取特定高度层的数据。
        </p>
      </div>

      <div className="panel-section">
        <div className="form-row">
          <div className="form-group">
            <label>Z 最小值</label>
            <input
              type="number"
              step={0.01}
              value={zMin}
              onChange={(e) => setZMin(parseFloat(e.target.value) || zMinBound)}
            />
          </div>
          <div className="form-group">
            <label>Z 最大值</label>
            <input
              type="number"
              step={0.01}
              value={zMax}
              onChange={(e) => setZMax(parseFloat(e.target.value) || zMaxBound)}
            />
          </div>
        </div>

        <div className="form-group" style={{ marginTop: 8 }}>
          <label>高度范围选择</label>
          <input
            type="range"
            className="range-input"
            min={zMinBound}
            max={zMaxBound}
            step={(zMaxBound - zMinBound) / 200}
            value={zMin}
            onChange={(e) => {
              const v = parseFloat(e.target.value);
              if (v < zMax) setZMin(v);
            }}
          />
          <input
            type="range"
            className="range-input"
            min={zMinBound}
            max={zMaxBound}
            step={(zMaxBound - zMinBound) / 200}
            value={zMax}
            onChange={(e) => {
              const v = parseFloat(e.target.value);
              if (v > zMin) setZMax(v);
            }}
            style={{ marginTop: 4 }}
          />
        </div>

        <div className="info-card" style={{ fontSize: 11 }}>
          <div className="info-row">
            <span className="info-label">Z轴范围</span>
            <span className="info-value">
              {zMinBound.toFixed(3)} ~ {zMaxBound.toFixed(3)}
            </span>
          </div>
          <div className="info-row">
            <span className="info-label">切片厚度</span>
            <span className="info-value">{sliceRange.toFixed(3)} m</span>
          </div>
          <div className="info-row">
            <span className="info-label">占比</span>
            <span className="info-value">{(estimatedRatio * 100).toFixed(1)}%</span>
          </div>
          <div className="info-row">
            <span className="info-label">预估提取点数</span>
            <span className="info-value" style={{ color: "var(--accent)" }}>~{formatNumber(estimatedPoints)}</span>
          </div>
        </div>

        <button
          className="btn-secondary"
          onClick={handleReset}
          style={{ marginTop: 8, width: "100%" }}
        >
          重置范围
        </button>
      </div>

      <button
        className="btn-primary btn-block"
        onClick={() => onSlice(zMin, zMax)}
        disabled={isProcessing}
        style={{ marginTop: 8 }}
      >
        {isProcessing ? (
          <>
            <span className="spinner" />
            处理中...
          </>
        ) : (
          "执行切片"
        )}
      </button>
    </div>
  );
}

export default SlicePanel;
