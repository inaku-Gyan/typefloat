# Releasing

Pushing a version tag starts the Release workflow. It publishes to crates.io
through Trusted Publishing and creates a GitHub Release for the tag.
[Release workflow](../.github/workflows/release.yml)

## Publish a version

1. Update `[package].version` in `Cargo.toml`. Run `cargo check` to refresh
   `Cargo.lock`, then run `just check`. Commit the manifest and lockfile with the
   release changes and merge them into `main`.
2. Check out the merged release commit. Confirm that `git status --short`
   prints nothing and that the ancestry check succeeds.

   ```sh
   git switch main
   git pull --ff-only origin main
   git status --short
   git merge-base --is-ancestor HEAD origin/main
   ```

3. Review the package contents and verify that the extracted crate builds.

   ```sh
   cargo package --list --locked
   cargo publish --dry-run --locked
   ```

4. Create and push the annotated tag that matches the Cargo version.
   Substitute the actual version in both commands.

   ```sh
   git tag -a v0.1.1 -m 'Release v0.1.1'
   git push origin v0.1.1
   ```

5. Confirm the Release workflow succeeds and the version is visible on crates.io
   and GitHub Releases. The workflow runs CI, including the API documentation
   build and bare-metal check, before publishing.

The GitHub Release uses the tag as its title, generated release notes, and the
standard source archives. SemVer prerelease tags such as `v0.1.1-rc.1` are marked
as prereleases.

## Recover a failed run

Check the exact version on crates.io and the matching tag in GitHub Releases.
If Cargo timed out waiting for the version to appear, give the registry time to
index the upload and verify that the published package matches the intended source.

- If the crate published successfully and only **Publish GitHub Release** failed,
  rerun that job. Check the published and prerelease status of any existing
  GitHub Release for the tag.
- If Cargo timed out but crates.io has the intended package, create the missing
  GitHub Release for the existing tag with the title, notes, and prerelease
  settings above.
- If the version is absent and the failure was transient, use **Re-run failed
  jobs**. For an authentication failure, check the crates.io Trusted Publisher
  for this repository and `release.yml` before retrying.
- If the source or workflow needs a fix, merge it into `main` and prepare a new
  version and tag. A rerun reads the source and workflow from the original
  tagged commit. Keep existing tags at their original commits.
