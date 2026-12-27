`sample-piano.json` is a made-up piano for the review pictures: 88 keys swept before and after tuning, with a locked curve. No real piano is in it.
Make it again with `cd core && cargo run --release -p opentuner-app --example sample > ../review/sample-piano.json`.
The photos in it are drawn by a script and show no real piano either; they are in `photos/`.
`sample-owner.json` is what the piano's owner has of it in their own app, and `sample-shared.json` what comes to the tuner's app from theirs. Make them again
with `cargo run --release -p opentuner-app --example owner_sample -- ../review`, while a new backend runs (`backend/dev.sh up`).
