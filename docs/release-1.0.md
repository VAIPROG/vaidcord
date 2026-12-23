# Release 1.0.0

PR 41 targets dev. Promote the tested commit to main before dispatching any
release workflow. The [manifest](../.release-cut) names the four releases.
A merge alone does not publish packages.

| Registry | Workflow | Tag | Credential |
|---|---|---|---|
| PyPI | publish-pypi.yml | py-v1.0.0 | Trusted publisher, environment `pypi` |
| crates.io | release-rust.yml | rust-v1.0.0 | `cargo` environment secret `CARGO_REGISTRY_TOKEN` |
| Go proxy | release-go.yml | vaidcord-go/v1.0.0 | GitHub Actions token |
| npm | publish-npm.yml | ts-v1.0.0 | `npm` environment, first publish token then OIDC |

## Check the release commit

Run `python3 .github/scripts/check-release.py` from the root and
`cargo deny --all-features check` from `vaidcord-rust`. Resolve all
advisories, including optional DAVE dependencies, before publishing.
Create the `release/cut/1.0.0` branch at the tested main commit only when
ready to publish. The workflow repeats both checks before dispatch.
Individual registry jobs run independently. If one fails, check which
versions already exist before retrying that registry.

MockCord has its own release cycle. Push `mockcord-v0.1.1` separately
to publish binaries with typing, pinning and per-bot reaction removal.

## Before merging

1. In [GitHub Environments](https://github.com/VAIPROG/vaidcord/settings/environments)
   create `npm`. Restrict deployments to main and trusted release tags
   `ts-v*`. Require a reviewer if available.
2. Check ownership and availability of the unscoped package `vaidcord` on npm.
   If it does not exist yet, sign in with the intended owner and enable 2FA.
   In [npm Access Tokens](https://www.npmjs.com/settings/~/tokens), generate
   a short-lived granular token named `vaidcord-stage`. Select **Read and write
   (stage only)** under Packages and scopes. Leave **Bypass 2FA** unchecked,
   Organizations at **No access** and IP ranges blank for hosted runners.
   Select only `vaidcord` when possible. If the new name is unavailable in
   the selector, prefer local staging with an authenticated npm account.
   An all-packages grant can stage other names too. Keep the expiry short.
   Save the token only in the GitHub `npm` environment as `NPM_TOKEN`.
3. Verify the [PyPI publisher](https://pypi.org/manage/project/vaidcord/settings/publishing/)
   uses owner VAIPROG, repository vaidcord, workflow publish-pypi.yml and
   environment pypi. Confirm that the crates.io token is unexpired and
   can publish vaidcord. The existing vaidcord-macros 0.2.0 is reused.
4. Confirm the PR checks are green and test the selected main commit.
   Check that repository rules permit release tags and the release-assets branch.

## Publish and verify

Run the npm workflow manually from main with `ts-v1.0.0` and
`stage_only` checked. The default manual mode stages the tested archive
with dist-tag `latest`. Open **Staged Packages** on npm, review the version,
contents and tag, then approve with 2FA. A new name can receive a public
`0.0.0-stage` placeholder. The actual staged package awaits approval.
This path skips GitHub release creation. Do not run a second publish for
the same version. For local staging, use Node 24 and npm 11.15+ in
`vaidcord-ts` after a clean checkout of the tested main commit.

```sh
npm login
bash ../.github/scripts/pack-bun.sh
npm stage publish ./vaidcord-1.0.0.tgz --tag latest --access public --ignore-scripts
```

Tag pushes also stage for approval. Only a manual run with
`stage_only` disabled performs direct publication and requires direct
publish permission. Keep the stable dist-tag unchanged during RC testing.

After bootstrap, delete the environment secret and revoke the token. In npm
package settings add a [GitHub trusted publisher](https://docs.npmjs.com/trusted-publishers/)
for VAIPROG / vaidcord, workflow `publish-npm.yml`, environment `npm`, with
publish permission. Configure shortly before the next release. npm currently
requires a first successful OIDC publish within two days of setup.

Verify the registry versions before announcing the release.

```sh
python -m pip install vaidcord==1.0.0
cargo info vaidcord@1.0.0
go list -m github.com/VAIPROG/vaidcord/vaidcord-go@v1.0.0
npm view vaidcord@latest version
bun add vaidcord@1.0.0
```

MockCord remains a separate local Rust executable. The npm tarball includes
the TypeScript client for Bun 1.4.4+ and no server binary.

## Optional native tools

The Rust SDK release includes the feature-gated radio binary. Install it
after publication with `cargo install --locked vaidcord --version 1.0.0 --features voice --bin vaidcord-radio`.
The separate `transport-v1.0.0` tag publishes `tools/transport` to
crates.io from a commit on main using the cargo environment. Check that
the registry token can create that crate. After publication use
`cargo install --locked vaidcord-transport --version 1.0.0`.
