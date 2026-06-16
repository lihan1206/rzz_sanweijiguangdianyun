interface HistoryEntry {
  action: string;
  detail: string;
  beforeCount: number;
  afterCount: number;
  time: string;
}

interface HistoryPanelProps {
  history: HistoryEntry[];
}

function formatCount(n: number): string {
  if (n >= 1_000_000) return (n / 1_000_000).toFixed(2) + "M";
  if (n >= 1_000) return (n / 1_000).toFixed(1) + "K";
  return n.toLocaleString("zh-CN");
}

function HistoryPanel({ history }: HistoryPanelProps) {
  if (history.length === 0) {
    return (
      <div className="empty-state" style={{ minHeight: 120 }}>
        <svg width="32" height="32" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.5">
          <circle cx="12" cy="12" r="10" />
          <polyline points="12,6 12,12 16,14" />
        </svg>
        <p>暂无处理记录</p>
        <p style={{ fontSize: 11, color: "var(--text-muted)" }}>执行去噪、下采样或切片后将记录在此</p>
      </div>
    );
  }

  return (
    <div>
      <div className="panel-section">
        <div className="panel-section-title">处理记录 ({history.length})</div>
      </div>
      <div className="history-list">
        {history.map((entry, idx) => (
          <div key={idx} className="history-item">
            <div className="history-header">
              <span className="history-action">{entry.action}</span>
              <span className="history-time">{entry.time}</span>
            </div>
            <div className="history-detail">{entry.detail}</div>
            <div className="history-counts">
              <span className="count-before">{formatCount(entry.beforeCount)} 点</span>
              <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
                <line x1="5" y1="12" x2="19" y2="12" />
                <polyline points="12,5 19,12 12,19" />
              </svg>
              <span className="count-after">{formatCount(entry.afterCount)} 点</span>
              {entry.afterCount < entry.beforeCount && (
                <span className="count-reduction">
                  -{((1 - entry.afterCount / entry.beforeCount) * 100).toFixed(1)}%
                </span>
              )}
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}

export default HistoryPanel;
