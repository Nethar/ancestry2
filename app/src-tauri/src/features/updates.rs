//! Průběžná kontrola nové verze během práce (jednou za hodinu).
//!
//! Při spuštění se program ptá na `latest.json` (podle `tauri.conf.json`) a počet jeho
//! stažení na GitHubu slouží ve statistikách jako počet spuštění. Hodinová kontrola se proto
//! ptá na stejný obsah pod jiným jménem (`latest-hourly.json`), aby spuštění nezkreslovala.
//! Výsledek předá rozhraní ve stejném tvaru jako `check()` pluginu updater, takže tlačítko
//! „Aktualizovat“ a instalace fungují stejně jako po spuštění.

use serde::Serialize;
use tauri::{Manager, Runtime, Url, Webview};
use tauri_plugin_updater::UpdaterExt;

/// Adresa souboru pro hodinovou kontrolu (sestavuje ho `.github/scripts/latest-json.mjs`).
pub const HOURLY_ENDPOINT: &str =
    "https://github.com/nethar/atavia/releases/download/nightly/latest-hourly.json";

/// Stejné údaje, jaké vrací `check()` pluginu updater (`UpdateMetadata` v JS).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateMetadata {
    rid: tauri::ResourceId,
    current_version: String,
    version: String,
    date: Option<String>,
    body: Option<String>,
    raw_json: serde_json::Value,
}

/// Zjistí, jestli nevyšla nová verze; bez připojení vrátí chybu, kterou rozhraní tiše přejde.
#[tauri::command]
pub async fn update_check_hourly<R: Runtime>(
    webview: Webview<R>,
) -> Result<Option<UpdateMetadata>, String> {
    let url = Url::parse(HOURLY_ENDPOINT).map_err(|e| e.to_string())?;
    let updater = webview
        .updater_builder()
        .endpoints(vec![url])
        .and_then(|b| b.build())
        .map_err(|e| e.to_string())?;
    let Some(update) = updater.check().await.map_err(|e| e.to_string())? else {
        return Ok(None);
    };
    // datum vydání ve stejném tvaru, jak je v souboru (RFC 3339)
    let date = update.raw_json["pub_date"].as_str().map(str::to_owned);
    Ok(Some(UpdateMetadata {
        current_version: update.current_version.clone(),
        version: update.version.clone(),
        date,
        body: update.body.clone(),
        raw_json: update.raw_json.clone(),
        // plugin si aktualizaci najde podle čísla v tabulce zdrojů okna (downloadAndInstall)
        rid: webview.resources_table().add(update),
    }))
}
