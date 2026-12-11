# Native app unit wiring

The pinned lift begins dependency traversal at wired units. The previous app
state named only server-rs and omitted its actual native transport dependency.
The app now also names http-host and calls its native unit glue. The transport
implementation moved to port.rs with its original public API re-exported.

[The source report](report.json) proves every transport function body remains
byte-identical to published head 9d7d9ab. Existing asset verification, origin,
rate, body ordering, stream and startup behavior remain in that implementation.
The unchanged traversal now includes generation-core, domain-core and package.
Original corpora, recorded expectations and assertions are untouched.

Fourteen native-host tests, three app accounting tests, pinned formatting,
strict all-target Clippy and the locked app release build pass. Exact consumed
source hashes and command streams are retained alongside this report. Actual
Linux lift and its full `HTTP` replay remain required. The added unit retains
native checks; it does not replace any slot of either 33-unit/6239-case matrix.
