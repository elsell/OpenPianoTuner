// Draws the core's strokes on a canvas. The codes are listed in core/crates/app/src/ink.rs.
import { colorNames, typeNames } from './generated/contract.ts';
import type { Picture } from './messages.ts';

type Ink = { colors: string[]; fonts: ((size: number) => string)[]; heat: Uint8ClampedArray };
let ink: Ink | undefined;
export const forgetInk = () => (ink = undefined);

const kebab = (s: string) => s.replace(/[A-Z]/g, c => `-${c.toLowerCase()}`);

function readInk(): Ink {
  const style = getComputedStyle(document.documentElement);
  const read = (name: string) => style.getPropertyValue(`--${name}`).trim();
  const colors = colorNames.map(n => read(kebab(n)));
  const family = read('font');
  const fonts = typeNames.map(n => {
    const weight = read(`type-${n}`).split(' ')[0];
    return (size: number) => `${weight} ${size}px ${family}`;
  });
  return { colors, fonts, heat: ramp(colors.filter((_, i) => colorNames[i]!.startsWith('heat'))) };
}

/** 256 steps through these colours, for heat maps. */
function ramp(colors: string[]): Uint8ClampedArray {
  const c = new OffscreenCanvas(256, 1).getContext('2d')!;
  const g = c.createLinearGradient(0, 0, 256, 0);
  colors.forEach((color, i) => g.addColorStop(i / (colors.length - 1), color));
  c.fillStyle = g;
  c.fillRect(0, 0, 256, 1);
  return c.getImageData(0, 0, 256, 1).data;
}

/** How tall capitals and digits are, to centre words on what the eye sees rather than on the font's box. */
const caps = new Map<string, number>();
function capHeight(c: CanvasRenderingContext2D): number {
  let h = caps.get(c.font);
  if (h === undefined) caps.set(c.font, (h = c.measureText('0').actualBoundingBoxAscent));
  return h;
}

export function paint(canvas: HTMLCanvasElement, { strokes: s, words }: Picture, width: number, height: number) {
  const c = canvas.getContext('2d');
  if (!c || !width || !height) return;
  const { colors, fonts, heat } = (ink ??= readInk());
  const dots = canvas.width / width;
  c.setTransform(dots, 0, 0, canvas.height / height, 0, 0);
  c.clearRect(0, 0, width, height);
  c.lineJoin = 'round';
  c.lineCap = 'round';
  // words only: a drawing itself runs from left to right in every language, like the keys of a piano
  c.direction = document.documentElement.dir === 'rtl' ? 'rtl' : 'ltr';
  let i = 0;
  const next = () => s[i++]!;
  const color = () => { c.fillStyle = c.strokeStyle = colors[next()] ?? 'transparent'; c.globalAlpha = next(); };
  const trace = (n: number) => {
    c.beginPath();
    for (let k = 0; k < n; k++) c.lineTo(next(), next());
  };
  /** Straight hairlines land on whole dots, or they blur. */
  const crisp = (at: number, line: number) => {
    const w = Math.max(1, Math.round(line * dots));
    return (Math.round(at * dots - w / 2) + w / 2) / dots;
  };
  while (i < s.length) {
    const code = next();
    switch (code) {
      case 1: {
        color();
        const w = (c.lineWidth = next());
        const dash = next();
        c.setLineDash(dash ? [dash, dash] : []);
        c.lineCap = dash ? 'butt' : 'round';
        const n = next();
        if (n === 2 && (s[i] === s[i + 2] || s[i + 1] === s[i + 3])) {
          let [x1, y1, x2, y2] = [next(), next(), next(), next()];
          if (x1 === x2) x1 = x2 = crisp(x1, w);
          else y1 = y2 = crisp(y1, w);
          c.beginPath();
          c.moveTo(x1, y1);
          c.lineTo(x2, y2);
        } else trace(n);
        c.stroke();
        c.setLineDash([]);
        break;
      }
      case 2:
        color();
        c.beginPath();
        c.roundRect(next(), next(), next(), next(), next());
        c.fill();
        break;
      case 3:
        color();
        c.lineWidth = next();
        c.beginPath();
        c.roundRect(next(), next(), next(), next(), next());
        c.stroke();
        break;
      case 4:
        color();
        c.beginPath();
        c.arc(next(), next(), Math.max(0, next()), 0, 2 * Math.PI);
        c.fill();
        break;
      case 5:
        color();
        c.lineWidth = next();
        c.beginPath();
        c.arc(next(), next(), Math.max(0, next()), 0, 2 * Math.PI);
        c.stroke();
        break;
      case 6: {
        color();
        const font = fonts[next()] ?? fonts[0]!;
        const size = next();
        c.font = font(size);
        const [x, y, across, down, word] = [next(), next(), next(), next(), next()];
        c.textAlign = across === 0 ? 'left' : across === 1 ? 'right' : 'center';
        c.textBaseline = 'alphabetic';
        c.fillText(words[word] ?? '', x, down === 1 ? y - size / 4 : y + capHeight(c) * (1 - down));
        break;
      }
      case 7:
        color();
        trace(next());
        c.closePath();
        c.fill();
        break;
      case 8: {
        const [x, y, w, h, columns, rows] = [next(), next(), next(), next(), next(), next()];
        if (columns && rows) {
          const image = new ImageData(columns, rows);
          for (let col = 0; col < columns; col++) {
            for (let row = rows - 1; row >= 0; row--) {
              const from = Math.round(Math.min(1, Math.max(0, next())) * 255) * 4;
              image.data.set(heat.subarray(from, from + 4), (row * columns + col) * 4);
            }
          }
          const small = new OffscreenCanvas(columns, rows);
          small.getContext('2d')!.putImageData(image, 0, 0);
          c.globalAlpha = 1;
          c.drawImage(small, x, y, w, h);
        }
        break;
      }
      case 9:
        c.save();
        c.beginPath();
        c.rect(next(), next(), next(), next());
        c.clip();
        break;
      case 10:
        c.restore();
        break;
      case 11: {
        color();
        const size = next(), bold = next();
        // words-ok: names of fonts
        c.font = `${bold ? 700 : 400} ${size}px Helvetica, Arial, sans-serif`;
        const [x, y, wide, word] = [next(), next(), next(), next()];
        c.textAlign = 'left';
        c.textBaseline = 'alphabetic';
        c.fillText(words[word] ?? '', x, y, wide);
        break;
      }
      default:
        console.error(`A drawing has a stroke this app doesn't know: ${code}`);
        return;
    }
  }
}
