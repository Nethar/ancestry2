// Odkazy ke stažení z GitHub Releases: poslední vydaná verze a testovací verze (nightly).
(async function () {
  const box = document.getElementById("downloads");
  const info = document.getElementById("release-info");
  const releasesPage = "https://github.com/nethar/ancestry2/releases";

  const KINDS = [
    { os: "Windows", test: /-setup\.exe$/i, label: "Instalátor pro Windows 10 a 11 (64bit)" },
    { os: "macOS", test: /aarch64\.dmg$/i, label: "Mac s procesorem Apple (M1 a novější)" },
    { os: "macOS", test: /x64\.dmg$/i, label: "Mac s procesorem Intel" },
    { os: "Linux", test: /\.AppImage$/i, label: "AppImage (většina distribucí)" },
    { os: "Linux", test: /\.deb$/i, label: "Balíček .deb (Debian, Ubuntu, Mint)" },
    { os: "Linux", test: /\.rpm$/i, label: "Balíček .rpm (Fedora, openSUSE)" },
  ];

  function fallback(text) {
    box.innerHTML = "";
    const p = document.createElement("p");
    p.innerHTML = `${text} Všechny verze najdete na <a href="${releasesPage}">stránce vydání na GitHubu</a>.`;
    box.append(p);
  }

  let releases;
  try {
    const res = await fetch("https://api.github.com/repos/nethar/ancestry2/releases?per_page=20");
    if (!res.ok) throw new Error(res.status);
    releases = await res.json();
  } catch {
    fallback("Odkazy se nepodařilo načíst.");
    return;
  }
  const usable = releases.filter((r) => !r.draft && r.assets.some((a) => KINDS.some((k) => k.test.test(a.name))));
  const release = usable.find((r) => r.tag_name !== "nightly") ?? usable.find((r) => r.tag_name === "nightly");
  if (!release) {
    fallback("Zatím není k dispozici žádná verze ke stažení.");
    return;
  }

  box.innerHTML = "";
  for (const os of ["Windows", "macOS", "Linux"]) {
    const items = KINDS.filter((k) => k.os === os)
      .map((k) => ({ kind: k, asset: release.assets.find((a) => k.test.test(a.name)) }))
      .filter((x) => x.asset);
    if (!items.length) continue;
    const div = document.createElement("div");
    div.className = "download";
    div.innerHTML = `<h3>${os}</h3><ul></ul>`;
    const ul = div.querySelector("ul");
    for (const { kind, asset } of items) {
      const li = document.createElement("li");
      const a = document.createElement("a");
      a.href = asset.browser_download_url;
      a.textContent = kind.label;
      li.append(a, ` (${Math.round(asset.size / 1e6)} MB)`);
      ul.append(li);
    }
    box.append(div);
  }
  const date = new Date(release.published_at || release.created_at).toLocaleDateString("cs-CZ");
  info.textContent =
    release.tag_name === "nightly"
      ? `Testovací verze sestavená ${date} z posledního stavu vývoje.`
      : `Verze ${release.tag_name.replace(/^v/, "")} ze dne ${date}.`;
  const nightly = usable.find((r) => r.tag_name === "nightly");
  if (nightly && nightly !== release) {
    const a = document.createElement("a");
    a.href = nightly.html_url;
    a.textContent = "testovací verze z posledního vývoje";
    info.append(" Pro odvážné je k dispozici i ", a, ".");
  }
})();
