interface HeaderProps {
  onOpen: () => void;
  onExport: () => void;
  hasData: boolean;
}

function Header({ onOpen, onExport, hasData }: HeaderProps) {
  return (
    <div className="app-header">
      <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
        <circle cx="12" cy="12" r="3" />
        <circle cx="4" cy="8" r="1.5" />
        <circle cx="20" cy="8" r="1.5" />
        <circle cx="6" cy="18" r="1.5" />
        <circle cx="18" cy="18" r="1.5" />
        <circle cx="8" cy="4" r="1" />
        <circle cx="16" cy="4" r="1" />
        <line x1="4" y1="8" x2="9" y2="10" strokeDasharray="2 2" />
        <line x1="20" y1="8" x2="15" y2="10" strokeDasharray="2 2" />
        <line x1="6" y1="18" x2="10" y2="14" strokeDasharray="2 2" />
        <line x1="18" y1="18" x2="14" y2="14" strokeDasharray="2 2" />
      </svg>
      <span className="app-title">三维激光点云处理软件</span>
      <div className="header-actions">
        <button className="btn-secondary" onClick={onOpen}>
          <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
            <path d="M3 7v10a2 2 0 002 2h14a2 2 0 002-2V9a2 2 0 00-2-2h-6l-2-2H5a2 2 0 00-2 2z" />
          </svg>
          打开文件
        </button>
        <button className="btn-primary" onClick={onExport} disabled={!hasData}>
          <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
            <path d="M21 15v4a2 2 0 01-2 2H5a2 2 0 01-2-2v-4" />
            <polyline points="7,10 12,15 17,10" />
            <line x1="12" y1="15" x2="12" y2="3" />
          </svg>
          导出
        </button>
      </div>
    </div>
  );
}

export default Header;
