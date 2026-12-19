// Hudba k videu: krátká skladba se vygeneruje přímo v programu (Web Audio, bez
// hudebních souborů a knihoven), takže nezabere žádné místo a je bez autorských práv.
// Skladba je vždy stejná (žádná náhoda), takže video jde zopakovat.
import type { Music } from "./types";

const RATE = 44100;
const hz = (midi: number) => 440 * Math.pow(2, (midi - 69) / 12);

type Ctx = OfflineAudioContext;

/** Jeden tón s obálkou: rychlý náběh a doznívání. */
function tone(
  c: Ctx,
  out: AudioNode,
  at: number,
  midi: number,
  len: number,
  gain: number,
  type: OscillatorType,
  attack = 0.01,
  harmonics: [number, number][] = [],
) {
  const env = c.createGain();
  env.gain.setValueAtTime(0, at);
  env.gain.linearRampToValueAtTime(gain, at + attack);
  env.gain.exponentialRampToValueAtTime(0.0001, at + len);
  env.connect(out);
  for (const [mul, g] of [[1, 1] as [number, number], ...harmonics]) {
    const o = c.createOscillator();
    o.type = type;
    o.frequency.value = hz(midi) * mul;
    const gg = c.createGain();
    gg.gain.value = g;
    o.connect(gg).connect(env);
    o.start(at);
    o.stop(at + len + 0.05);
  }
}

/** Měkký hřejivý podklad: pomalé akordy z několika mírně rozladěných pil přes dolní propust. */
function pad(c: Ctx, out: AudioNode, total: number) {
  const chords = [
    [48, 55, 64, 67], // C
    [45, 52, 60, 64], // Am
    [41, 53, 60, 65], // F
    [43, 50, 59, 62], // G
  ];
  const step = 4;
  const filter = c.createBiquadFilter();
  filter.type = "lowpass";
  filter.frequency.value = 900;
  filter.connect(out);
  for (let i = 0, t = 0; t < total; i++, t += step) {
    const env = c.createGain();
    env.gain.setValueAtTime(0, t);
    env.gain.linearRampToValueAtTime(0.11, t + 1.6);
    env.gain.linearRampToValueAtTime(0.0001, t + step + 1.2);
    env.connect(filter);
    for (const n of chords[i % chords.length]) {
      for (const d of [-7, 7]) {
        const o = c.createOscillator();
        o.type = "sawtooth";
        o.frequency.value = hz(n);
        o.detune.value = d;
        const g = c.createGain();
        g.gain.value = 0.35;
        o.connect(g).connect(env);
        o.start(t);
        o.stop(t + step + 1.3);
      }
    }
  }
}

/** Zvonkohra: vysoké zvonivé tóny pentatoniky, jako když hraje hrací skříňka. */
function box(c: Ctx, out: AudioNode, total: number) {
  const scale = [72, 74, 76, 79, 81, 84]; // C dur pentatonika
  const pattern = [0, 2, 3, 5, 3, 2, 1, 3, 4, 3, 2, 0, 1, 2, 4, 2];
  const beat = 0.42;
  for (let i = 0, t = 0.2; t < total; i++, t += beat) {
    const note = scale[pattern[i % pattern.length]];
    tone(c, out, t, note, 1.6, 0.16, "sine", 0.004, [[2.76, 0.12], [5.4, 0.04]]);
    if (i % 8 === 0) tone(c, out, t, note - 24, 3.2, 0.1, "sine", 0.02);
  }
}

