# Pages delivery contract

Checked 2026-12-06 against the official GitHub Actions repositories. The saved
action `YAML` files are reference inputs, excluded from every product payload.

- upload-pages-artifact v3.0.1: commit
  56afc609e74202658d3ffba0e8f6dda462b719fa,
  https://github.com/actions/upload-pages-artifact/blob/56afc609e74202658d3ffba0e8f6dda462b719fa/action.yml.
  Its Linux archive contains the selected static directory, excludes Git state,
  and dereferences links; its nested upload action uses a floating v4 reference.
  The Rust Pages workflow uses the same tar contract with directly pinned
  upload-artifact v4.6.2 instead.
- deploy-pages v4.0.5: commit d6db90164ac5ed86f2b6aed7e0febac5b3c0c03e,
  https://github.com/actions/deploy-pages/blob/d6db90164ac5ed86f2b6aed7e0febac5b3c0c03e/action.yml.
  It deploys the named github-pages artifact and requires Pages write and `OIDC`
  permissions.
- configure-pages v5.0.0: commit 983d7736d9b0ae728b81ab479565c72886d7745b,
  https://github.com/actions/configure-pages/blob/983d7736d9b0ae728b81ab479565c72886d7745b/action.yml.
  Enablement defaults to false and is explicitly false in the workflow.

Read-only repository API inspection reported Pages build_type=legacy with
source branch main and path /. The public URL remains
https://thenisaid.github.io/krds-ux-writing/. Changing Pages to GitHub Actions
delivery and publishing the verified artifact are release-owner actions.
PR and branch runs only build and upload the Rust site. The publish job requires
an explicit workflow_dispatch publish=true on main after those release actions.
No repository Pages setting or hosted deployment was changed by this migration.
