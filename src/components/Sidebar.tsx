import { useState } from "react";
import { CloudInfo } from "../types";
import ImportPanel from "./ImportPanel";
import DenoisePanel from "./DenoisePanel";
import DownsamplePanel from "./DownsamplePanel";
import SlicePanel from "./SlicePanel";
import HistoryPanel from "./HistoryPanel";

interface HistoryEntry {
  action: string;
  detail: string;
  beforeCount: number;
  afterCount: number;
  time: string;
}

interface SidebarProps {
  cloudInfo: CloudInfo | null;
  onDenoise: (neighbors: number, stdRatio: number) => void;
  onDownsample: (voxelSize: number) => void;
  onSlice: (zMin: number, zMax: number) => void;
  onLoadSample: (scene: string) => void;
  isProcessing: boolean;
  history: HistoryEntry[];
}

const TABS = [
  { id: "import", label: "数据" },
  { id: "denoise", label: "去噪" },
  { id: "downsample", label: "下采样" },
  { id: "slice", label: "切片" },
  { id: "history", label: "记录" },
] as const;

type TabId = (typeof TABS)[number]["id"];

function Sidebar({ cloudInfo, onDenoise, onDownsample, onSlice, onLoadSample, isProcessing, history }: SidebarProps) {
  const [activeTab, setActiveTab] = useState<TabId>("import");

  return (
    <div className="sidebar">
      <div className="sidebar-tabs">
        {TABS.map((tab) => (
          <button
            key={tab.id}
            className={`sidebar-tab ${activeTab === tab.id ? "active" : ""}`}
            onClick={() => setActiveTab(tab.id)}
          >
            {tab.label}
          </button>
        ))}
      </div>
      <div className="sidebar-content">
        {activeTab === "import" && <ImportPanel cloudInfo={cloudInfo} onLoadSample={onLoadSample} />}
        {activeTab === "denoise" && (
          <DenoisePanel cloudInfo={cloudInfo} onDenoise={onDenoise} isProcessing={isProcessing} />
        )}
        {activeTab === "downsample" && (
          <DownsamplePanel cloudInfo={cloudInfo} onDownsample={onDownsample} isProcessing={isProcessing} />
        )}
        {activeTab === "slice" && (
          <SlicePanel cloudInfo={cloudInfo} onSlice={onSlice} isProcessing={isProcessing} />
        )}
        {activeTab === "history" && <HistoryPanel history={history} />}
      </div>
    </div>
  );
}

export default Sidebar;
export type { HistoryEntry };
