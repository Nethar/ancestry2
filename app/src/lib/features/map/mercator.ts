// Webová Mercatorova projekce (jako mapy OpenStreetMap) v pixelech pro danou úroveň přiblížení.

export const TILE = 256;
export const MIN_ZOOM = 2;
export const MAX_ZOOM = 17;

/** Zeměpisné souřadnice → pixely světa na úrovni z. */
export function project(lat: number, lon: number, z: number): [number, number] {
  const size = TILE * 2 ** z;
  const s = Math.sin((Math.max(-85, Math.min(85, lat)) * Math.PI) / 180);
  return [((lon + 180) / 360) * size, (0.5 - Math.log((1 + s) / (1 - s)) / (4 * Math.PI)) * size];
}

/** Pixely světa na úrovni z → zeměpisné souřadnice. */
export function unproject(x: number, y: number, z: number): [number, number] {
  const size = TILE * 2 ** z;
  const lon = (x / size) * 360 - 180;
  const n = Math.PI - (2 * Math.PI * y) / size;
  const lat = (180 / Math.PI) * Math.atan(0.5 * (Math.exp(n) - Math.exp(-n)));
  return [lat, lon];
}

/** Největší přiblížení, při kterém se body vejdou do okna w × h (s okrajem). */
export function fitZoom(points: [number, number][], w: number, h: number, pad = 40): number {
  if (points.length < 2) return 12;
  for (let z = MAX_ZOOM - 4; z > MIN_ZOOM; z--) {
    const px = points.map(([lat, lon]) => project(lat, lon, z));
    const xs = px.map((p) => p[0]);
    const ys = px.map((p) => p[1]);
    if (Math.max(...xs) - Math.min(...xs) <= w - 2 * pad && Math.max(...ys) - Math.min(...ys) <= h - 2 * pad) return z;
  }
  return MIN_ZOOM;
}

/** Střed obalového obdélníku bodů. */
export function center(points: [number, number][]): [number, number] {
  if (!points.length) return [49.8, 15.5];
  const lats = points.map((p) => p[0]);
  const lons = points.map((p) => p[1]);
  return [(Math.min(...lats) + Math.max(...lats)) / 2, (Math.min(...lons) + Math.max(...lons)) / 2];
}
