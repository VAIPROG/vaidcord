# Release 1.0.0 candidate 1

PR 41 targets dev. Promote the tested commit to main before dispatching any
release workflow. The [manifest](../.release-cut) names the four releases.
A merge alone does not publish packages.

| Registry | Workflow | Tag | Credential |
|---|---|---|---|
| PyPI | publish-pypi.yml | py-v1.0.0rc1 | Trusted publisher, environment `pypi` |
| crates.io | release-rust.yml | rust-v1.0.0-rc.1 | `cargo` environment secret `CARGO_REGISTRY_TOKEN` |
| Go proxy | release-go.yml | vaidcord-go/v1.0.0-rc.1 | GitHub Actions token |
| npm | publish-npm.yml | ts-v1.0.0-rc.1 | `npm` environment, first publish token then OIDC |

## Before merging

1. In [GitHub Environments](https://github.com/VAIPROG/vaidcord/settings/environments)
   create `npm`. Restrict deployments to main and trusted release tags
   `ts-v*`. Require a reviewer if available.
2. Check ownership and availability of the unscoped package `vaidcord` on npm.
   If it does not exist yet, sign in with the intended owner and enable 2FA.
   In [npm Access Tokens](https://www.npmjs.com/settings/~/tokens), generate
   a short-lived granular token with read/write package permissions and
   bypass 2FA for unattended publishing. A new unscoped package can require
   all-package access. Use a dedicated publisher account and revoke this
   token immediately after the bootstrap. Save it in the `npm` environment
   as `NPM_TOKEN`. Never put it in a PR or commit.
3. Verify the [PyPI publisher](https://pypi.org/manage/project/vaidcord/settings/publishing/)
   uses owner VAIPROG, repository vaidcord, workflow publish-pypi.yml and
   environment pypi. Confirm that the crates.io token is unexpired and
   can publish vaidcord. The existing vaidcord-macros 0.2.0 is reused.
4. Confirm the eight PR checks are green and test the selected main commit.
   Check that repository rules permit release tags and the release-assets branch.

## Publish and verify

From GitHub Actions run each workflow on main with the tag in the table.
Alternatively the existing release/cut branch trigger dispatches all four
workflows from main. Use one method only. The npm workflow validates the
version, installs the tarball in a clean directory, publishes it with provenance
under `next`, then creates a GitHub prerelease. Keep the previous stable
dist-tag unchanged. If publication succeeds but the GitHub release fails, repair
the GitHub release separately. Published versions cannot be reused.

After bootstrap, delete the environment secret and revoke the token. In npm
package settings add a [GitHub trusted publisher](https://docs.npmjs.com/trusted-publishers/)
for VAIPROG / vaidcord, workflow `publish-npm.yml`, environment `npm`, with
publish permission. Configure shortly before the next release. npm currently
requires a first successful OIDC publish within two days of setup.

Verify the registry versions before announcing the release.

```sh
python -m pip install vaidcord==1.0.0rc1
cargo info vaidcord@1.0.0-rc.1
go list -m github.com/VAIPROG/vaidcord/vaidcord-go@v1.0.0-rc.1
npm view vaidcord@next version
bun add vaidcord@1.0.0-rc.1
```

MockCord remains a separate local Rust executable. The npm tarball includes
the TypeScript client for Bun 1.4.4+ and no server binary.
