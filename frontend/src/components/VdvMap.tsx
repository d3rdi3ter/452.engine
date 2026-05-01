import React from 'react';
import Map, { Source, Layer, NavigationControl, Marker } from 'react-map-gl/maplibre';
import 'maplibre-gl/dist/maplibre-gl.css';
import { MapPin } from 'lucide-react';
import type { LngLat } from '../utils/geo_utils';

interface VdvMapProps {
  lineString?: any;
  markers?: (LngLat & { name: string; id: string | number })[];
}

const MAP_STYLE = "https://demotiles.maplibre.org/style.json";

export const VdvMap: React.FC<VdvMapProps> = ({ lineString, markers = [] }) => {
  return (
    <div className="w-full h-full rounded-2xl overflow-hidden border border-slate-800 shadow-2xl relative">
      <Map
        initialViewState={{
          longitude: 10.0,
          latitude: 51.0,
          zoom: 5
        }}
        mapStyle={MAP_STYLE}
        style={{ width: '100%', height: '100%' }}
      >
        <NavigationControl position="top-right" />

        {/* Route Line */}
        {lineString && (
          <Source id="route-source" type="geojson" data={lineString}>
            <Layer
              id="route-layer"
              type="line"
              paint={{
                'line-color': '#3b82f6',
                'line-width': 4,
                'line-cap': 'round',
                'line-join': 'round'
              }}
            />
          </Source>
        )}

        {/* Markers for Stops */}
        {markers.map((m) => (
          <Marker 
            key={m.id} 
            longitude={m.lng} 
            latitude={m.lat} 
            anchor="bottom"
          >
            <div className="group relative flex flex-col items-center">
              <div className="bg-slate-900 text-white text-[10px] px-1.5 py-0.5 rounded opacity-0 group-hover:opacity-100 transition-opacity absolute -top-8 whitespace-nowrap shadow-xl border border-slate-700 pointer-events-none">
                {m.name}
              </div>
              <MapPin className="text-rose-500 fill-rose-500/20 drop-shadow-lg" size={24} />
            </div>
          </Marker>
        ))}
      </Map>
    </div>
  );
};
