// Naposledy otevřené rodokmeny (pamatuje si je aplikace, ne soubor).
export interface RecentFile {
  path: string;
  name: string;
}

const KEY = "recentFiles";
const AUTO_KEY = "openLastOnStart";
const MAX = 8;

export function recentFiles(): RecentFile[] {
  try {
    const list = JSON.parse(localStorage.getItem(KEY) ?? "[]");
    return Array.isArray(list) ? list.filter((f) => typeof f?.path === "string") : [];
  } catch {
    return [];
  }
}

export function rememberFile(path: string, name: string): RecentFile[] {
  const list = [{ path, name }, ...recentFiles().filter((f) => f.path !== path)].slice(0, MAX);
  localStorage.setItem(KEY, JSON.stringify(list));
  return list;
}

export function forgetFile(path: string): RecentFile[] {
  const list = recentFiles().filter((f) => f.path !== path);
  localStorage.setItem(KEY, JSON.stringify(list));
  return list;
}

/** Otevřít po spuštění poslední rodokmen (výchozí ano). */
export function openLastOnStart(): boolean {
  return localStorage.getItem(AUTO_KEY) !== "false";
}

export function setOpenLastOnStart(on: boolean) {
  localStorage.setItem(AUTO_KEY, on ? "true" : "false");
}

/** Název souboru z cesty (pro Windows i ostatní systémy). */
export function fileName(path: string): string {
  return path.split(/[\\/]/).pop() ?? path;
}
