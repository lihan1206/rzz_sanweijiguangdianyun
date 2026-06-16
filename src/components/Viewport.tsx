import { useRef, useEffect, useState, useCallback } from "react";
import { invoke } from "@tauri-apps/api/core";
import { RenderData } from "../types";

interface ViewportProps {
  refreshKey: number;
  onDropFile: (path: string) => void;
}

function Viewport({ refreshKey, onDropFile }: ViewportProps) {
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const engineRef = useRef<any>(null);
  const [isDragging, setIsDragging] = useState(false);
  const [status, setStatus] = useState("");

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;

    let THREE: any;
    let renderer: any;
    let scene: any;
    let camera: any;
    let controls: any;
    let animId = 0;

    const init = async () => {
      try {
        THREE = await import("three");
        const { OrbitControls } = await import("three/examples/jsm/controls/OrbitControls.js");

        const parent = canvas.parentElement;
        const w = parent ? parent.clientWidth : 800;
        const h = parent ? parent.clientHeight : 600;

        scene = new THREE.Scene();
        scene.background = new THREE.Color(0x1a1d23);

        camera = new THREE.PerspectiveCamera(60, w / h, 0.01, 100000);
        camera.position.set(5, 5, 5);

        renderer = new THREE.WebGLRenderer({ canvas, antialias: true });
        renderer.setSize(w, h);
        renderer.setPixelRatio(window.devicePixelRatio);

        controls = new OrbitControls(camera, canvas);
        controls.enableDamping = true;
        controls.dampingFactor = 0.1;

        const grid = new THREE.GridHelper(100, 100, 0x3a3f4a, 0x2a2f38);
        scene.add(grid);
        const axes = new THREE.AxesHelper(5);
        scene.add(axes);

        engineRef.current = { renderer, scene, camera, controls, points: null, THREE };
        setStatus(`就绪 ${w}x${h}`);

        const animate = () => {
          animId = requestAnimationFrame(animate);
          controls.update();
          renderer.render(scene, camera);
        };
        animate();
      } catch (e) {
        setStatus(`初始化失败: ${String(e)}`);
      }
    };

    init();

    const onResize = () => {
      if (!renderer || !camera) return;
      const parent = canvas.parentElement;
      if (!parent) return;
      const w = parent.clientWidth;
      const h = parent.clientHeight;
      if (w === 0 || h === 0) return;
      camera.aspect = w / h;
      camera.updateProjectionMatrix();
      renderer.setSize(w, h);
    };
    window.addEventListener("resize", onResize);
    setTimeout(onResize, 100);
    setTimeout(onResize, 500);

    return () => {
      window.removeEventListener("resize", onResize);
      cancelAnimationFrame(animId);
      if (renderer) renderer.dispose();
      engineRef.current = null;
    };
  }, []);

  useEffect(() => {
    if (refreshKey === 0) return;

    const load = async () => {
      const engine = engineRef.current;
      if (!engine) {
        setStatus("引擎未就绪");
        await new Promise(r => setTimeout(r, 500));
        const retry = engineRef.current;
        if (!retry) {
          setStatus("引擎初始化失败，无法加载");
          return;
        }
        return doLoad(retry);
      }
      return doLoad(engine);
    };

    const doLoad = async (engine: any) => {
      try {
        setStatus("加载中...");
        const result = await invoke<{
          success: boolean;
          data?: RenderData;
          message?: string;
        }>("get_point_data_for_rendering");

        if (!result.success || !result.data) {
          setStatus(`失败: ${result.message || "无数据"}`);
          return;
        }

        const THREE = engine.THREE;
        const data = result.data;

        if (engine.points) {
          engine.scene.remove(engine.points);
          engine.points.geometry.dispose();
          engine.points.material.dispose();
          engine.points = null;
        }

        const geometry = new THREE.BufferGeometry();
        geometry.setAttribute("position", new THREE.BufferAttribute(new Float32Array(data.positions), 3));
        geometry.setAttribute("color", new THREE.BufferAttribute(new Float32Array(data.colors), 3));

        geometry.computeBoundingBox();
        const center = new THREE.Vector3();
        geometry.boundingBox.getCenter(center);
        geometry.translate(-center.x, -center.y, -center.z);
        geometry.computeBoundingBox();

        const size = new THREE.Vector3();
        geometry.boundingBox.getSize(size);
        const maxDim = Math.max(size.x, size.y, size.z);
        const scale = maxDim > 0 ? 10 / maxDim : 1;

        const material = new THREE.PointsMaterial({
          size: Math.max(0.02, 0.08 * scale),
          vertexColors: true,
          sizeAttenuation: true,
        });

        const points = new THREE.Points(geometry, material);
        points.frustumCulled = false;
        engine.scene.add(points);
        engine.points = points;

        const dist = maxDim * scale * 1.5;
        engine.camera.position.set(dist * 0.7, dist * 0.7, dist * 0.7);
        engine.camera.lookAt(0, 0, 0);
        engine.camera.near = 0.01;
        engine.camera.far = dist * 100;
        engine.camera.updateProjectionMatrix();
        engine.controls.target.set(0, 0, 0);
        engine.controls.update();

        setStatus(`${data.pointCount} 点 | maxDim=${maxDim.toFixed(1)} | scale=${scale.toFixed(3)}`);
      } catch (e) {
        setStatus(`错误: ${String(e)}`);
      }
    };

    load();
  }, [refreshKey]);

  const handleDragOver = useCallback((e: React.DragEvent) => {
    e.preventDefault();
    setIsDragging(true);
  }, []);

  const handleDragLeave = useCallback((e: React.DragEvent) => {
    e.preventDefault();
    setIsDragging(false);
  }, []);

  const handleDrop = useCallback(
    (e: React.DragEvent) => {
      e.preventDefault();
      setIsDragging(false);
      const files = e.dataTransfer.files;
      if (files.length > 0) {
        const ext = files[0].name.split(".").pop()?.toLowerCase();
        if (ext && ["ply", "las", "txt", "xyz", "pts"].includes(ext)) {
          const path = (files[0] as any).path;
          if (path) onDropFile(path);
        }
      }
    },
    [onDropFile]
  );

  return (
    <div
      className="viewport"
      onDragOver={handleDragOver}
      onDragLeave={handleDragLeave}
      onDrop={handleDrop}
    >
      <canvas ref={canvasRef} style={{ display: "block" }} />
      <div style={{
        position: "absolute",
        top: 4,
        left: 4,
        background: "rgba(0,0,0,0.7)",
        color: "#0f0",
        fontSize: 11,
        padding: "2px 6px",
        zIndex: 10,
        pointerEvents: "none",
        fontFamily: "monospace",
      }}>
        {status || "—"}
      </div>
      {isDragging && (
        <div className="drop-overlay">
          <span>释放以加载点云文件</span>
        </div>
      )}
    </div>
  );
}

export default Viewport;
