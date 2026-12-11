# First hosted validation follow-up

The initial four-job Rust validation run `47579453112` failed after publication of `e0b4615f896ac7128cff45e51e63ab3ef1acfcac`. This update fixes three established infrastructure boundaries and adds a separate same-binary diagnostic for the unresolved hosted macOS initialization failure. [Exact command records and input seals](hosted-ci-followup.json) and the lossless `hosted-ci-followup-20261206.tar.gz` retain the initial failures and current local checks.

| Boundary | Retained failure | Current behavior |
| --- | --- | --- |
| Linux namespace reports | Two independent observations collided at one create-new output | Each observation has a distinct name; repeat collisions remain errors |
| Windows Git clone | Git rejected a canonical verbatim path | Drive/UNC namespace prefix conversion preserves every native UTF-16 unit and enables Git long paths |
| Official source audit | An additional compile-time JavaScript file failed the frozen inventory | Compile-time `boot.asset` agrees with retained `boot.js` and emitted bootstrap; the exact public inventory remains two files |
| Reference tests | Shallow checkout lacked the pinned original Git tree | Full history checkout supplies the unchanged reference tree; credentials are not persisted |
| Hosted macOS | Packaged App timed out before its evaluation callback | Failure-only native diagnostic varies five explicit OS fields on the same executable; required GUI assertions remain unchanged |

Final local pipeline fmt, locked/offline strict Clippy, all 34 native tests and actionlint pass. The standalone diagnostic passes 11 native tests and strict checks. Its eight same-binary conditions pass locally on macOS 26.6.2; the original hosted macOS 15.8.2 failure cause remains unproved. The upload contains only the diagnostic report, condition records and exact output streams. Private runtime directories are excluded.

The initial official Vercel executable and final Wrangler/workerd loader each matched 253 fixtures with zero differences before the source audit failed. Routing checks passed 27 and 25 cases. Those are retained initial-run results; they do not establish a fresh successful hosted platform job. Local package and assembly checks preserve the 125-byte bootstrap, SHA256 `dc10ffcb413bda21dde69702277a9f7fc8804527ff70fcfac14ad26dac5396b2`, and unchanged auditor/assertion inputs.

The first local follow-up launcher completed its three Cargo checks but could not find actionlint on `PATH`. Its command and raw check files remain retained. The final launcher uses the existing explicit native executable and passes every check. Original recordings, fixture archives and assertions were not edited. Fresh hosted 6239-case gates, isolated app lift, interpreter-free runtime replay, desktop/platform qualification and final committed-tree lint remain required.
