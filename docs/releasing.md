# Releasing

Publish `typefloat` to crates.io from a clean commit merged into `main`.
Publish `0.1.0` locally to register the crate. Later versions use a GitHub Actions
workflow triggered by a matching version tag.

## Verify the package

Start from the merged release commit. Confirm that its checkout is clean and
that `git merge-base --is-ancestor HEAD origin/main` succeeds.

```sh
git switch main
git pull --ff-only origin main
git status --short
git merge-base --is-ancestor HEAD origin/main
```

Run the checks with the Rust toolchain selected by `rust-toolchain.toml`.
Review the file list to confirm the planned package contents. The dry run builds
the extracted crate without uploading it.

```sh
just check
just doc
rustup target add thumbv7em-none-eabihf
cargo check --locked --lib --target thumbv7em-none-eabihf
cargo package --list --locked
cargo publish --dry-run --locked
```

## First publication and Trusted Publishing

After verifying the `0.1.0` package, create a short-lived crates.io API token
with the `publish-new` scope. Enter the token when `cargo login` prompts for it.

```sh
cargo login
cargo publish --locked
cargo logout
```

Once `0.1.0` is visible on crates.io, open the crate settings and add a GitHub
Trusted Publisher with the values below. Revoke the token used for the first
publication. Future releases use a temporary credential from OIDC.
[crates.io Trusted Publishing](https://crates.io/docs/trusted-publishing)

| Setting | Value |
| --- | --- |
| Repository owner | `inaku-Gyan` |
| Repository name | `typefloat` |
| Workflow filename | `release.yml` |
| Environment | Leave empty |

## Publish a new version

1. Update `[package].version` in `Cargo.toml`. Use a full SemVer version such as
   `0.1.1` or `0.1.1-rc.1`.
2. Run `cargo check` to update the package entry in `Cargo.lock`, then run
   `just check`. Commit the manifest and lockfile with the release changes and
   merge them into `main`.
3. [Verify the package](#verify-the-package) from the merged commit. Create and
   push the matching annotated tag. Substitute the actual version in both
   commands.

   ```sh
   git tag -a v0.1.1 -m 'Release v0.1.1'
   git push origin v0.1.1
   ```

The Release workflow checks that the tag matches the Cargo version and points
to the commit that triggered the run, and that the commit is reachable from
`origin/main`. It runs the same checks as CI, verifies the packaged crate
with `cargo publish --dry-run --locked`, and publishes through Trusted Publishing.
Runs for the same tag are serialized. After a successful run, confirm the
published version on crates.io.

## Recover a failed run

Check the exact version on crates.io before retrying. If Cargo timed out while
waiting for the version to appear, check again once the registry has had time
to index the upload. Treat a visible version that matches the intended source
as published.

- If the version is absent and the failure was transient, use **Re-run failed
  jobs** in the Release run. For an authentication failure, check the Trusted
  Publisher settings above before retrying.
- If the source or workflow needs a fix, merge it into `main` and prepare a new
  version and tag. A rerun reads the source and workflow from the original
  tagged commit. Keep existing tags at their original commits.
