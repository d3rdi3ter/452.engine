import React, { useMemo } from 'react';
import { 
  BarChart, Bar, XAxis, YAxis, CartesianGrid, Tooltip, ResponsiveContainer,
  PieChart, Pie, Cell, Legend
} from 'recharts';
import { 
  Activity, MapPin, Navigation, Link, CheckCircle, AlertTriangle 
} from 'lucide-react';
import type { VdvDataset, ValidationError } from '../types/vdv';

interface DashboardProps {
  dataset: VdvDataset;
  validationErrors: ValidationError[];
}

const COLORS = ['#0088FE', '#00C49F', '#FFBB28', '#FF8042', '#8884d8'];

export const Dashboard: React.FC<DashboardProps> = ({ dataset, validationErrors }) => {
  // KPI: Active blocks per day type
  const blocksPerDayType = useMemo(() => {
    const counts: Record<number, number> = {};
    dataset.blocks.forEach(b => {
      counts[b.tagesart_nr] = (counts[b.tagesart_nr] || 0) + 1;
    });
    
    return dataset.day_types.map(dt => ({
      name: dt.tagesart_text || `Type ${dt.tagesart_nr}`,
      value: counts[dt.tagesart_nr] || 0
    }));
  }, [dataset]);

  // KPI: Deadhead Ratio (Productive vs Deadhead distance)
  const deadheadRatio = useMemo(() => {
    // Productive distance: sum of lengths of all links in route sequences used by journeys
    // For simplicity, we'll sum all links' lengths (REC_SEL) vs deadruns' lengths (REC_UEB)
    const productiveDist = dataset.links.reduce((acc, l) => acc + l.sel_laenge, 0);
    const deadheadDist = dataset.dead_runs.reduce((acc, dr) => acc + dr.ueb_laenge, 0);
    
    return [
      { name: 'Productive', value: productiveDist },
      { name: 'Deadhead', value: deadheadDist }
    ];
  }, [dataset]);

  // KPI: Data Quality Score
  const qualityScore = useMemo(() => {
    const totalRecords = dataset.stops.length + dataset.lines.length + dataset.journeys.length + dataset.blocks.length;
    const errorCount = validationErrors.length;
    const score = totalRecords > 0 ? Math.max(0, 100 - (errorCount / totalRecords) * 100) : 100;
    
    return [
      { name: 'Valid', value: score },
      { name: 'Invalid', value: 100 - score }
    ];
  }, [dataset, validationErrors]);

  return (
    <div className="p-6 bg-slate-900 min-h-screen text-slate-100">
      <header className="mb-8">
        <h1 className="text-3xl font-bold bg-gradient-to-r from-blue-400 to-emerald-400 bg-clip-text text-transparent">
          452.engine Analytical Dashboard
        </h1>
        <p className="text-slate-400">Real-time KPI visualization for VDV452 dataset</p>
      </header>

      {/* Summary Cards */}
      <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-6 mb-8">
        <StatsCard icon={<MapPin className="text-blue-400" />} title="Stops" value={dataset.stops.length} />
        <StatsCard icon={<Navigation className="text-emerald-400" />} title="Lines" value={dataset.lines.length} />
        <StatsCard icon={<Activity className="text-amber-400" />} title="Journeys" value={dataset.journeys.length} />
        <StatsCard icon={<Link className="text-purple-400" />} title="Connections" value={dataset.journey_connections.length} />
      </div>

      <div className="grid grid-cols-1 lg:grid-cols-2 gap-8">
        {/* Fleet & Block Metrics */}
        <div className="bg-slate-800 p-6 rounded-2xl border border-slate-700 shadow-xl">
          <h2 className="text-xl font-semibold mb-6 flex items-center gap-2">
            <Activity className="text-blue-400" /> Fleet & Block Distribution
          </h2>
          <div className="h-64">
            <ResponsiveContainer width="100%" height="100%">
              <BarChart data={blocksPerDayType}>
                <CartesianGrid strokeDasharray="3 3" stroke="#334155" />
                <XAxis dataKey="name" stroke="#94a3b8" />
                <YAxis stroke="#94a3b8" />
                <Tooltip 
                  contentStyle={{ backgroundColor: '#1e293b', border: 'none', borderRadius: '8px', color: '#f1f5f9' }}
                  itemStyle={{ color: '#60a5fa' }}
                />
                <Bar dataKey="value" fill="#3b82f6" radius={[4, 4, 0, 0]} />
              </BarChart>
            </ResponsiveContainer>
          </div>
        </div>

        {/* Deadhead Ratio */}
        <div className="bg-slate-800 p-6 rounded-2xl border border-slate-700 shadow-xl">
          <h2 className="text-xl font-semibold mb-6 flex items-center gap-2">
            <Navigation className="text-emerald-400" /> Deadhead Ratio
          </h2>
          <div className="h-64">
            <ResponsiveContainer width="100%" height="100%">
              <PieChart>
                <Pie
                  data={deadheadRatio}
                  cx="50%"
                  cy="50%"
                  innerRadius={60}
                  outerRadius={80}
                  paddingAngle={5}
                  dataKey="value"
                >
                  {deadheadRatio.map((_, index) => (
                    <Cell key={`cell-${index}`} fill={COLORS[index % COLORS.length]} />
                  ))}
                </Pie>
                <Tooltip 
                  contentStyle={{ backgroundColor: '#1e293b', border: 'none', borderRadius: '8px', color: '#f1f5f9' }}
                />
                <Legend verticalAlign="bottom" height={36}/>
              </PieChart>
            </ResponsiveContainer>
          </div>
        </div>

        {/* Data Quality Score */}
        <div className="bg-slate-800 p-6 rounded-2xl border border-slate-700 shadow-xl flex flex-col items-center">
          <h2 className="text-xl font-semibold mb-6 self-start flex items-center gap-2">
            <CheckCircle className="text-emerald-400" /> Data Quality Score
          </h2>
          <div className="relative h-64 w-full flex justify-center items-center">
             <ResponsiveContainer width="100%" height="100%">
              <PieChart>
                <Pie
                  data={qualityScore}
                  cx="50%"
                  cy="50%"
                  startAngle={180}
                  endAngle={0}
                  innerRadius={80}
                  outerRadius={100}
                  paddingAngle={0}
                  dataKey="value"
                >
                  <Cell fill="#10b981" />
                  <Cell fill="#334155" />
                </Pie>
              </PieChart>
            </ResponsiveContainer>
            <div className="absolute top-1/2 left-1/2 -translate-x-1/2 mt-4 text-center">
              <span className="text-4xl font-bold">{qualityScore[0].value.toFixed(1)}%</span>
              <p className="text-slate-400 text-sm">Integrity</p>
            </div>
          </div>
        </div>

        {/* Validation Summary */}
        <div className="bg-slate-800 p-6 rounded-2xl border border-slate-700 shadow-xl">
          <h2 className="text-xl font-semibold mb-6 flex items-center gap-2">
            <AlertTriangle className="text-amber-400" /> Critical Warnings
          </h2>
          <div className="space-y-4 max-h-64 overflow-y-auto pr-2 custom-scrollbar">
            {validationErrors.length > 0 ? (
              validationErrors.slice(0, 10).map((err, i) => (
                <div key={i} className="p-3 bg-slate-900/50 rounded-lg border-l-4 border-amber-500 text-sm">
                  <span className="font-bold text-slate-300">[{err.entity} {err.id}]</span> {err.message}
                </div>
              ))
            ) : (
              <div className="text-emerald-400 flex items-center gap-2">
                <CheckCircle size={20} /> All relational integrity checks passed.
              </div>
            )}
          </div>
        </div>
      </div>
    </div>
  );
};

interface StatsCardProps {
  icon: React.ReactNode;
  title: string;
  value: number;
}

const StatsCard: React.FC<StatsCardProps> = ({ icon, title, value }) => (
  <div className="bg-slate-800 p-6 rounded-2xl border border-slate-700 shadow-lg hover:border-slate-500 transition-colors">
    <div className="flex items-center gap-4 mb-2">
      <div className="p-2 bg-slate-900 rounded-lg">{icon}</div>
      <h3 className="text-slate-400 font-medium">{title}</h3>
    </div>
    <div className="text-3xl font-bold">{value.toLocaleString()}</div>
  </div>
);
