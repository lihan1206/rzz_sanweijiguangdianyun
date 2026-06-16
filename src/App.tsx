import { useState, useCallback } from "react";
import { invoke } from "@tauri-apps/api/core";
import Header from "./components/Header";
import Sidebar from "./components/Sidebar";
import Viewport from "./components/Viewport";
import StatusBar from "./components/StatusBar";
import Toast from "./components/Toast";
import ErrorBoundary from "./components/ErrorBoundary";
import { CloudInfo, ToastMessage } from "./types";
import { HistoryEntry } from "./components/Sidebar";

function App() {
  const [cloudInfo, setCloudInfo] = useState<CloudInfo | null>(null);
  const [isProcessing, setIsProcessing] = useState(false);
  const [toast, setToast] = useState<ToastMessage | null>(null);
  const [refreshKey, setRefreshKey] = useState(0);
  const [history, setHistory] = useState<HistoryEntry[]>([]);

  const showToast = useCallback((msg: string, type: "success" | "error" | "info") => {
    setToast({ message: msg, type });
    setTimeout(() => setToast(null), 3000);
  }, []);

  const now = () => {
    const d = new Date();
    return `${d.getHours().toString().padStart(2, "0")}:${d.getMinutes().toString().padStart(2, "0")}:${d.getSeconds().toString().padStart(2, "0")}`;
  };

  const handleOpenFile = useCallback(async () => {
    try {
      const dialogResult = await invoke<{ success: boolean; data?: string; message?: string }>(
        "open_file_dialog"
      );
      if (!dialogResult.success || !dialogResult.data) return;

      const path = dialogResult.data;
      setIsProcessing(true);
      const result = await invoke<{ success: boolean; data?: CloudInfo; message?: string }>(
        "load_file",
        { path }
      );
      if (result.success && result.data) {
        setCloudInfo(result.data);
        setRefreshKey(k => k + 1);
        showToast("文件加载成功", "success");
      } else {
        showToast(result.message || "加载失败", "error");
      }
    } catch (e) {
      showToast(String(e), "error");
    }
    setIsProcessing(false);
  }, [showToast]);

  const handleLoadSample = useCallback(async (scene: string) => {
    setIsProcessing(true);
    try {
      const result = await invoke<{ success: boolean; data?: CloudInfo; message?: string }>(
        "generate_sample_cloud",
        { scene }
      );
      if (result.success && result.data) {
        setCloudInfo(result.data);
        setRefreshKey(k => k + 1);
        const names: Record<string, string> = {
          building: "建筑立面扫描",
          terrain: "地形表面扫描",
          bridge: "桥梁结构扫描",
          tunnel: "隧道断面扫描",
        };
        showToast(`${names[scene] || scene} 加载成功`, "success");
      } else {
        showToast(result.message || "加载失败", "error");
      }
    } catch (e) {
      showToast(String(e), "error");
    }
    setIsProcessing(false);
  }, [showToast]);

  const handleExport = useCallback(async () => {
    if (!cloudInfo) {
      showToast("请先加载点云数据", "error");
      return;
    }

    try {
      const dialogResult = await invoke<{ success: boolean; data?: string; message?: string }>(
        "save_file_dialog"
      );
      if (!dialogResult.success || !dialogResult.data) return;

      const path = dialogResult.data;
      setIsProcessing(true);
      const result = await invoke<{ success: boolean; message?: string }>(
        "export_file",
        { path }
      );
      if (result.success) {
        showToast("导出成功", "success");
      } else {
        showToast(result.message || "导出失败", "error");
      }
    } catch (e) {
      showToast(String(e), "error");
    }
    setIsProcessing(false);
  }, [cloudInfo, showToast]);

  const handleDenoise = useCallback(async (neighbors: number, stdRatio: number) => {
    if (!cloudInfo) {
      showToast("请先加载点云数据", "error");
      return;
    }
    const beforeCount = cloudInfo.pointCount;
    setIsProcessing(true);
    try {
      const result = await invoke<{ success: boolean; data?: CloudInfo; message?: string }>(
        "denoise_cloud",
        { params: { neighbors, stdRatio } }
      );
      if (result.success && result.data) {
        setCloudInfo(result.data);
        setRefreshKey(k => k + 1);
        setHistory(prev => [...prev, {
          action: "统计滤波去噪",
          detail: `K=${neighbors}, 标准差倍数=${stdRatio}`,
          beforeCount,
          afterCount: result.data!.pointCount,
          time: now(),
        }]);
        showToast(`去噪完成，保留 ${result.data.pointCount} 个点`, "success");
      } else {
        showToast(result.message || "去噪失败", "error");
      }
    } catch (e) {
      showToast(String(e), "error");
    }
    setIsProcessing(false);
  }, [cloudInfo, showToast]);

  const handleDownsample = useCallback(async (voxelSize: number) => {
    if (!cloudInfo) {
      showToast("请先加载点云数据", "error");
      return;
    }
    const beforeCount = cloudInfo.pointCount;
    setIsProcessing(true);
    try {
      const result = await invoke<{ success: boolean; data?: CloudInfo; message?: string }>(
        "downsample_cloud",
        { params: { voxelSize } }
      );
      if (result.success && result.data) {
        setCloudInfo(result.data);
        setRefreshKey(k => k + 1);
        setHistory(prev => [...prev, {
          action: "体素网格下采样",
          detail: `体素尺寸=${voxelSize}`,
          beforeCount,
          afterCount: result.data!.pointCount,
          time: now(),
        }]);
        showToast(`下采样完成，剩余 ${result.data.pointCount} 个点`, "success");
      } else {
        showToast(result.message || "下采样失败", "error");
      }
    } catch (e) {
      showToast(String(e), "error");
    }
    setIsProcessing(false);
  }, [cloudInfo, showToast]);

  const handleSlice = useCallback(async (zMin: number, zMax: number) => {
    if (!cloudInfo) {
      showToast("请先加载点云数据", "error");
      return;
    }
    const beforeCount = cloudInfo.pointCount;
    setIsProcessing(true);
    try {
      const result = await invoke<{ success: boolean; data?: CloudInfo; message?: string }>(
        "slice_cloud",
        { params: { zMin, zMax } }
      );
      if (result.success && result.data) {
        setCloudInfo(result.data);
        setRefreshKey(k => k + 1);
        setHistory(prev => [...prev, {
          action: "Z轴高度切片",
          detail: `Z范围: ${zMin.toFixed(2)} ~ ${zMax.toFixed(2)}`,
          beforeCount,
          afterCount: result.data!.pointCount,
          time: now(),
        }]);
        showToast(`切片完成，提取 ${result.data.pointCount} 个点`, "success");
      } else {
        showToast(result.message || "切片失败", "error");
      }
    } catch (e) {
      showToast(String(e), "error");
    }
    setIsProcessing(false);
  }, [cloudInfo, showToast]);

  const handleDropFile = useCallback(async (path: string) => {
    setIsProcessing(true);
    try {
      const result = await invoke<{ success: boolean; data?: CloudInfo; message?: string }>(
        "load_file",
        { path }
      );
      if (result.success && result.data) {
        setCloudInfo(result.data);
        setRefreshKey(k => k + 1);
        showToast("文件加载成功", "success");
      } else {
        showToast(result.message || "加载失败", "error");
      }
    } catch (e) {
      showToast(String(e), "error");
    }
    setIsProcessing(false);
  }, [showToast]);

  return (
    <ErrorBoundary>
      <div className="app-layout">
        <Header onOpen={handleOpenFile} onExport={handleExport} hasData={!!cloudInfo} />
        <div className="app-body">
          <Sidebar
            cloudInfo={cloudInfo}
            onDenoise={handleDenoise}
            onDownsample={handleDownsample}
            onSlice={handleSlice}
            onLoadSample={handleLoadSample}
            isProcessing={isProcessing}
            history={history}
          />
          <Viewport refreshKey={refreshKey} onDropFile={handleDropFile} />
        </div>
        <StatusBar cloudInfo={cloudInfo} isProcessing={isProcessing} />
        {toast && <Toast message={toast.message} type={toast.type} />}
      </div>
    </ErrorBoundary>
  );
}

export default App;