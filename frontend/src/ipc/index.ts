/**
 * IPC Abstraction Layer
 *
 * Detects at runtime whether the app runs inside a Tauri desktop context
 * or in a regular browser (WASM mode) and routes all backend calls accordingly.
 *
 * Usage:
 *   import { invoke } from "@/ipc";
 *   const result = await invoke("parse_vdv_file", { path: "/..." });
 */

import type { WasmBridge } from "./wasm-bridge";

declare global {
  interface Window {
    __TAURI__?: unknown;
    __wasmBridge?: WasmBridge;
  }
}

/** True when running inside a Tauri-bundled desktop app */
export const isTauri = (): boolean =>
  typeof window !== "undefined" && typeof window.__TAURI__ !== "undefined";

type InvokeArgs = Record<string, unknown>;

/**
 * Universal invoke function.
 * - In Tauri: delegates to `@tauri-apps/api/core` invoke
 * - In browser: delegates to the loaded WASM bridge
 */
export async function invoke<T>(command: string, args?: InvokeArgs): Promise<T> {
  if (isTauri()) {
    const { invoke: tauriInvoke } = await import("@tauri-apps/api/core");
    return tauriInvoke<T>(command, args);
  }

  // WASM path: lazy-load the bridge on first use
  if (!window.__wasmBridge) {
    const { initWasmBridge } = await import("./wasm-bridge");
    window.__wasmBridge = await initWasmBridge();
  }

  const bridge = window.__wasmBridge!;
  if (typeof (bridge as unknown as Record<string, unknown>)[command] !== "function") {
    throw new Error(`WASM bridge: unknown command "${command}"`);
  }
  return (bridge as unknown as Record<string, (...a: unknown[]) => Promise<T>>)[command](
    ...(args ? [args] : [])
  );
}
