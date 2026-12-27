#!/usr/bin/env bash
# Makes a change to Settings that nobody can miss, for trying packs of newer screens. usage: change-screens.sh <folder with design/ and words/>
set -euo pipefail
cd "$1"
# another title for a section that is there, and a new section at the top with a new text, a moved control and a link
sed -i.old 's/^settings-look = .*/settings-look = Look and language/' words/en/screens.ftl
printf '\n# A trial\nsettings-trial = Changed without a new version\n' >> words/en/screens.ftl
python3 - design/screens/settings.yaml <<'P'
import pathlib, sys
f = pathlib.Path(sys.argv[1])
head, body = f.read_text().split("\nbody:\n", 1)
f.write_text(head + "\nbody:\n  - section:\n      title: settings-trial\n      children:\n        - link: { title: settings-news, detail: $settings.version, icon: info, opens: news }\n" + body)
P
rm -f words/en/screens.ftl.old
