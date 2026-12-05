# Initial product verification finding

Two exact differences were retained without normalization or expectation changes. The historical operational message bytes are retained unchanged in [findings-to-primary.asset](findings-to-primary.asset).

The lint reproduction used a fresh complete `/lint.html`, input `😀귀하의 신청이 반려되었습니다.\n다시 시도해 주세요.`, the real lint button, focus on `aiSuggestBtn`, a local400ms response, and synchronous AI/clear handlers. After35ms the original reported active id `aiSuggestBtn`, while Rust reported `body` with an empty id. Immediate focus and the late result matched; pointer-driven clearing kept `clearBtn` focused in both. The [first raw observations](browser-pairs/lint-ai-clear-stale-focus.json), [synchronous comparison](browser-pairs-focus-qualified/lint-ai-focus-synchronous.json), and [disjoint native trace](focus-trace/analysis.md) remain unchanged. The native trace supports a rendering timing qualification, with no product focus workaround.

The actual headed original and Rust MV3 packages each passed28 behavioral checkpoints. Two exact popover `innerHTML` snapshots differed only at the apply button: original `<button type="button" class="krds-popover-apply">`, Rust `<button class="krds-popover-apply" type="button">`. The [original raw differences](mv3/summary.json) and both complete captures remain retained. The primary corrected the production attribute insertion order for the next rebuild.

This helper changed no production source or expected browser observation. Native SSE, source/runtime inventory, packaged products and local infrastructure verification continued independently.