/** Vzpomínka: pomalý klavír v moll, levá ruka rozloženými akordy, vpravo prostá melodie. */
function piano(c: Ctx, out: AudioNode, total: number) {
  const bass = [
    [45, 52, 57, 60], // Am
    [41, 48, 53, 57], // F
    [48, 55, 60, 64], // C
    [43, 50, 55, 59], // G
  ];
  const melody: (number | null)[][] = [
    [76, null, 72, null, 74, null, 72, null],
    [72, null, 69, null, 72, null, 77, null],
    [79, null, 76, null, 72, null, 76, null],
    [74, null, 71, null, 74, null, 67, null],
  ];
  const eighth = 0.55;
  const bar = eighth * 8;
  for (let b = 0, t = 0.1; t < total; b++, t += bar) {
    const i = b % 4;
    const arp = [0, 1, 2, 3, 2, 1, 2, 3];
    for (let k = 0; k < 8; k++) {
      const at = t + k * eighth;
      tone(c, out, at, bass[i][arp[k]], 2.2, 0.1, "triangle", 0.006, [[2, 0.25], [3, 0.08]]);
      const m = melody[i][k];
      if (m !== null) tone(c, out, at, m, 2.8, 0.15, "triangle", 0.006, [[2, 0.3], [3, 0.1]]);
    }
  }
}

/** Zpětný ohlas: dvě zpožďovací linky (vlevo a vpravo) s tlumením, aby zvuk nebyl suchý. */
function reverb(c: Ctx, input: AudioNode, out: AudioNode, wet: number) {
  for (const [delay, pan] of [[0.19, -0.6], [0.29, 0.6]] as const) {
    const d = c.createDelay(1);
    d.delayTime.value = delay;
    const fb = c.createGain();
    fb.gain.value = 0.45;
    const lp = c.createBiquadFilter();
    lp.type = "lowpass";
    lp.frequency.value = 2800;
    const p = c.createStereoPanner();
    p.pan.value = pan;
    const w = c.createGain();
    w.gain.value = wet;
    input.connect(d);
    d.connect(lp).connect(fb).connect(d);
    lp.connect(p).connect(w).connect(out);
  }
}

/** Vykreslí hudbu dlouhou `seconds` (s pozvolným náběhem a doznělím) do stereo bufferu. */
export async function renderMusic(kind: Exclude<Music, "none">, seconds: number): Promise<AudioBuffer> {
  const c = new OfflineAudioContext(2, Math.ceil(seconds * RATE), RATE);
  const master = c.createGain();
  master.gain.setValueAtTime(0, 0);
  master.gain.linearRampToValueAtTime(0.9, Math.min(1.2, seconds / 4));
  master.gain.setValueAtTime(0.9, Math.max(0, seconds - 1.8));
  master.gain.linearRampToValueAtTime(0, seconds);
  master.connect(c.destination);
  const dry = c.createGain();
  dry.connect(master);
  const send = c.createGain();
  send.connect(dry);
  const bus = c.createGain();
  bus.connect(dry);
  bus.connect(send);
  reverb(c, send, master, 0.35);
  const play = { box, pad, piano }[kind];
  play(c, bus, seconds);
  return c.startRendering();
}

/** Buffer jako 16bitový stereo WAV (pro ffmpeg). */
export function toWav(b: AudioBuffer): Uint8Array {
  const n = b.length;
  const out = new DataView(new ArrayBuffer(44 + n * 4));
  const str = (o: number, s: string) => [...s].forEach((ch, i) => out.setUint8(o + i, ch.charCodeAt(0)));
  str(0, "RIFF");
  out.setUint32(4, 36 + n * 4, true);
  str(8, "WAVEfmt ");
  out.setUint32(16, 16, true);
  out.setUint16(20, 1, true);
  out.setUint16(22, 2, true);
  out.setUint32(24, b.sampleRate, true);
  out.setUint32(28, b.sampleRate * 4, true);
  out.setUint16(32, 4, true);
  out.setUint16(34, 16, true);
  str(36, "data");
  out.setUint32(40, n * 4, true);
  const l = b.getChannelData(0);
  const r = b.getChannelData(1);
  for (let i = 0; i < n; i++) {
    out.setInt16(44 + i * 4, Math.max(-1, Math.min(1, l[i])) * 32767, true);
    out.setInt16(46 + i * 4, Math.max(-1, Math.min(1, r[i])) * 32767, true);
  }
  return new Uint8Array(out.buffer);
}
