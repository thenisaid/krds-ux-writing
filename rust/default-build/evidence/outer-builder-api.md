# Pinned outer Vercel builder API

The implementation did not run a new outer or production SDK build locally.
This is exact pinned-source/API evidence for the primary's separate CI driver.

Public package: @vercel/static-build@2.12.8
Tarball: https://registry.npmjs.org/@vercel/static-build/-/static-build-2.12.8.tgz
Integrity checked during the read-only review:
sha512-h9IrhZHHrdPVdOC/lFinHqOdrFTOFjkm90EWDK2wyFO9Xuay2vWf9gWLV8gEGVrbUwU0XMibrwGx+SY4QS3Nww==

Relevant published source inside that tarball:

- package/dist/index.js, exported src/index.ts build section:
  build({files, entrypoint, workPath,
  repoRootPath, config, meta = {}}) downloads supplied files into workPath.
  entrypointDir is join(workPath, dirname(entrypoint)).
- The same build section runs the package producer through
  runPackageJsonScript(entrypointDir, ["vercel-build", "now-build", "build"], ...).
- In that build section, outputDirPrefix is
  join(workPath, dirname(entrypoint)); getBuildOutputDirectory2(outputDirPrefix)
  locates .vercel/output/config.json relative to that package directory.
- package/dist/index.js:48431-48441: that detection checks the config file.
- package/dist/index.js:48454-48469: createBuildOutput2 rejects meta.isDev and
  returns { buildOutputVersion: 3, buildOutputPath }.
- package/dist/index.js:49492-49500: this v3 return occurs before static globbing.
- package/dist/index.js:48984-48991: config.buildCommand is consulted only with
  zeroConfig. The nested package script uses the supported package-script path.
- package/dist/index.js:49156 selects installCommand through that same function.
- package/dist/index.js:49285-49291 executes a nonempty custom installCommand
  with execCommand(installCommand, { env: spawnEnv, cwd: entrypointDir }).
  Root config enables zeroConfig and installs the unchanged committed sibling
  runner lockfile with npm ci --prefix ../research/platform-runner.
  FileRef download does not carry hidden node_modules into the new root.

vercel@59.3.0 depends on @vercel/static-build2.12.8 and
@vercel/build-utils14.2.0. Its package/dist/commands/build/index.js:1414-1440
expands a nonempty explicit builds list without detectBuilders. At 1937 onward
it consumes the returned buildOutputPath/config.json.

Use those outer versions in the primary's isolated validator package.
The frozen inner build-vercel.mjs independently requires the committed runner's
Rust24.0.0/build-utils15.1.0/routing-utils6.6.0 versions.

With toolsRequire rooted at that pinned outer package, a separate clean source
snapshot and a fresh empty workPath on a credential-free CI host:

    const builder = toolsRequire("@vercel/static-build");
    const { glob } = toolsRequire("@vercel/build-utils");
    const files = await glob("**/*", cleanSourceRoot);
    const selected = JSON.parse(await readFile(join(cleanSourceRoot, "vercel.json"), "utf8")).builds[0];
    const result = await builder.build({
      files,
      entrypoint: selected.src,
      workPath: freshRepoRoot,
      repoRootPath: freshRepoRoot,
      config: selected.config,
      meta: { isDev: false }
    });

Expected result:

    {
      buildOutputVersion: 3,
      buildOutputPath: "<freshRepoRoot>/rust/default-build/.vercel/output"
    }

The producer executes from <freshRepoRoot>/rust/default-build, so its
--source ../.. selects the downloaded repository root. It builds a new public
Rust site and an actual production Linux ELF through the unchanged official
helper. It has no --dev path, mock dependency, account call or deployment call.

This test performs full builds and npm package setup. It is intentionally
deferred to the primary's CI job because of the local disk limit. Preserve the
owned default-vercel store, complete nested Build Output directory and existing
runtime qualification evidence separately from earlier pipeline products.
The exact install-command source excerpt and public package integrity are saved
in static-install-source.json. That source-only inspection streamed 377,713
bytes in memory; no package was installed or executed here.
