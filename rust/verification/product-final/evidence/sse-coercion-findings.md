# SSE value coercion difference

The complete original and combined Rust generator and lint pages differ when an SSE chunk has a JSON object whose `toString` property is not callable. The captures use identical form values and Web API sinks, with the real HTML, CSS, CSP and initializers.

```text
data:{"type":"chunk","text":{"toString":42}}
data:{"type":"done"}
```

The original generator and lint AI loops catch the native coercion error and retain empty accumulated output. Rust renders `[object Object]`. The generator also renders populated quality cards and score `100`, while the original retains its empty quality state and score `-`.

The generator capture has three raw field differences at checkpoint `json-value-7`: `/8/value/output-content/innerHTML`, `/8/value/quality-gates/innerHTML` and `/8/value/quality-score/textContent`. The lint capture has one at `/7/value/aiSuggestText/textContent`. Neither variant has a harness failure, and Rust requests no original business scripts.

Retained captures are `browser-pairs-sse-coercion/generator-sse-value-coercion.json` and `browser-pairs-sse-coercion/lint-sse-value-coercion.json`. The same group also checks omitted, null, false, zero, numeric, array, ordinary object and beyond-safe-integer numeric text; those checkpoints match exactly.

Run the owned driver with `PRODUCT_FINAL_RUN=browser-pairs-sse-coercion-final` and filter `sse-value-coercion` against the final consumed fixture. The initial raw captures and all frozen comparisons remain unchanged.
