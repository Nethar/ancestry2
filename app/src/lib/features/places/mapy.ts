// Odkaz na místo v mapách Mapy.com (dokumentované URL: developer.mapy.com).

export function mapyUrl(place: { name: string; lat: number | null; lon: number | null; parents?: string[] }): string {
  if (place.lat !== null && place.lon !== null) {
    const c = `${place.lon.toFixed(6)},${place.lat.toFixed(6)}`;
    return `https://mapy.com/fnc/v1/showmap?center=${c}&zoom=15&marker=true`;
  }
  // bez souřadnic hledat podle názvu, s nadřazeným místem kvůli stejnojmenným obcím
  const query = [place.name, ...(place.parents ?? []).slice(0, 2)].join(", ");
  return `https://mapy.com/fnc/v1/search?query=${encodeURIComponent(query)}`;
}
