interface StatusBarProps {
  cloudInfo: { pointCount: number; hasColor: boolean; boundsMin: [number, number, number]; boundsMax: [number, number, number] } | null;
  isProcessing: boolean;
}

function formatCount(n: number): string {
  return n.toLocaleString("zh-CN");
}

function StatusBar({ cloudInfo, isProcessing }: StatusBarProps) {
  return (
    <div className="status-bar">
      <div className="status-item">
        <span className={`status-dot ${isProcessing ? "processing" : cloudInfo ? "ready" : ""}`} />
        <span>{isProcessing ? "处理中" : cloudInfo ? "就绪" : "未加载"}</span>
      </div>
      {cloudInfo && (
        <>
          <div className="status-item">
            <span>点数: {formatCount(cloudInfo.pointCount)}</span>
          </div>
          <div className="status-item">
            <span>颜色: {cloudInfo.hasColor ? "有" : "无"}</span>
          </div>
          <div className="status-item">
            <span>
              X: {cloudInfo.boundsMin[0].toFixed(2)} ~ {cloudInfo.boundsMax[0].toFixed(2)}
            </span>
          </div>
          <div className="status-item">
            <span>
              Y: {cloudInfo.boundsMin[1].toFixed(2)} ~ {cloudInfo.boundsMax[1].toFixed(2)}
            </span>
          </div>
          <div className="status-item">
            <span>
              Z: {cloudInfo.boundsMin[2].toFixed(2)} ~ {cloudInfo.boundsMax[2].toFixed(2)}
            </span>
          </div>
          <div className="status-item">
            <span>
              尺寸: {(cloudInfo.boundsMax[0] - cloudInfo.boundsMin[0]).toFixed(1)} x {(cloudInfo.boundsMax[1] - cloudInfo.boundsMin[1]).toFixed(1)} x {(cloudInfo.boundsMax[2] - cloudInfo.boundsMin[2]).toFixed(1)} m
            </span>
          </div>
        </>
      )}
    </div>
  );
}

export default StatusBar;
