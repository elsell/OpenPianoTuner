import type { DrawingName, LiveState, Screen, ScreenId } from './generated/contract.ts';
import type { Texts } from './words.ts';

/** What the window tells the worker that runs the core. */
export type ToCore =
  | { do: 'start'; app: string; minutesFromUtc: number; clock24: boolean; languages: string[]; camera: boolean; back: string; takeOver: boolean }
  | { do: 'languages'; languages: string[] }
  | { do: 'cameBack'; address: string }
  | { do: 'act'; action: string }
  | { do: 'place'; drawing: DrawingName; width: number; height: number }
  | { do: 'frame' }
  | { do: 'refuseScreens' }
  | { do: 'mic'; mic: 'on' | 'off' | 'refused' }
  | { do: 'sound'; port: MessagePort; rate: number }
  | { do: 'soundEnded' }
  /** A photo as a JPEG, or that what was picked isn't one this browser can open. */
  | { do: 'photo'; jpeg: Uint8Array<ArrayBuffer> }
  | { do: 'noPhoto' }
  | { do: 'opened'; data: ArrayBuffer };

export type Picture = { drawing: DrawingName; strokes: Float32Array; words: string[] };

/** What a dialog asks before something that can't be undone. */
export type Question = { title: string; text: string; yes: string; no: string; destroys: boolean };

/** What only the window can do for the core. Records and questions to a server are the worker's own business. */
export type Effect =
  | { do: 'startMic' }
  | { do: 'stopMic' }
  | { do: 'play'; samples: Float32Array<ArrayBuffer>; rate: number }
  | { do: 'stopSound' }
  | { do: 'knock' }
  | { do: 'open'; screen: ScreenId }
  | { do: 'close' }
  | { do: 'back' }
  | { do: 'reach'; way: 'call' | 'text' | 'email' | 'map' | 'web'; to: string; subject: string; text: string }
  | { do: 'showTab'; screen: ScreenId }
  | { do: 'share'; files: { name: string; data: Uint8Array<ArrayBuffer> }[]; to: string; subject: string; text: string }
  | { do: 'takePhoto'; camera: boolean }
  | { do: 'pickFile' }
  | ({ do: 'ask' } & Question)
  | { do: 'stayAwake'; on: boolean }
  | { do: 'signIn'; page: string };

export type FromCore =
  | { do: 'tick'; words?: Texts; screens?: Screen[]; state?: Partial<LiveState>; pictures: Picture[]; effects: Effect[] }
  | { do: 'saved'; pictures: boolean }
  | { do: 'trouble'; what: Trouble };

/** `elsewhere`: another tab holds the pianos. `broken`: the core stopped. `unsaved`: the browser would not store a record. */
export type Trouble = 'elsewhere' | 'broken' | 'unsaved';
