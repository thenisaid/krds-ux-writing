The source-bound standalone Node and workerd controls are complete against published 238f5bcae0541d854570bab78f5cdd2c198842a3, tree eb05978687ab08cc0d3271f03eb4f5a8b51c24da, run 48114476408. Each host retains 72 observations and 36 exact repeated pairs from 28 separately labelled original-facade inputs and eight unrecorded controls. No original callback or published native application ran; all 24 historical skipped wire fixtures remain unexecuted.

The exact original four-line Request block is retained from reference-edge lines 505–508 and reference-cloudflare lines 461–464, with the unchanged decoder at runtime-fixtures lines 18–30. It chooses the literal method, headers and body before new Request, and only exact uppercase `GET`/`HEAD` omit a body. Literal input pack: 7917 bytes, SHA256 a663aa88fc848164b21cb0387771fdd673d311565f0c5820e8ff460bba62eec5. Expected record answers were used only for the post-execution message comparison, never as executable answers.

| Original ID | Node constructor/client-header result | workerd constructor result |
| --- | --- | --- |
| 67 | Cannot convert argument to a ByteString because the character at index 0 has a value of 54620 which is greater than 255. | Accepted; body unused/unlocked |
| 237 | Cannot convert argument to a ByteString because the character at index 0 has a value of 54620 which is greater than 255. | Accepted; body unused/unlocked |
| 238 | Cannot convert argument to a ByteString because the character at index 1 has a value of 55357 which is greater than 255. | Accepted; body unused/unlocked |
| 239 | Cannot convert argument to a ByteString because the character at index 0 has a value of 55296 which is greater than 255. | Accepted; body unused/unlocked; header readback [65533,65533,65533] |
| 240 | Cannot convert argument to a ByteString because the character at index 2 has a value of 54620 which is greater than 255. | Accepted; body unused/unlocked |
| 241 | Cannot convert argument to a ByteString because the character at index 2 has a value of 55357 which is greater than 255. | Accepted; body unused/unlocked |
| 242 | Headers.append: "bad name" is an invalid header name. | Invalid header name. |
| 243 | Headers.append: "bad:name" is an invalid header name. | Invalid header name. |
| 244 | Headers.append: "" is an invalid header name. | Accepted; body unused/unlocked |
| 245 | Headers.append: "a\nb" is an invalid header value. | Invalid header value. |
| 246 | Headers.append: "a\rb" is an invalid header value. | Invalid header value. |
| 247 | Headers.append: "\0" is an invalid header value. | Invalid header value. |
| 250 | Cannot convert object to primitive value | Cannot convert object to primitive value |
| 253 | Request accepted; ClientRequest `ERR_INVALID_CHAR` before connection factory | Accepted; body unused/unlocked |

Node reproduces all 13 historical construction error messages. Its ID 253 Request accepts vertical tab, but actual node:http ClientRequest rejects it before a connection factory or `Socket.connect`; zero bytes are written. Accepted supplemental ClientRequests are intentionally destroyed without write/end/connect, and their retained socket-hang-up cleanup errors are separate from header validation. workerd accepts seven of the Node-rejected original IDs and ID 253. Empty header name is accepted; the lone high surrogate returns three `U+FFFD` units. Complete UTF-16 inputs and outputs remain in the JSON report.

All constructed `POST` Request bodies remain unused with unlocked streams. Rejected constructors have null Request state because no Request exists. The workerd diagnostic receives and consumes one separate loopback envelope, with no original or native application invocation and no outbound-service attempt. Its driver exits 0 with empty stderr; the owned serve child is disposed with observed exit code null and `SIGKILL`, with complete config/stdout/stderr sealed.

