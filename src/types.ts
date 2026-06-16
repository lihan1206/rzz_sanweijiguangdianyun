export interface CloudInfo {
  fileName: string;
  pointCount: number;
  hasColor: boolean;
  boundsMin: [number, number, number];
  boundsMax: [number, number, number];
}

export interface ToastMessage {
  message: string;
  type: "success" | "error" | "info";
}

export interface CommandResult<T> {
  success: boolean;
  data?: T;
  message?: string;
}

export interface RenderData {
  positions: number[];
  colors: number[];
  pointCount: number;
}
