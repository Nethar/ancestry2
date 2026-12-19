//! Obličeje osob na fotkách: obdélník na fotce u přiřazení fotky osobě
//! (`media_link.face_*`, zlomky šířky a výšky obrázku). Označením obličeje se
//! fotka zároveň přiřadí osobě, takže se ukáže v jejích médiích.

use serde::{Deserialize, Serialize};

use super::MediaId;
use crate::card::PersonRef;
use crate::model::PersonId;
use crate::store::{Store, StoreError};

/// Obdélník obličeje; souřadnice jsou zlomky rozměrů obrázku (0–1).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FaceRect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl FaceRect {
    /// Obdélník oříznutý do obrázku; `None`, když je prázdný.
    fn clamped(self) -> Option<FaceRect> {
        let ok = |v: f64| v.is_finite();
        if !(ok(self.x) && ok(self.y) && ok(self.w) && ok(self.h)) {
            return None;
        }
        let inside =
            self.x >= 0.0 && self.y >= 0.0 && self.x + self.w <= 1.0 && self.y + self.h <= 1.0;
        if inside {
            return (self.w > 0.001 && self.h > 0.001).then_some(self);
        }
        let x0 = self.x.clamp(0.0, 1.0);
        let y0 = self.y.clamp(0.0, 1.0);
        let x1 = (self.x + self.w).clamp(0.0, 1.0);
        let y1 = (self.y + self.h).clamp(0.0, 1.0);
        (x1 - x0 > 0.001 && y1 - y0 > 0.001).then_some(FaceRect {
            x: x0,
            y: y0,
            w: x1 - x0,
            h: y1 - y0,
        })
    }
}

/// Označený obličej na fotce.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FaceTag {
    pub person: PersonRef,
    pub rect: FaceRect,
}

impl Store {
    /// Označené obličeje na fotce, zleva doprava.
    pub fn media_faces(&self, media: MediaId) -> Result<Vec<FaceTag>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT person_id, face_x, face_y, face_w, face_h FROM media_link
             WHERE media_id = ?1 AND face_x IS NOT NULL ORDER BY face_x",
        )?;
        let rows = stmt
            .query_map([media], |r| {
                Ok((
                    r.get::<_, PersonId>(0)?,
                    FaceRect {
                        x: r.get(1)?,
                        y: r.get(2)?,
                        w: r.get(3)?,
                        h: r.get(4)?,
                    },
                ))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        let mut out = Vec::with_capacity(rows.len());
        for (person, rect) in rows {
            if let Some(person) = self.person_ref(person)? {
                out.push(FaceTag { person, rect });
            }
        }
        Ok(out)
    }

    /// Označí obličej osoby na fotce (a fotku jí přiřadí), nebo s `None` označení
    /// zruší; fotka osobě zůstane přiřazená.
    pub fn set_media_face(
        &mut self,
        media: MediaId,
        person: PersonId,
        rect: Option<FaceRect>,
    ) -> Result<(), StoreError> {
        let (kind, title) = self.media_label(media)?;
        let name = self.person_label(person);
        let rect = rect.and_then(FaceRect::clamped);
        let label = match rect {
            Some(_) => tr!(
                "history.face_tag",
                what = format!("{kind}{title}"),
                name = name
            ),
            None => tr!(
                "history.face_untag",
                what = format!("{kind}{title}"),
                name = name
            ),
        };
        self.edit(&label, |c| {
            if rect.is_some() {
                super::link(c, media, person)?;
            }
            let (x, y, w, h) = match rect {
                Some(r) => (Some(r.x), Some(r.y), Some(r.w), Some(r.h)),
                None => (None, None, None, None),
            };
            c.execute(
                "UPDATE media_link SET face_x = ?3, face_y = ?4, face_w = ?5, face_h = ?6
                 WHERE media_id = ?1 AND person_id = ?2",
                rusqlite::params![media, person, x, y, w, h],
            )?;
            Ok(())
        })
    }
}
