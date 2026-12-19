// Obličeje osob na fotce (příkazy `media_faces`, `media_set_face`).
import { invoke } from "@tauri-apps/api/core";
import type { Edited, PersonRef } from "$lib/types";

/** Rámeček obličeje jako zlomky šířky a výšky obrázku (0–1). */
export interface FaceRect {
  x: number;
  y: number;
  w: number;
  h: number;
}

export interface FaceTag {
  person: PersonRef;
  rect: FaceRect;
}

export const faces = {
  list: (media: number) => invoke<FaceTag[]>("media_faces", { media }),
  set: (media: number, person: number, rect: FaceRect | null) =>
    invoke<Edited<null>>("media_set_face", { media, person, rect }),
};

/** Nejmenší rámeček (zlomek strany), menší tah se bere jako kliknutí. */
export const MIN_SIZE = 0.02;

/** Rámeček ze dvou bodů tahu, oříznutý na obrázek. */
export function rectFrom(ax: number, ay: number, bx: number, by: number): FaceRect {
  const clamp = (v: number) => Math.min(1, Math.max(0, v));
  const x1 = clamp(Math.min(ax, bx));
  const y1 = clamp(Math.min(ay, by));
  const x2 = clamp(Math.max(ax, bx));
  const y2 = clamp(Math.max(ay, by));
  return { x: x1, y: y1, w: x2 - x1, h: y2 - y1 };
}
