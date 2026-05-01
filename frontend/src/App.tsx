import { useEffect, useState } from "react";
import { invoke, isTauri } from "./ipc";
import { Dashboard } from "./components/Dashboard";
import { SchemaExplorer } from "./components/SchemaExplorer";
import { ExplorerView } from "./components/ExplorerView";
import type { VdvDataset, ValidationError, EngineResult } from "./types/vdv";
import { Upload, FileText, Activity, Maximize2, Map as MapIcon } from "lucide-react";

function App() {
  const [version, setVersion] = useState<string>("...");
  const [runtime, setRuntime] = useState<"Tauri" | "WebAssembly">("WebAssembly");
  const [dataset, setDataset] = useState<VdvDataset | null>(null);
  const [errors, setErrors] = useState<ValidationError[]>([]);
  const [loading, setLoading] = useState(false);
  const [filePath, setFilePath] = useState("");
  const [view, setView] = useState<"home" | "dashboard" | "schema" | "explorer">("home");

  useEffect(() => {
    setRuntime(isTauri() ? "Tauri" : "WebAssembly");
    invoke<string>("get_version")
      .then(setVersion)
      .catch(() => setVersion("0.0.0-stub"));
  }, []);

  const handleLoadFile = async () => {
    if (isTauri()) {
      if (!filePath) return;
      setLoading(true);
      try {
        const parseResultStr = await invoke<string>("parse_vdv_file", { path: filePath });
        const parseResult = JSON.parse(parseResultStr) as EngineResult<string>;
        if (parseResult.success && parseResult.data) {
          const ds = JSON.parse(parseResult.data) as VdvDataset;
          setDataset(ds);
          const validateResultStr = await invoke<string>("validate_current_dataset");
          const validateResult = JSON.parse(validateResultStr) as EngineResult<ValidationError[]>;
          if (validateResult.success && validateResult.data) setErrors(validateResult.data);
          setView("dashboard");
        } else {
          alert("Error: " + parseResult.error);
        }
      } catch (e) {
        alert("Failed to load: " + e);
      } finally {
        setLoading(false);
      }
    } else {
      // WASM Mode: Trigger file input
      document.getElementById("dir-input")?.click();
    }
  };

  const handleWebUpload = async (e: React.ChangeEvent<HTMLInputElement>) => {
    const files = e.target.files;
    if (!files || files.length === 0) return;
    
    setLoading(true);
    try {
      const contents: string[] = [];
      for (let i = 0; i < files.length; i++) {
        if (files[i].name.endsWith(".x10") || files[i].name.endsWith(".txt")) {
          contents.push(await files[i].text());
        }
      }
      
      const parseResultStr = await invoke<string>("parse_vdv_files", { contents });
      const parseResult = JSON.parse(parseResultStr) as EngineResult<string>;
      
      if (parseResult.success && parseResult.data) {
        const ds = JSON.parse(parseResult.data) as VdvDataset;
        setDataset(ds);
        const validateResultStr = await invoke<string>("validate_current_dataset");
        const validateResult = JSON.parse(validateResultStr) as EngineResult<ValidationError[]>;
        if (validateResult.success && validateResult.data) setErrors(validateResult.data);
        setView("dashboard");
      } else {
        alert("Error: " + parseResult.error);
      }
    } catch (e) {
      alert("WASM Load Failed: " + e);
    } finally {
      setLoading(false);
    }
  };

  if (view === "dashboard" && dataset) {
    return (
      <div className="relative">
        <div className="fixed bottom-6 right-6 z-50 flex gap-4">
          <button 
            onClick={() => setView("explorer")}
            className="bg-rose-600 hover:bg-rose-500 text-white p-4 rounded-full shadow-2xl flex items-center gap-2 transition-all"
          >
            <MapIcon size={20} /> Map Explorer
          </button>
          <button 
            onClick={() => setView("schema")}
            className="bg-emerald-600 hover:bg-emerald-500 text-white p-4 rounded-full shadow-2xl flex items-center gap-2 transition-all"
          >
            <Maximize2 size={20} /> View Schema
          </button>
          <button 
            onClick={() => setView("home")}
            className="bg-blue-600 hover:bg-blue-500 text-white p-4 rounded-full shadow-2xl flex items-center gap-2 transition-all"
          >
            <FileText size={20} /> Back to Setup
          </button>
        </div>
        <Dashboard dataset={dataset} validationErrors={errors} />
      </div>
    );
  }

  if (view === "schema" && dataset) {
    return (
      <div className="relative h-screen w-full">
         <div className="fixed bottom-6 right-6 z-50 flex gap-4">
            <button 
              onClick={() => setView("explorer")}
              className="bg-rose-600 hover:bg-rose-500 text-white p-4 rounded-full shadow-2xl flex items-center gap-2 transition-all"
            >
              <MapIcon size={20} /> Map Explorer
            </button>
            <button 
              onClick={() => setView("dashboard")}
              className="bg-indigo-600 hover:bg-indigo-500 text-white p-4 rounded-full shadow-2xl flex items-center gap-2 transition-all"
            >
              <Activity size={20} /> Back to Dashboard
            </button>
        </div>
        <SchemaExplorer dataset={dataset} />
      </div>
    );
  }

  if (view === "explorer" && dataset) {
    return (
      <div className="relative h-screen w-full">
         <div className="fixed bottom-6 right-6 z-50 flex gap-4">
            <button 
              onClick={() => setView("dashboard")}
              className="bg-indigo-600 hover:bg-indigo-500 text-white p-4 rounded-full shadow-2xl flex items-center gap-2 transition-all"
            >
              <Activity size={20} /> Back to Dashboard
            </button>
        </div>
        <ExplorerView dataset={dataset} />
      </div>
    );
  }

  return (
    <div className="flex min-h-screen flex-col items-center justify-center gap-6 px-4 bg-slate-950 text-slate-100">
      <div className="text-center">
        <h1 className="text-6xl font-black tracking-tighter bg-gradient-to-br from-blue-400 via-indigo-500 to-emerald-400 bg-clip-text text-transparent mb-2">
          452.engine
        </h1>
        <p className="text-xl text-slate-400 font-medium">
          Professional VDV452 Analysis & Validation
        </p>
      </div>

      <div className="w-full max-w-md bg-slate-900 border border-slate-800 rounded-3xl p-8 shadow-2xl space-y-6">
        <div className="flex justify-between items-center text-sm">
          <span className="text-slate-500 uppercase tracking-widest font-bold">Runtime</span>
          <span className={`px-3 py-1 rounded-full border ${runtime === 'Tauri' ? 'bg-blue-900/30 text-blue-400 border-blue-800/50' : 'bg-emerald-900/30 text-emerald-400 border-emerald-800/50'}`}>
            {runtime}
          </span>
        </div>

        <div className="space-y-2">
          <label className="text-sm text-slate-400 font-medium ml-1">
            {runtime === 'Tauri' ? 'Path to .x10 file' : 'Select VDV Dataset Directory'}
          </label>
          
          {runtime === 'Tauri' ? (
            <div className="relative">
              <input 
                type="text" 
                placeholder="C:/data/dataset.x10"
                value={filePath}
                onChange={(e) => setFilePath(e.target.value)}
                className="w-full bg-slate-950 border border-slate-700 rounded-xl px-4 py-3 focus:border-blue-500 focus:ring-1 focus:ring-blue-500 outline-none transition-all pr-12"
              />
              <Upload className="absolute right-4 top-3.5 text-slate-600" size={20} />
            </div>
          ) : (
            <div className="bg-slate-950 border border-dashed border-slate-700 rounded-xl p-8 text-center flex flex-col items-center gap-3">
              <Upload className="text-emerald-500" size={32} />
              <p className="text-xs text-slate-400 leading-relaxed">
                Click the button below to pick a folder containing your <code className="text-emerald-400">.x10</code> files.
              </p>
            </div>
          )}

          <input 
            id="dir-input"
            type="file" 
            multiple 
            // @ts-ignore
            webkitdirectory="" 
            directory="" 
            className="hidden"
            onChange={handleWebUpload}
          />
        </div>

        <button 
          onClick={handleLoadFile}
          disabled={loading || (runtime === 'Tauri' && !filePath)}
          className={`w-full font-bold py-4 rounded-xl shadow-lg transition-all flex items-center justify-center gap-2 group ${runtime === 'Tauri' ? 'bg-gradient-to-r from-blue-600 to-indigo-600 hover:from-blue-500 hover:to-indigo-500 shadow-blue-900/20' : 'bg-gradient-to-r from-emerald-600 to-teal-600 hover:from-emerald-500 hover:to-teal-500 shadow-emerald-900/20'}`}
        >
          {loading ? (
            <div className="animate-spin rounded-full h-5 w-5 border-2 border-white/30 border-t-white" />
          ) : (
            <>
              <Activity className="group-hover:scale-110 transition-transform" />
              <span>Initialize & Analyze</span>
            </>
          )}
        </button>

        <div className="pt-4 border-t border-slate-800 flex justify-between items-center">
          <span className="text-xs text-slate-600 font-mono">ENGINE CORE v{version}</span>
          <div className="flex gap-1">
             <div className="h-1.5 w-1.5 rounded-full bg-green-500 animate-pulse" />
             <div className="h-1.5 w-1.5 rounded-full bg-green-500/50" />
          </div>
        </div>
      </div>

      <p className="text-xs text-slate-700 max-w-xs text-center leading-relaxed">
        Secure in-memory processing. No data leaves your machine in Tauri mode.
      </p>
    </div>
  );
}


export default App;
