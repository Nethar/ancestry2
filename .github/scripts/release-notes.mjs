// Poznámky k vydání z PR spojených mezi dvěma stavy main.
// Z popisu každého PR vezme větu za „Pro uživatele:“ (pravidlo z CLAUDE.md), jinak název PR.
// Změny jen webu, testů a sestavení se vynechají.
// Použití: node release-notes.mjs <od-sha nebo tag> <do-sha>   (GITHUB_REPOSITORY; GITHUB_TOKEN, jinak gh)
const [from, to] = process.argv.slice(2);
const repo = process.env.GITHUB_REPOSITORY;
const headers = {
  Authorization: `Bearer ${process.env.GITHUB_TOKEN}`,
  "X-GitHub-Api-Version": "2022-11-28",
  Accept: "application/vnd.github+json",
};
const api = async (path) => {
  // místně bez tokenu přes přihlášené gh
  if (!process.env.GITHUB_TOKEN) {
    const { execFileSync } = await import("node:child_process");
    return JSON.parse(execFileSync("gh", ["api", `repos/${repo}${path}`], { encoding: "utf8", maxBuffer: 1 << 26 }));
  }
  const res = await fetch(`https://api.github.com/repos/${repo}${path}`, { headers });
  if (!res.ok) throw new Error(`${path}: ${res.status} ${await res.text()}`);
  return res.json();
};

/** Věta pro uživatele z popisu PR, nebo null. */
export function userLine(body) {
  const m = (body ?? "").match(/Pro uživatele:\**\s*([^\n]+)/i);
  if (!m) return null;
  const line = m[1].replace(/^[*_\s]+/, "").trim().replace(/\s+/g, " ");
  // „zatím nic“, „nic nového“: PR bez viditelné změny
  return /^(zatím )?nic\b/i.test(line) ? "" : line;
}

const SKIP = /^(web|test|testy|ci|build|sestavení|příprava|funkce)\b|vyhrazené místo/i;

export async function notes(from, to) {
  const commits = from ? (await api(`/compare/${from}...${to}`)).commits : [];
  const seen = new Set();
  const lines = [];
  for (const c of commits) {
    for (const pr of await api(`/commits/${c.sha}/pulls`)) {
      if (!pr.merged_at || seen.has(pr.number)) continue;
      seen.add(pr.number);
      const line = userLine(pr.body) ?? (SKIP.test(pr.title) ? null : pr.title);
      if (line) lines.push(`- ${line[0].toUpperCase()}${line.slice(1).replace(/\.$/, "")} (#${pr.number})`);
    }
  }
  return lines;
}

if (import.meta.url === `file://${process.argv[1]}`) {
  const lines = await notes(from, to);
  console.log(lines.length ? lines.join("\n") : "- drobné opravy a vylepšení");
}
