// Photos: each goes from the camera to the core once, which files it, and is shown straight from this browser's database after that.
import { ref } from 'vue';
import { toCore } from './live.ts';
import { read } from './records.ts';

/** Goes up when pictures were saved, for whoever waits for one. */
export const imagesKept = ref(0);

export async function imageOf(id: string): Promise<Blob | undefined> {
  const saved = await read(`image/${id}`).catch(() => undefined);
  return saved?.blob.length ? new Blob([saved.blob as Uint8Array<ArrayBuffer>], { type: 'image/jpeg' }) : undefined;
}

/** The longest side in points, and the most bytes: with room to spare under what the core takes. */
const SIDE = 1600;
const BYTES = 550_000;

/** Smaller, turned the right way up, and drawn anew, so that nothing of where it was taken stays in it. */
async function shrink(file: Blob): Promise<Uint8Array<ArrayBuffer>> {
  const picture = await createImageBitmap(file, { imageOrientation: 'from-image' });
  let scale = Math.min(1, SIDE / Math.max(picture.width, picture.height));
  for (let quality = 0.82; ; quality -= 0.12) {
    if (quality < 0.4) { scale *= 0.7; quality = 0.7; }
    const canvas = new OffscreenCanvas(Math.max(1, Math.round(picture.width * scale)), Math.max(1, Math.round(picture.height * scale)));
    const paper = canvas.getContext('2d')!;
    paper.fillStyle = '#fff'; // a see-through picture isn't black
    paper.fillRect(0, 0, canvas.width, canvas.height);
    paper.imageSmoothingQuality = 'high';
    paper.drawImage(picture, 0, 0, canvas.width, canvas.height);
    const jpeg = await canvas.convertToBlob({ type: 'image/jpeg', quality });
    if (jpeg.size <= BYTES) return new Uint8Array(await jpeg.arrayBuffer());
  }
}

export function takePhoto(camera: boolean) {
  const input = document.createElement('input');
  Object.assign(input, { type: 'file', accept: 'image/*', multiple: !camera });
  if (camera) input.setAttribute('capture', 'environment');
  input.onchange = async () => {
    for (const file of input.files ?? []) {
      try {
        const jpeg = await shrink(file);
        toCore({ do: 'photo', jpeg }, [jpeg.buffer]);
      } catch (e) {
        console.info('Not a photo this browser can open:', e);
        toCore({ do: 'noPhoto' });
      }
    }
  };
  input.click();
}
