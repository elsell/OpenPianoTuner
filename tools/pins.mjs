// Whether every image and every GitHub action is pinned: the version for people to read, and the SHA that says which one it really is.
// A tag can be moved to something else, and "latest" always is. `node tools/pins.mjs` lists what isn't, and the Check workflow runs it.
import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';

const files = execFileSync('git', ['ls-files', '*.yml', '*.yaml', '*Containerfile*', '*Dockerfile*', '*.sh'], { encoding: 'utf8' }).trim().split('\n');
/** Names that stand for the image built from this commit. The workflows and tools/release/server.sh put its digest in their place. */
const ours = /^(stego\.invalid\/opentuner(-portal)?:set-by-overlay|ghcr\.io\/elsell\/openpianotuner-(server|web))$/;
const pinned = /^[\w./-]+(:\d+)?[\w./-]*:[\w.-]+@sha256:[0-9a-f]{64}$/;
const wrong = [];
for (const file of files) {
  readFileSync(file, 'utf8').split('\n').forEach((line, i) => {
    const say = (what) => wrong.push(`${file}:${i + 1}: ${what}: ${line.trim()}`);
    if (/:latest\b|newTag: *"?latest/.test(line)) say('never latest');
    const action = /^\s*(?:- )?uses: *(\S+) *(#.*)?$/.exec(line);
    if (action && !action[1].startsWith('./') && !(/@[0-9a-f]{40}$/.test(action[1]) && /^# v\d/.test(action[2] ?? ''))) say('an action by its commit, with "# v1.2.3" after it');
    // "&name" and "*name" are YAML's way to write a thing once
    const image = /^(?:FROM(?: --\S+)*|\s*(?:- )?(?:image|imageName):)(?: &\w+)? *"?([^\s"*][^\s"]*)"?(?: AS \w+)? *(?:#.*)?$/.exec(line);
    if (image && image[1] !== 'scratch' && !ours.test(image[1]) && !pinned.test(image[1])) say('an image as name:version@sha256:…');
    // and in a command: --image name:1, image=name:1
    if (/(?:--image[ =]|\bimage=|generator=)[\w./-]+:[\w.-]+(?![\w.@-])/.test(line)) say('an image as name:version@sha256:…');
  });
}
if (wrong.length) {
  console.error(wrong.join('\n'));
  process.exit(1);
}
console.log(`Every image and action in ${files.length} files is pinned.`);