| Separate unrecorded input | Node | workerd |
| --- | --- | --- |
| Latin-1 `U+00FF` | Accepted Request and ClientRequest | Accepted Request |
| `U+0100` value | ByteString rejects unit 256 | Accepted |
| Lone low surrogate `U+DC00` | ByteString rejects unit 56320 | Accepted; three `U+FFFD` on readback |
| Exact `GET` / `HEAD` | Body omitted, accepted | Body omitted, accepted |
| Lowercase get | Normalized `GET` rejects attached body | Normalized `GET` rejects attached body |
| `CONNECT` plus `U+0100` | Header ByteString failure first | `CONNECT` method failure first |
| `OPTIONS` plus `U+0100` | Header ByteString failure | Accepted `OPTIONS` Request; no dispatch |

The unchanged historical Mac/Linux 33-unit/6239-case gates include every original ID at Vercel slot 1 and Cloudflare slot 15 (257 cases each). All twelve relevant native source blobs still match exact 4adbd99. `ApiEngine::scenario` calls `web_headers` before prepare/effects; `web_headers` applies UTF-16 ByteString conversion, header validation and values::string_units coercion. The 1376 native callback records and 688 pairs per historical host start with constructed Requests and do not execute these original construction inputs. Existing source-controlled `transport_header` maps Latin-1 bytes; these controls supply no complete native request wire.

The unrecorded lowercase-get native facade counterpart remains unexecuted: frozen `ApiEngine::scenario` retains its literal method and only removes the body for exact `GET`/`HEAD`, while both actual hosts normalize get and reject the attached body. Production Vercel uses the `HTTP` host, and Cloudflare reads actual workerd headers with `POST`/`OPTIONS` dispatch. Those application boundaries need separate executed evidence; a constructor acceptance, unit-gate pass or callback comparison does not qualify them.

Seven non-object original IDs 0/1/2/4/5/8/11 retain their native gate rejection and have no same-shaped `HTTP` Request. The literal custom-base IDs 69/70/71 remain unresolved actual provider transport requirements. Every five-report 233-original plus 20-supplement accounting and all 24 skip reasons remain unchanged. No custom base, Origin, request target, provider setting or network configuration was rewritten.

Actual Node v22.23.5 executable (67024 bytes, mode 0555) and libnode.127.dylib (41502496 bytes, mode 0444) snapshots are bound, as is workerd 2026-12-01 / pinned package 1.20261201.1 (152691912 bytes, mode 0755). Miniflare 5.20261201.0-beta and unused Wrangler 4.171.0 match the frozen package lock. Complete commands, streams, input bytes, direct-library identities and package inventories are retained. Five dyld shared-cache images lack individual snapshots; pin agreement does not establish registry archive or full runtime custody.

Checkpoint 06 freezes all 404 selected current/protected rows, 175 original/canonical plus three frozen references, 232 upstream originals and four separate existing index versions before the primary fixture-selection change. The private upstream-runtime-fixtures snapshot is 10593 bytes, 0644, SHA256 05a602e5a5795ff331dfbf820e2ddf9298cf2f7f4530d3bf418196a15d49b7b0. Its selected manifest is 3e7bc923 while the published actual manifest is 7e727f17; this source assertion mismatch is retained. The primary owns the later correction and fresh-head CI, and this report uses the frozen epoch.

All 19 inherited limits and prior supplemental limits remain explicitly unqualified in the JSON, including whole generated KV wires, missing individual historical snapshots, the distinct historical native Cloudflare header deadline, physical stack identity and both unknown-cause original index refusals. A later local native header control, current Node snapshot or constructor control does not reconstruct historical missing evidence. No fresh hosted-head or external Vercel preview success is claimed.

Sealed execution custody: 05-separate-actual-Node-and-workerd-complete-execution-custody.json, SHA256 6640e0c4b2270cb9d25aa81095b1b06adfc6eba39d117a3cdd89bf9c900a69b7. Source-stable checkpoint: 06-current-source-original-tool-and-index-custody-before-primary-selection-epoch.json, SHA256 5ec6913356e6b33c5cd802cc097446a0356c3c1076ae72fc05388ea6b486639b. The complete per-ID observations, native requirements, literal sources, runtime identities and previous gate seals are in 07-complete-actual-host-construction-and-native-requirement-review.json.
