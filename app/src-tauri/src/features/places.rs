//! Místa: Správa míst (údaje, další názvy, sloučení variant, mazání) a mapa.

use ancestry_core::places::{PlaceData, PlaceInfo, PlaceUse};
use tauri::State;

use crate::{AppState, Edited, UiError, mutate, read_tree};

/// Všechna místa rodokmenu s údaji a počtem použití.
#[tauri::command]
pub(crate) fn places_overview(state: State<AppState>) -> Result<Vec<PlaceInfo>, UiError> {
    read_tree(&state, |s| s.places_overview())
}

/// Osoby a události, u kterých je místo.
#[tauri::command]
pub(crate) fn place_uses(place: i64, state: State<AppState>) -> Result<Vec<PlaceUse>, UiError> {
    read_tree(&state, |s| s.place_uses(place))
}

/// Skupiny pravděpodobných variant téhož místa.
#[tauri::command]
pub(crate) fn place_variants(state: State<AppState>) -> Result<Vec<Vec<i64>>, UiError> {
    read_tree(&state, |s| s.place_variants())
}

/// Uloží údaje místa; vrátí nový přehled míst.
#[tauri::command]
pub(crate) fn place_update(
    id: i64,
    data: PlaceData,
    state: State<AppState>,
) -> Result<Edited<Vec<PlaceInfo>>, UiError> {
    mutate(&state, |s| {
        s.update_place(id, &data)?;
        s.places_overview()
    })
}

/// Založí místo bez události (např. nadřazený kraj).
#[tauri::command]
pub(crate) fn place_add(
    data: PlaceData,
    state: State<AppState>,
) -> Result<Edited<Vec<PlaceInfo>>, UiError> {
    mutate(&state, |s| {
        s.add_place(&data)?;
        s.places_overview()
    })
}

/// Sloučí varianty do jednoho místa.
#[tauri::command]
pub(crate) fn place_merge(
    target: i64,
    others: Vec<i64>,
    state: State<AppState>,
) -> Result<Edited<Vec<PlaceInfo>>, UiError> {
    mutate(&state, |s| {
        s.merge_places(target, &others)?;
        s.places_overview()
    })
}

/// Smaže nepoužité místo.
#[tauri::command]
pub(crate) fn place_delete(
    id: i64,
    state: State<AppState>,
) -> Result<Edited<Vec<PlaceInfo>>, UiError> {
    mutate(&state, |s| {
        s.delete_place(id)?;
        s.places_overview()
    })
}

/// Hledání v přibaleném seznamu obcí ČR a SR (souřadnice bez internetu).
#[tauri::command]
pub(crate) fn place_lookup(query: String) -> Vec<ancestry_core::places::gazetteer::GazetteerHit> {
    ancestry_core::places::gazetteer::lookup(&query, 12)
}

/// Návrhy souřadnic pro místa bez souřadnic.
#[tauri::command]
pub(crate) fn place_coord_proposals(
    state: State<AppState>,
) -> Result<Vec<ancestry_core::places::gazetteer::CoordinateProposal>, UiError> {
    read_tree(&state, |s| s.coordinate_proposals())
}

/// Doplní souřadnice vybraným místům (id, šířka, délka, druh) jedním krokem.
#[tauri::command]
pub(crate) fn place_set_coords(
    items: Vec<(i64, f64, f64, String)>,
    state: State<AppState>,
) -> Result<Edited<Vec<PlaceInfo>>, UiError> {
    mutate(&state, |s| {
        s.set_place_coordinates(&items)?;
        s.places_overview()
    })
}

/// Mapa: místa se souřadnicemi a stěhování vybraných osob (`None` = všech).
#[tauri::command]
pub(crate) fn map_data(
    persons: Option<Vec<i64>>,
    kinds: Option<Vec<String>>,
    state: State<AppState>,
) -> Result<ancestry_core::places::MapData, UiError> {
    read_tree(&state, |s| s.map_data(persons.as_deref(), kinds.as_deref()))
}

/// Jak dlouho platí dlaždice v mezipaměti, než se zkusí stáhnout znovu.
const TILE_MAX_AGE: std::time::Duration = std::time::Duration::from_secs(30 * 24 * 3600);

