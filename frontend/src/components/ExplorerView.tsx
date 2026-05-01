import React, { useState, useMemo } from 'react';
import { VdvMap } from './VdvMap';
import type { VdvDataset, Journey } from '../types/vdv';
import { vdvToDecimal, toLineString } from '../utils/geo_utils';
import type { LngLat } from '../utils/geo_utils';
import { Activity, Box, Search, ChevronRight } from 'lucide-react';

interface ExplorerViewProps {
  dataset: VdvDataset;
}

export const ExplorerView: React.FC<ExplorerViewProps> = ({ dataset }) => {
  const [tab, setTab] = useState<'journeys' | 'blocks'>('journeys');
  const [selectedId, setSelectedId] = useState<number | null>(null);
  const [searchTerm, setSearchTerm] = useState("");

  // Filtered lists
  const filteredJourneys = useMemo(() => 
    dataset.journeys.filter(j => j.frt_fid.toString().includes(searchTerm) || j.li_nr.toString().includes(searchTerm))
  , [dataset.journeys, searchTerm]);

  const filteredBlocks = useMemo(() => 
    dataset.blocks.filter(b => b.um_uid.toString().includes(searchTerm))
  , [dataset.blocks, searchTerm]);

  // Derived Geometry
  const mapData = useMemo(() => {
    if (!selectedId) return { line: null, markers: [] };

    const coords: LngLat[] = [];
    const markers: (LngLat & { name: string; id: string | number })[] = [];

    if (tab === 'journeys') {
      const journey = dataset.journeys.find(j => j.frt_fid === selectedId);
      if (journey) {
        // Get route sequence for this journey
        // Note: Real logic would find the route variant first. For now, we take all points for this line.
        const sequence = dataset.route_sequences
          .filter(rs => rs.li_nr === journey.li_nr)
          .sort((a, b) => a.li_lfd_nr - b.li_lfd_nr);

        sequence.forEach(rs => {
          const stop = dataset.stops.find(s => s.ort_nr === rs.ort_nr);
          if (stop) {
            const lng = vdvToDecimal(stop.ort_pos_laenge);
            const lat = vdvToDecimal(stop.ort_pos_breite);
            if (lng && lat) {
              const point = { lng, lat };
              coords.push(point);
              markers.push({ ...point, name: stop.ort_name, id: `s-${stop.ort_nr}-${rs.li_lfd_nr}` });
            }
          }
        });
      }
    } else {
      const block = dataset.blocks.find(b => b.um_uid === selectedId);
      if (block) {
        // Collect all journeys in this block
        const blockJourneys = dataset.journeys
          .filter(j => j.um_uid === block.um_uid)
          .sort((a, b) => a.frt_start - b.frt_start);

        blockJourneys.forEach(journey => {
           const sequence = dataset.route_sequences
            .filter(rs => rs.li_nr === journey.li_nr)
            .sort((a, b) => a.li_lfd_nr - b.li_lfd_nr);
          
          sequence.forEach(rs => {
            const stop = dataset.stops.find(s => s.ort_nr === rs.ort_nr);
            if (stop) {
              const lng = vdvToDecimal(stop.ort_pos_laenge);
              const lat = vdvToDecimal(stop.ort_pos_breite);
              if (lng && lat) {
                coords.push({ lng, lat });
              }
            }
          });
        });
      }
    }

    return {
      line: coords.length > 1 ? toLineString(coords) : null,
      markers
    };
  }, [dataset, selectedId, tab]);

  return (
    <div className="flex h-screen bg-slate-950 overflow-hidden">
      {/* Sidebar */}
      <div className="w-96 border-r border-slate-800 flex flex-col shadow-2xl z-10 bg-slate-900/50 backdrop-blur-xl">
        <div className="p-6 border-b border-slate-800">
          <div className="flex gap-2 p-1 bg-slate-950 rounded-xl mb-4">
            <button 
              onClick={() => { setTab('journeys'); setSelectedId(null); }}
              className={`flex-1 flex items-center justify-center gap-2 py-2 rounded-lg text-sm font-bold transition-all ${tab === 'journeys' ? 'bg-blue-600 text-white shadow-lg shadow-blue-900/20' : 'text-slate-500 hover:text-slate-300'}`}
            >
              <Activity size={16} /> Journeys
            </button>
            <button 
              onClick={() => { setTab('blocks'); setSelectedId(null); }}
              className={`flex-1 flex items-center justify-center gap-2 py-2 rounded-lg text-sm font-bold transition-all ${tab === 'blocks' ? 'bg-emerald-600 text-white shadow-lg shadow-emerald-900/20' : 'text-slate-500 hover:text-slate-300'}`}
            >
              <Box size={16} /> Blocks
            </button>
          </div>
          
          <div className="relative">
            <Search className="absolute left-3 top-2.5 text-slate-600" size={18} />
            <input 
              type="text" 
              placeholder={`Search ${tab}...`}
              value={searchTerm}
              onChange={(e) => setSearchTerm(e.target.value)}
              className="w-full bg-slate-950 border border-slate-700 rounded-lg pl-10 pr-4 py-2 text-sm focus:border-blue-500 outline-none"
            />
          </div>
        </div>

        <div className="flex-1 overflow-y-auto custom-scrollbar p-4 space-y-2">
          {tab === 'journeys' ? (
            filteredJourneys.map(j => (
              <ListItem 
                key={j.frt_fid}
                active={selectedId === j.frt_fid}
                onClick={() => setSelectedId(j.frt_fid)}
                title={`Journey #${j.frt_fid}`}
                subtitle={`Line ${j.li_nr} • ${formatTime(j.frt_start)}`}
                icon={<Activity className="text-blue-400" size={16} />}
              />
            ))
          ) : (
            filteredBlocks.map(b => (
              <ListItem 
                key={b.um_uid}
                active={selectedId === b.um_uid}
                onClick={() => setSelectedId(b.um_uid)}
                title={`Block #${b.um_uid}`}
                subtitle={`Day Type ${b.tagesart_nr}`}
                icon={<Box className="text-emerald-400" size={16} />}
              />
            ))
          )}
        </div>
      </div>

      {/* Map Area */}
      <div className="flex-1 p-6 flex flex-col gap-4">
        <header className="flex justify-between items-center px-2">
          <div>
            <h2 className="text-xl font-bold text-white">Geographic Explorer</h2>
            <p className="text-slate-500 text-sm">Visualizing topological relations on WebGL Map</p>
          </div>
          {selectedId && (
            <div className="bg-blue-900/20 border border-blue-800/50 px-4 py-1.5 rounded-full text-blue-400 text-xs font-bold animate-fade-in">
              Active Selection: {tab === 'journeys' ? 'Journey' : 'Block'} #{selectedId}
            </div>
          )}
        </header>
        <VdvMap lineString={mapData.line} markers={mapData.markers} />
      </div>
    </div>
  );
};

const ListItem = ({ active, onClick, title, subtitle, icon }: any) => (
  <button 
    onClick={onClick}
    className={`w-full text-left p-4 rounded-xl border transition-all flex items-center justify-between group ${active ? 'bg-blue-600 border-blue-500 shadow-lg' : 'bg-slate-900 border-slate-800 hover:border-slate-600'}`}
  >
    <div className="flex items-center gap-4">
      <div className={`p-2 rounded-lg ${active ? 'bg-blue-500' : 'bg-slate-950 group-hover:bg-slate-800'}`}>
        {icon}
      </div>
      <div>
        <div className={`font-bold text-sm ${active ? 'text-white' : 'text-slate-200'}`}>{title}</div>
        <div className={`text-xs ${active ? 'text-blue-100' : 'text-slate-500'}`}>{subtitle}</div>
      </div>
    </div>
    <ChevronRight className={active ? 'text-blue-200' : 'text-slate-700 group-hover:text-slate-400'} size={18} />
  </button>
);

const formatTime = (seconds: number) => {
  const h = Math.floor(seconds / 3600);
  const m = Math.floor((seconds % 3600) / 60);
  return `${h.toString().padStart(2, '0')}:${m.toString().padStart(2, '0')}`;
};
