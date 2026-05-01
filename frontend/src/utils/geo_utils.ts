/**
 * Converts VDV coordinate format (gggmmssnnn) to decimal degrees.
 * ggg: degrees, mm: minutes, ss: seconds, nnn: fractions of seconds
 */
export function vdvToDecimal(val: number | undefined): number | undefined {
  if (val === undefined || val === 0) return undefined;
  
  const sign = val < 0 ? -1 : 1;
  const absVal = Math.abs(val);
  
  // Format is usually 10 digits: GGGMMSSNNN
  // But could be less if leading zeros are omitted in the number
  const s = absVal.toString().padStart(10, '0');
  
  const g = parseInt(s.substring(0, 3));
  const m = parseInt(s.substring(3, 5));
  const s_sec = parseInt(s.substring(5, 7));
  const n = parseInt(s.substring(7, 10));
  
  const decimal = sign * (g + m / 60 + (s_sec + n / 1000) / 3600);
  return decimal;
}

export interface LngLat {
  lng: number;
  lat: number;
}

/**
 * Returns a GeoJSON LineString for a list of coordinates
 */
export function toLineString(coords: LngLat[]): any {
  return {
    type: 'Feature',
    properties: {},
    geometry: {
      type: 'LineString',
      coordinates: coords.map(c => [c.lng, c.lat])
    }
  };
}

/**
 * Returns GeoJSON Points for stops
 */
export function toPoints(coords: (LngLat & { name: string })[]): any {
  return {
    type: 'FeatureCollection',
    features: coords.map(c => ({
      type: 'Feature',
      properties: { name: c.name },
      geometry: {
        type: 'Point',
        coordinates: [c.lng, c.lat]
      }
    }))
  };
}
