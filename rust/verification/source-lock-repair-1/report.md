# Source dependency lock repair

The exact hosted Mac and Linux matrices stop after 897 cases because the ci-rs
gate rewrites its dependency lock. The existing guard correctly refuses the
changed source after ci-rs itself reports 82/82 behavior matches.

[The byte report](report.json) retains both locks. The old ci-rs lock is 46331
bytes with SHA256 0d72e2180d6233d815ebff5fee948306b0702f1fb8a14478443069b579210b6e.
The corrected lock is 46340 bytes with SHA256
30a0bf79ccbe014140c65168e4b4403b55a3666143d3359c631d34c8446a681f,
identical to the observed hosted rewrite. One missing libc edge is added under
the existing ci-core package; all dependency versions remain unchanged.
The equivalent missing tools-core edge in tools-rs is also repaired.

A fresh private view of the old ci-rs source refuses locked metadata and keeps
its original lock unchanged. Locked metadata succeeds for the reviewed ci-rs
and tools-rs sources. The initial offline cache failure remains retained.
The source guard, original corpora, source seals and all assertions stay intact.
Complete actual Mac and Linux gates remain required on the next published head.
