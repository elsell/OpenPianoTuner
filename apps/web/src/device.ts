// The things only a browser window can do: microphone, sound, vibration, files, and keeping the screen on.
import { toCore } from './live.ts';

let context: AudioContext | undefined;
/** One audio context for hearing and playing. Browsers let it run only after a touch or key, so the first one wakes it. */
function audio(): AudioContext {
  context ??= new AudioContext({ latencyHint: 'interactive' });
  if (context.state !== 'running') void context.resume().catch(() => {});
  return context;
}
export const wakeAudio = () => { if (!context || context.state !== 'running') audio(); };

// ---- microphone ----
let ears: { stream: MediaStream; source: MediaStreamAudioSourceNode; node: AudioWorkletNode } | undefined;
let asked = 0;
let ready: Promise<void> | undefined;

export async function startMic() {
  const mine = ++asked;
  let stream: MediaStream;
  try {
    stream = await navigator.mediaDevices.getUserMedia({ audio: { echoCancellation: false, noiseSuppression: false, autoGainControl: false, channelCount: 1 } });
  } catch (e) {
    console.info('No microphone:', e);
    if (mine === asked) toCore({ do: 'mic', mic: 'refused' });
    return;
  }
  const drop = () => stream.getTracks().forEach(t => t.stop());
  if (mine !== asked) return drop();
  try {
    const a = audio();
    await (ready ??= a.audioWorklet.addModule(new URL('./hear-worklet.js', document.baseURI)));
    if (mine !== asked) return drop();
    closeEars();
    const node = new AudioWorkletNode(a, 'hear', { outputChannelCount: [1], channelCount: 1, channelCountMode: 'explicit' });
    const source = a.createMediaStreamSource(stream);
    const { port1, port2 } = new MessageChannel();
    node.port.postMessage(port2, [port2]);
    toCore({ do: 'sound', port: port1, rate: a.sampleRate }, [port1]);
    // It puts out silence. Browsers only run what leads to the speakers.
    source.connect(node).connect(a.destination);
    ears = { stream, source, node };
    stream.getAudioTracks()[0]?.addEventListener('ended', () => { if (ears?.stream === stream) stopMic(); });
    toCore({ do: 'mic', mic: 'on' });
  } catch (e) {
    console.error(e);
    ready = undefined;
    drop();
    toCore({ do: 'mic', mic: 'off' });
  }
}

export const isListening = () => !!ears;

function closeEars() {
  if (!ears) return;
  ears.source.disconnect();
  ears.node.port.postMessage(null);
  ears.node.disconnect();
  ears.stream.getTracks().forEach(t => t.stop());
  ears = undefined;
}

export function stopMic() {
  asked++;
  closeEars();
  toCore({ do: 'mic', mic: 'off' });
}

// ---- sound ----
let playing: AudioBufferSourceNode | undefined;

export function play(samples: Float32Array<ArrayBuffer>, rate: number) {
  stopSound();
  if (!samples.length) return toCore({ do: 'soundEnded' });
  const a = audio();
  const buffer = a.createBuffer(1, samples.length, rate);
  buffer.copyToChannel(samples, 0);
  const node = a.createBufferSource();
  node.buffer = buffer;
  node.connect(a.destination);
  node.onended = () => { if (playing === node) { playing = undefined; toCore({ do: 'soundEnded' }); } };
  playing = node;
  node.start();
}

export function stopSound() {
  const node = playing;
  playing = undefined;
  node?.stop();
}

export const knock = () => void navigator.vibrate?.(12);

// ---- files ----
const KINDS: Record<string, string> = { json: 'application/json', pdf: 'application/pdf', csv: 'text/csv' };
/** Files, and words that go with them. A computer keeps the files, and writes the words into a mail to attach them to. */
export async function share({ files: made, to, subject, text }: { files: { name: string; data: Uint8Array<ArrayBuffer> }[]; to: string; subject: string; text: string }) {
  const files = made.map((f) => new File([f.data], f.name, { type: KINDS[f.name.split('.').pop()!] ?? 'application/octet-stream' }));
  const all: ShareData = { ...(files.length ? { files } : {}), ...(text ? { text, title: subject } : {}) };
  if (matchMedia('(pointer: coarse)').matches && navigator.canShare?.(all)) {
    try {
      return await navigator.share(all);
    } catch (e) {
      if (e instanceof DOMException && e.name === 'AbortError') return;
    }
  }
  for (const file of files) {
    const link = document.createElement('a');
    link.href = URL.createObjectURL(file);
    link.download = file.name;
    link.click();
    setTimeout(() => URL.revokeObjectURL(link.href), 60_000);
    // A browser drops downloads that start in the same moment.
    await new Promise((done) => setTimeout(done, 300));
  }
  if (text) reach({ way: 'email', to, subject, text });
}

// ---- the device's own apps ----
/** Opens the phone, messages, mail or a map with this filled in. The person decides there whether anything goes out. */
export function reach({ way, to, subject, text }: { way: 'call' | 'text' | 'email' | 'map' | 'web'; to: string; subject: string; text: string }) {
  const number = to.replace(/[^\d+*#,;]/g, ''), say = encodeURIComponent;
  const filled = (parts: Record<string, string>) => Object.entries(parts).filter(([, v]) => v).map(([k, v]) => `${k}=${say(v)}`).join('&');
  if (way === 'web') return void window.open(to, '_blank', 'noopener');
  if (way === 'map') return void window.open(`https://www.google.com/maps/search/?api=1&query=${say(to)}`, '_blank', 'noopener');
  const link = document.createElement('a');
  // `?&` is what both iPhones and Android phones understand.
  link.href = way === 'call' ? `tel:${number}` : way === 'text' ? `sms:${number}${text ? `?&${filled({ body: text })}` : ''}` : `mailto:${say(to)}?${filled({ subject, body: text })}`;
  link.click();
}
export function pickFile() {
  const field = document.createElement('input');
  field.type = 'file';
  field.accept = 'application/json,.json,text/csv,.csv,text/tab-separated-values,.tsv,text/plain,.txt';
  field.onchange = async () => {
    const data = await field.files?.[0]?.arrayBuffer();
    if (data) toCore({ do: 'opened', data }, [data]);
  };
  field.click();
}

// ---- screen ----
let awake = false;
let lamp: WakeLockSentinel | undefined;
export async function stayAwake(on: boolean) {
  awake = on;
  if (!on) {
    void lamp?.release();
    lamp = undefined;
  } else if (!document.hidden && (!lamp || lamp.released)) {
    lamp = await navigator.wakeLock?.request('screen').catch(() => undefined);
    if (!awake) void lamp?.release();
  }
}

document.addEventListener('visibilitychange', () => {
  if (document.hidden) return;
  if (awake) void stayAwake(true);
  if (ears) wakeAudio();
});
