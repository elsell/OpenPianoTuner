import { createHash } from 'node:crypto';
import { readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import vue from '@vitejs/plugin-vue';
import ssl from '@vitejs/plugin-basic-ssl';
import { defineConfig, type Plugin } from 'vite';
import { icons } from './src/generated/contract.ts';

const here = (path: string) => fileURLToPath(new URL(path, import.meta.url));
/** Worked out for each release (docs/releases.md). */
const version = process.env.VERSION ?? '0.0.0';

/** Only the icons the design names, and the two the shell itself needs. The design's own drawings come before lucide's. */
function iconSet(): Plugin {
  const all = { ...icons, close: 'x', down: 'chevron-down' };
  const own = readdirSync(here('../../design/icons'));
  const file = (name: string) => here(own.includes(`${name}.svg`) ? `../../design/icons/${name}.svg` : `node_modules/lucide-static/icons/${name}.svg`);
  const inside = (name: string) => /<svg[^>]*>([\s\S]*)<\/svg>/.exec(readFileSync(file(name), 'utf8'))![1]!.replace(/\s+/g, ' ').trim();
  return {
    name: 'icons',
    resolveId: id => (id === 'virtual:icons' ? '\0icons' : undefined),
    load: id => (id === '\0icons' ? `export default ${JSON.stringify(Object.fromEntries(Object.entries(all).map(([k, v]) => [k, inside(v)])))}` : undefined),
  };
}

/** What a browser needs to install the app. Its colours come from the design like all others. */
function manifest(): Plugin {
  const text = () => {
    const background = /--background: (#\w+)/.exec(readFileSync(here('src/generated/tokens.css'), 'utf8'))![1];
    return JSON.stringify({
      name: 'Open Piano Tuner', short_name: 'Open Piano Tuner', description: 'A piano tuning instrument.', id: './', start_url: './', scope: './', display: 'standalone',
      background_color: background, theme_color: background, categories: ['music', 'utilities'],
      icons: [
        { src: './icon.svg', sizes: 'any', type: 'image/svg+xml' },
        { src: './icon-192.png', sizes: '192x192', type: 'image/png' },
        { src: './icon-512.png', sizes: '512x512', type: 'image/png' },
        { src: './icon-512.png', sizes: '512x512', type: 'image/png', purpose: 'maskable' },
      ],
    });
  };
  return {
    name: 'manifest',
    configureServer: server => void server.middlewares.use('/manifest.webmanifest', (_, res) => {
      res.setHeader('content-type', 'application/manifest+json');
      res.end(text());
    }),
    generateBundle() { this.emitFile({ type: 'asset', fileName: 'manifest.webmanifest', source: text() }); },
  };
}

/** Writes the service worker last, with every built file in it. */
function offline(): Plugin {
  return {
    name: 'offline',
    apply: 'build',
    closeBundle() {
      const out = here('dist');
      const files = readdirSync(out, { recursive: true, withFileTypes: true }).filter(f => f.isFile())
        .map(f => `${f.parentPath}/${f.name}`.slice(out.length + 1).replaceAll('\\', '/')).filter(f => f !== 'sw.js').sort();
      const hash = createHash('sha256');
      for (const f of files) hash.update(f).update(readFileSync(`${out}/${f}`));
      const source = readFileSync(here('src/sw.js'), 'utf8');
      hash.update(source);
      writeFileSync(`${out}/sw.js`, source.replace('__CACHE__', () => JSON.stringify(`openpianotuner-${hash.digest('hex').slice(0, 12)}`)).replace('__FILES__', () => JSON.stringify(['./', ...files.map(f => `./${f}`)])));
    },
  };
}

export default defineConfig({
  base: './',
  plugins: [vue(), ssl(), iconSet(), manifest(), offline()],
  define: { __VERSION__: JSON.stringify(version) },
  worker: { format: 'es' },
  build: { target: 'es2023', assetsInlineLimit: 0 },
  server: { host: true },
  preview: { host: true },
});
