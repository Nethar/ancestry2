//! Návrhy obličejů na fotce: detektor YuNet (licence MIT, viz `LICENSE-YuNet.txt`)
//! počítaný vlastním malým interpretem sítě (`net.rs`), bez stahování a bez
//! dalších knihoven. Výsledek jsou jen návrhy; platí, až je uživatel potvrdí.

mod net;

use std::sync::OnceLock;

use serde::Serialize;

use super::faces::FaceRect;
use net::{Net, Tensor};

pub use net::NetError;

const MODEL: &[u8] = include_bytes!("yunet_2023mar.onnx");

/// Nejdelší strana obrázku, se kterou se počítá (větší obrázek zmenší okno).
pub const MAX_SIDE: u32 = 1024;
/// Nejnižší jistota návrhu (0–1).
const MIN_SCORE: f32 = 0.7;
/// Návrhy, které se překrývají víc, se sloučí do jistějšího.
const NMS_IOU: f32 = 0.3;
const MAX_FACES: usize = 60;

/// Navržený obličej.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct DetectedFace {
    pub rect: FaceRect,
    /// Jistota 0–1.
    pub score: f32,
}

fn net() -> Result<&'static Net, NetError> {
    static NET: OnceLock<Result<Net, String>> = OnceLock::new();
    NET.get_or_init(|| Net::from_onnx(MODEL).map_err(|e| e.0))
        .as_ref()
        .map_err(|e| NetError(e.clone()))
}

/// Najde obličeje v obrázku RGBA (`width` × `height`, 4 bajty na bod, po řádcích).
/// Obdélníky jsou zlomky rozměrů obrázku, seřazené zleva.
pub fn detect_faces(rgba: &[u8], width: u32, height: u32) -> Result<Vec<DetectedFace>, NetError> {
    let (w, h) = (width as usize, height as usize);
    if w == 0 || h == 0 || rgba.len() != w * h * 4 {
        return Err(NetError("chybná velikost obrázku".into()));
    }
    if w > 4 * MAX_SIDE as usize || h > 4 * MAX_SIDE as usize {
        return Err(NetError(
            "obrázek je pro hledání obličejů příliš velký".into(),
        ));
    }
    // síť chce rozměry dělitelné 32: doplní se černá vpravo a dole (jako v OpenCV)
    let pw = w.div_ceil(32) * 32;
    let ph = h.div_ceil(32) * 32;
    let mut data = vec![0f32; 3 * pw * ph];
    for y in 0..h {
        for x in 0..w {
            let p = &rgba[(y * w + x) * 4..][..3];
            let i = y * pw + x;
            // pořadí kanálů BGR, hodnoty 0–255
            data[i] = f32::from(p[2]);
            data[pw * ph + i] = f32::from(p[1]);
            data[2 * pw * ph + i] = f32::from(p[0]);
        }
    }
    let out = net()?.run(Tensor::new(vec![1, 3, ph, pw], data))?;
    let get = |name: &str| -> Result<&[f32], NetError> {
        out.get(name)
            .map(|t| t.data.as_slice())
            .ok_or_else(|| NetError(format!("model nevrátil {name}")))
    };
    let mut found = Vec::new();
    for stride in [8usize, 16, 32] {
        let cls = get(&format!("cls_{stride}"))?;
        let obj = get(&format!("obj_{stride}"))?;
        let bbox = get(&format!("bbox_{stride}"))?;
        let cols = pw / stride;
        let rows = ph / stride;
        if cls.len() < rows * cols || obj.len() < rows * cols || bbox.len() < rows * cols * 4 {
            return Err(NetError("model vrátil málo údajů".into()));
        }
        for r in 0..rows {
            for c in 0..cols {
                let i = r * cols + c;
                let score = (cls[i].clamp(0.0, 1.0) * obj[i].clamp(0.0, 1.0)).sqrt();
                if score < MIN_SCORE {
                    continue;
                }
                let b = &bbox[i * 4..][..4];
                let s = stride as f32;
                let cx = (c as f32 + b[0]) * s;
                let cy = (r as f32 + b[1]) * s;
                let bw = b[2].exp() * s;
                let bh = b[3].exp() * s;
                found.push((score, [cx - bw / 2.0, cy - bh / 2.0, bw, bh]));
            }
        }
    }
    found.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut kept: Vec<(f32, [f32; 4])> = Vec::new();
    for f in found {
        if kept.iter().all(|k| iou(&k.1, &f.1) <= NMS_IOU) {
            kept.push(f);
            if kept.len() >= MAX_FACES {
                break;
            }
        }
    }
    let (fw, fh) = (w as f64, h as f64);
    let mut faces: Vec<DetectedFace> = kept
        .into_iter()
        .filter_map(|(score, [x, y, bw, bh])| {
            let x1 = (f64::from(x) / fw).clamp(0.0, 1.0);
            let y1 = (f64::from(y) / fh).clamp(0.0, 1.0);
            let x2 = (f64::from(x + bw) / fw).clamp(0.0, 1.0);
            let y2 = (f64::from(y + bh) / fh).clamp(0.0, 1.0);
            (x2 > x1 && y2 > y1).then_some(DetectedFace {
                rect: FaceRect {
                    x: x1,
                    y: y1,
                    w: x2 - x1,
                    h: y2 - y1,
                },
                score,
            })
        })
        .collect();
    faces.sort_by(|a, b| a.rect.x.total_cmp(&b.rect.x));
    Ok(faces)
}

fn iou(a: &[f32; 4], b: &[f32; 4]) -> f32 {
    let x1 = a[0].max(b[0]);
    let y1 = a[1].max(b[1]);
    let x2 = (a[0] + a[2]).min(b[0] + b[2]);
    let y2 = (a[1] + a[3]).min(b[1] + b[3]);
    let inter = (x2 - x1).max(0.0) * (y2 - y1).max(0.0);
    let union = a[2] * a[3] + b[2] * b[3] - inter;
    if union <= 0.0 { 0.0 } else { inter / union }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_loads() {
        assert!(net().is_ok());
    }

    #[test]
    fn empty_image_has_no_faces() {
        let (w, h) = (100u32, 70u32);
        let rgba = vec![200u8; (w * h * 4) as usize];
        assert!(detect_faces(&rgba, w, h).unwrap().is_empty());
    }

    #[test]
    fn wrong_size_is_error() {
        assert!(detect_faces(&[0; 10], 3, 3).is_err());
    }
}
