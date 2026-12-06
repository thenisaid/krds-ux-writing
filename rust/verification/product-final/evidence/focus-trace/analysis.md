# Native focus diagnostic

The six disjoint runs retain native focus, focusin, blur and focusout events, native setter calls with stacks, old/new ancestor attributes, and computed visibility. The original frozen comparisons remain unchanged.

Both implementations focus `aiSuggestBtn`, set its native `disabled` property to true, and hide its ancestor `issuesCard` (`margin-top: 16px; display: block;` becomes `margin-top: 16px; display: none;`). The same-task snapshots retain the focused button in both. The button remains connected; no focused ancestor is removed or replaced. Rust calls `CSSStyleDeclaration.setProperty("display", "none")`; the original assigns `style.display`, and both produce the same style mutation.

In the passive disjoint traces, native blur/focusout occur at 2.9ms for original and 4.3ms for Rust, after the first timer turn. Both have `body` focused at the16ms and36ms snapshots. The event logs show no JavaScript call to `focus` or `blur` after the initial focus operation. At the late computed read, both button styles are display flex, visibility visible, opacity0.5; both ancestor `issuesCard` styles are display none. Reading the native button rectangle after clearing makes both lose focus before the0ms snapshot; the computed-style modes also retain matching focus states.

This diagnostic does not identify a Rust-only triggering operation. It shows native focus invalidation after disabling/hiding, with asynchronous rendering timing; the earlier35ms raw discrepancy is not reproduced by these observed runs. The actual pointer-driven clear comparison also matches (`clearBtn` remains focused). The initial and synchronous timed failures are retained for qualification, and no focus workaround or expectation edit was made.

Inputs: full actual original and combined Rust `/lint.html`, source `😀귀하의 신청이 반려되었습니다.\n다시 시도해 주세요.`, identical400ms local sink response `늦은😀 결과`. The diagnostic wraps only native Web APIs to log calls and forwards every original invocation. Computed-style and rectangle-read modes are explicitly separate because visibility reads can trigger native rendering work.
