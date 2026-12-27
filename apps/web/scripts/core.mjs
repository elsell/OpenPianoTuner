// Builds the Rust core for the browser into src/wasm/.
import { spawnSync } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const web = join(dirname(fileURLToPath(import.meta.url)), '..');
const core = join(web, '../../core');
const exe = process.platform === 'win32' ? '.exe' : '';

function stop(...lines) {
  console.error(['', ...lines, ''].join('\n'));
  process.exit(1);
}
const run = (command, args, options = {}) => spawnSync(command, args, { stdio: 'inherit', cwd: core, ...options });
const ask = (command, args) => {
  const r = run(command, args, { stdio: ['ignore', 'pipe', 'ignore'], encoding: 'utf8' });
  return r.status === 0 ? r.stdout : undefined;
};

if (ask('cargo', ['--version']) === undefined) stop('The core is written in Rust, and cargo was not found.', 'Install Rust from https://rustup.rs, then run this again.');

const target = 'wasm32-unknown-unknown';
const built = run('cargo', ['build', '--release', '--target', target, '-p', 'openpianotuner-web'], {
  env: { ...process.env, RUSTFLAGS: '-C target-feature=+simd128' },
});
if (built.status !== 0) stop('The core did not build. If Rust says it can\'t find crate `core` or `std`, run:', `  rustup target add ${target}`);

// The command line tool has to be the same version as the library the core was built with.
const version = /name = "wasm-bindgen"\nversion = "([^"]+)"/.exec(readFileSync(join(core, 'Cargo.lock'), 'utf8').replaceAll('\r', ''))?.[1];
if (!version) stop('core/Cargo.lock names no wasm-bindgen version.');
const own = join(web, 'node_modules/.wasm-bindgen');
const find = () => ['wasm-bindgen', join(own, 'bin', `wasm-bindgen${exe}`)].find(c => ask(c, ['--version'])?.trim().endsWith(` ${version}`));
let bindgen = find();
if (!bindgen) {
  console.log(`\nInstalling wasm-bindgen ${version}. This happens once and takes a few minutes.\n`);
  run('cargo', ['install', 'wasm-bindgen-cli', '--version', version, '--locked', '--root', own]);
  bindgen = find();
}
if (!bindgen) stop(`wasm-bindgen ${version} is missing and could not be installed. Run this, then try again:`, `  cargo install wasm-bindgen-cli --version ${version} --locked`);

const folder = JSON.parse(ask('cargo', ['metadata', '--format-version', '1', '--no-deps']) ?? '{}').target_directory ?? join(core, 'target');
const wasm = join(folder, target, 'release/openpianotuner_web.wasm');
if (!existsSync(wasm)) stop(`The built core is not where it should be: ${wasm}`);
if (run(bindgen, ['--target', 'web', '--out-dir', join(web, 'src/wasm'), '--out-name', 'core', wasm]).status !== 0) stop('wasm-bindgen failed.');
