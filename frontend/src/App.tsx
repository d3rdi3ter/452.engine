import { useEffect, useState } from "react";
import { invoke, isTauri } from "@/ipc";

function App() {
  const [version, setVersion] = useState<string>("...");
  const [runtime, setRuntime] = useState<"Tauri" | "WebAssembly">("WebAssembly");

  useEffect(() => {
    setRuntime(isTauri() ? "Tauri" : "WebAssembly");
    invoke<string>("get_version")
      .then(setVersion)
      .catch(() => setVersion("0.0.0-stub"));
  }, []);

  return (
    <div className="flex min-h-screen flex-col items-center justify-center gap-6 px-4">
      {/* Logo / Title */}
      <div className="text-center">
        <h1 className="text-5xl font-extrabold tracking-tight text-blue-400">
          452.engine
        </h1>
        <p className="mt-2 text-lg text-slate-400">
          VDV451/VDV452 Data Processing Engine
        </p>
      </div>

      {/* Status card */}
      <div
        style={{
          background: "var(--bg-card)",
          border: "1px solid var(--border)",
          borderRadius: "0.75rem",
          padding: "1.5rem 2rem",
          boxShadow: "0 0 32px var(--accent-glow)",
          minWidth: "320px",
          textAlign: "center",
        }}
      >
        <p className="text-sm text-slate-400 mb-1">Runtime</p>
        <p className="text-xl font-semibold text-blue-400">{runtime}</p>
        <div
          style={{
            margin: "1rem 0",
            height: "1px",
            background: "var(--border)",
          }}
        />
        <p className="text-sm text-slate-400 mb-1">Engine Version</p>
        <p className="text-xl font-mono font-semibold text-green-400">
          v{version}
        </p>
      </div>

      <p className="text-xs text-slate-600">
        Phase 1 complete — awaiting implementation plan for Phase 2.
      </p>
    </div>
  );
}

export default App;