/// Protokol `maptile://localhost/<z>-<x>-<y>`: dlaždice OpenStreetMap. Stahuje se jen
/// obrázek mapy podle čísla dlaždice (nic z rodokmenu) a ukládá se do mezipaměti
/// programu, takže prohlédnuté oblasti fungují i bez internetu.
pub(crate) fn tile_protocol(
    ctx: tauri::UriSchemeContext<'_, tauri::Wry>,
    request: tauri::http::Request<Vec<u8>>,
    responder: tauri::UriSchemeResponder,
) {
    use tauri::Manager;
    let path = request.uri().path().trim_start_matches('/').to_string();
    let cache = ctx.app_handle().path().app_cache_dir().ok();
    tauri::async_runtime::spawn(async move {
        let response = match parse_tile(&path) {
            Some((z, x, y)) => tile_response(cache, z, x, y).await,
            None => None,
        };
        let response = response.unwrap_or_else(|| {
            tauri::http::Response::builder()
                .status(404)
                .body(Vec::new())
                .expect("odpověď")
        });
        responder.respond(response);
    });
}

fn parse_tile(path: &str) -> Option<(u8, u32, u32)> {
    let mut parts = path.split('-');
    let z: u8 = parts.next()?.parse().ok()?;
    let x: u32 = parts.next()?.parse().ok()?;
    let y: u32 = parts.next()?.parse().ok()?;
    let n = 1u32.checked_shl(z as u32)?;
    (z <= 19 && x < n && y < n && parts.next().is_none()).then_some((z, x, y))
}

async fn tile_response(
    cache: Option<std::path::PathBuf>,
    z: u8,
    x: u32,
    y: u32,
) -> Option<tauri::http::Response<Vec<u8>>> {
    let file = cache.map(|c| {
        c.join("tiles")
            .join(z.to_string())
            .join(x.to_string())
            .join(format!("{y}.png"))
    });
    let cached = file.as_ref().and_then(|f| {
        let age = std::fs::metadata(f)
            .ok()?
            .modified()
            .ok()?
            .elapsed()
            .unwrap_or_default();
        Some((std::fs::read(f).ok()?, age < TILE_MAX_AGE))
    });
    let bytes = match cached {
        Some((bytes, true)) => bytes,
        stale => match download_tile(z, x, y).await {
            Some(bytes) => {
                if let Some(f) = &file
                    && let Some(dir) = f.parent()
                    && std::fs::create_dir_all(dir).is_ok()
                {
                    let tmp = f.with_extension("part");
                    if std::fs::write(&tmp, &bytes).is_ok() {
                        let _ = std::fs::rename(&tmp, f);
                    }
                }
                bytes
            }
            None => stale?.0,
        },
    };
    tauri::http::Response::builder()
        .header("Content-Type", "image/png")
        .header("Cache-Control", "max-age=86400")
        // dlaždice kreslí i plátno videa z rodokmenu
        .header("Access-Control-Allow-Origin", "*")
        .body(bytes)
        .ok()
}

async fn download_tile(z: u8, x: u32, y: u32) -> Option<Vec<u8>> {
    use std::sync::OnceLock;
    static CLIENT: OnceLock<Option<reqwest::Client>> = OnceLock::new();
    let client = CLIENT
        .get_or_init(|| {
            if rustls::crypto::CryptoProvider::get_default().is_none() {
                // stejný poskytovatel jako tauri-plugin-updater (ring)
                #[allow(deprecated)]
                let _ = rustls::crypto::ring::default_provider().install_default();
            }
            reqwest::Client::builder()
                .user_agent(concat!(
                    "Ancestry/",
                    env!("CARGO_PKG_VERSION"),
                    " (genealogy desktop app; +https://github.com/nethar/atavia)"
                ))
                .timeout(std::time::Duration::from_secs(15))
                .build()
                .ok()
        })
        .as_ref()?;
    let url = format!("https://tile.openstreetmap.org/{z}/{x}/{y}.png");
    let response = client.get(url).send().await.ok()?;
    if !response.status().is_success() {
        return None;
    }
    response.bytes().await.ok().map(|b| b.to_vec())
}
