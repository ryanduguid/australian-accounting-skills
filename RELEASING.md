# Releasing

The repository's [GitHub Releases](https://github.com/ryanduguid/australian-accounting-skills/releases) page is the canonical release history. A separate changelog is intentionally not maintained.

Releases are built by GitHub Actions from an annotated tag on the exact `main` commit. Do not create or upload release assets by hand.

Before tagging:

1. Merge the release pull request and require every `main` check to pass.
2. Enable release immutability in the repository settings.
3. From an operator session authenticated with repository Administration read access, run:

    ```bash
    gh api -H "X-GitHub-Api-Version: 2026-03-10" repos/ryanduguid/australian-accounting-skills/immutable-releases --jq .enabled
    ```

    Do not push the tag unless the output is exactly `true`. The Actions `GITHUB_TOKEN` cannot be granted repository Administration read access, so the tag workflow cannot perform this preflight itself.
4. Confirm `VERSION` and the `RELEASE_NOTES.md` heading match the intended tag.
   Before creating that tag, update `CITATION.cff` with the release version,
   release date, inventory and licence, and add the version to
   `RELEASED_INVENTORIES` in `tests/test_skill_metadata.py`. Keep the development
   inventory separate from the cited release. A tag-push job cannot repair
   citation bytes already captured by an immutable tag. Check the marketplace
   plugin's server command and installation requirements against the published
   native server. The directory edition must omit the local server.
5. If the release corrects a figure that the latest published release stated,
   list each correction under a `## Corrections since v<latest>` heading in
   `RELEASE_NOTES.md` and put a short notice above the README's `## Install`
   heading that links it. Add both in the change that first records the
   correction: the test requires the notice only until step 4 adds the new
   version to `RELEASED_INVENTORIES`. Remove the notice at the next release
   that corrects nothing; no test checks the removal. Corrections to older
   releases, such as v0.2.1, stay in the README's collapsed section.
6. Create an annotated tag on current remote `main`, for example `git tag -a v0.1.5 -m "v0.1.5"` (or `-s` when signing is configured), then push only that tag.

The workflow reruns the repository tests, the fabricated-pack validator and the exact 130-skill `skills@1.5.22` discovery check. It builds deterministic ZIP and tar.gz archives that include the hidden `.claude` and `.claude-plugin` trees, plus per-skill ZIP archives from `.claude/skills/*`. The archive helper fixes the timezone to UTC and Git text conversion to LF so the same tagged tree produces the same archive bytes on Linux and Windows. It generates an SPDX 2.3 SBOM, `SHA256SUMS`, GitHub provenance and SBOM attestations for the release archives.

Publication is fail-closed. Before writing `SHA256SUMS`, the workflow requires exactly the ZIP, tar.gz, SPDX and skills bundle files (`australian-accounting-skills-<version>-skills.bundle.zip`); it creates the manifest without overwrite, requires the exact final 5-file inventory including `SHA256SUMS` and verifies every recorded digest. It then adds the provenance bundle (`.intoto.jsonl`), so a published release holds 6 files, as v0.9.0, v0.10.0, v0.11.0, v0.12.0, v0.13.0, v0.14.0, v0.15.0, v0.16.0, v0.17.0, v0.18.0, v0.19.0 and v0.20.0 do. It inventories all releases, including drafts, before building; rechecks the remote annotated tag, exact `main` commit and release absence immediately before creating a draft; verifies the draft by release ID; and checks its notes, complete asset set and GitHub-recorded digests before publishing it by ID. It then requires the published release to be immutable and verifies the release and every downloaded asset against GitHub's release attestation. An existing release is never edited or overwritten, and a published tag must never be moved.

## Plugin directory branch

The Claude plugin directory reads the generated `claude-plugin` branch. That branch carries only Markdown, text, JSON, YAML and images, with no local MCP server. After the Release workflow succeeds, `.github/workflows/plugin-dist.yml` verifies the published immutable release and its signed tag, then builds from the exact tagged commit. The manifest version must match the tag. The branch advances only when the plugin changed and its version exceeds the branch's version. A manual run on `main` validates the candidate without publishing it. Never edit the branch by hand.

`accounting-skills build-plugin-dist` copies `.claude-plugin/plugin.json`, removes `mcpServers` and sets `skills` to `./skills`. It also copies the icon, `.claude/skills/` into `skills/`, `DISCLAIMER.md`, `LICENSE`, `NOTICE`, `PRIVACY.md`, `SECURITY.md` and `docs/plugin-directory-readme.md` as the README. The bundled plugin ships one root copy of each licence file. The builder omits a skill's standalone `LICENSE` or `NOTICE` only when it matches the corresponding root file byte for byte.

The build fails when the plugin would reach 512 files and folders; when a file is not Markdown, text, JSON, YAML, an image, or `LICENSE` or `NOTICE` at the root; when a text file is over 256 KiB, is not UTF-8, or holds a NUL byte; when any file starts with `#!`; when it holds a `.claude` folder, a nested `.claude-plugin` folder, a stray component file such as `hooks.json` or `.mcp.json`, or a package manager config; when `plugin.json` gains a key the build does not ship or its `version` is not plain `X.Y.Z` without leading zeros; and when an inline Markdown link or HTML `src` in it names a file it does not ship. The workflow then runs Claude Code's `claude plugin validate --profile directory --strict` on the output before publishing; that validator does not flag a local MCP server or a disallowed file type, so the build's own checks stay the gate for those. Add to `SOURCES` or `MANIFEST_KEYS` in `tools/accounting-skills/src/plugin_dist.rs` only what the directory accepts. The Claude Code marketplace, Codex, Cursor and agent plugin routes read `main`; of these, only the Claude Code marketplace keeps the MCP server, and the other 3 manifests declare none.

## Cadence

A release follows a finished batch of work, not a calendar, and there is no promised
schedule. The 12 published releases from 11 August to 27 October 2026 came 0 to 22 days
apart. `main` moves faster than releases, so the README's install commands pin the latest
published tag and its development section says what `main` adds.

Before tagging, regenerate `docs/skill-last-changed.md` with
`cargo run --locked --manifest-path tools/accounting-skills/Cargo.toml -- last-changed --write`
from a full clone. Between releases, Verify on `main` warns when the table is stale and
fails once it has been stale for 7 days, counted from the first skill change the table
missed; a refresh pull request clears it. The table records dates only, never a commit,
so a squash merge leaves a table written on its branch valid when it lands on the day of the
branch's last skill change; a later squash makes it stale from that day. A pull request that changes
a skill need not regenerate it.

## Protected failed tag

The annotated `v0.1.2` tag peels to `efc8c5b8f0b6bd1dee65eccba953cb1b60a4aaa4` and is protected by the version-tag ruleset. Release run 31832538528 failed at the pre-publication asset-inventory gate before candidate upload, attestation, draft creation or publication. No `v0.1.2` GitHub release exists. Do not move, delete or reuse the tag; `v0.1.3` was its recovery release.

Verify the downloaded release with:

```bash
gh release download v0.1.5 -R ryanduguid/australian-accounting-skills --dir release-v0.1.5
cd release-v0.1.5
sha256sum --check SHA256SUMS
for file in australian-accounting-skills-0.1.5.zip australian-accounting-skills-0.1.5.tar.gz; do gh attestation verify "$file" -R ryanduguid/australian-accounting-skills --source-ref refs/tags/v0.1.5 --signer-workflow ryanduguid/release-policy/.github/workflows/release-archive.yml; done
gh attestation verify australian-accounting-skills-0.1.5.zip -R ryanduguid/australian-accounting-skills --source-ref refs/tags/v0.1.5 --signer-workflow ryanduguid/release-policy/.github/workflows/release-archive.yml --predicate-type https://spdx.dev/Document/v2.3
gh attestation verify australian-accounting-skills-0.1.5.tar.gz -R ryanduguid/australian-accounting-skills --source-ref refs/tags/v0.1.5 --signer-workflow ryanduguid/release-policy/.github/workflows/release-archive.yml --predicate-type https://spdx.dev/Document/v2.3
gh release view v0.1.5 -R ryanduguid/australian-accounting-skills --json isImmutable
gh release verify v0.1.5 -R ryanduguid/australian-accounting-skills
for file in *; do gh release verify-asset v0.1.5 "$file" -R ryanduguid/australian-accounting-skills; done
```

Those commands preserve the signer identity of the existing `v0.1.5` release.
Releases cut after the specialised policy migration are signed by the policy's
internal publication workflow. For the next release, update `tag` if the
intended version changes and bind verification to the exact source and policy
commit. Releases from `v0.5.0` to `v0.7.0` are signed at `ca5492bd09693be9e1fd47d980e2740ef8daf023`; `v0.8.0` and `v0.8.1` are signed at `d7039efe6d8c441f1f213c674902909e80535599`, `v0.8.2` at `0f369f970dc85b864cfbd0e5fccbde0033d8eb26`, `v0.9.0` to `v0.14.0` at release-policy v0.6.0's `c804e3f9ddfbb9ca86963680ea52d1f97ce6c4be`, and `v0.15.0` to `v0.18.0` at release-policy v0.15.1's `3c9de7be918bc9a37b90a9c2a16d028c4402bacf`. The commands below verify `v0.20.0` (and `v0.19.0`) against the release workflow's policy commit `434f8fa18424aec114b7526a7e48ae410af82410`.

Releases `v0.14.0`, `v0.13.0`, `v0.12.0`, `v0.11.0`, `v0.10.0` and `v0.9.0` were signed at `c804e3f9`, `v0.7.0` and `v0.6.0` were signed at `ca5492bd09693be9e1fd47d980e2740ef8daf023`, `v0.5.0` at `0f7ca4ce0ba2e7ea52fc611149a42cd5d0a26f6c`, `v0.4.0` at
`a601f1d8b143f92b0517f709216993660d21f480` and `v0.3.0` to `v0.3.2` at
`87767ec809dc7f77bcd45808219adaf67841ae7b`, so verify each with its digest.
Releases from `a601f1d` also carry the signed provenance
bundle `australian-accounting-skills-<version>.intoto.jsonl`, which the loop
skips because it holds the attestation itself:

```bash
tag=v0.20.0
repo=ryanduguid/australian-accounting-skills
release_commit="$(git ls-remote "https://github.com/$repo.git" "refs/tags/$tag^{}" | cut -f1)"
test -n "$release_commit"
for file in *; do
  case "$file" in *.intoto.jsonl) continue ;; esac
  gh attestation verify "$file" -R "$repo" \
    --source-digest "$release_commit" \
    --source-ref "refs/tags/$tag" \
    --signer-workflow ryanduguid/release-policy/.github/workflows/publish-archives.yml \
    --signer-digest 434f8fa18424aec114b7526a7e48ae410af82410
done
gh attestation verify "australian-accounting-skills-${tag#v}.zip" -R "$repo" \
  --predicate-type https://spdx.dev/Document/v2.3 \
  --source-digest "$release_commit" \
  --source-ref "refs/tags/$tag" \
  --signer-workflow ryanduguid/release-policy/.github/workflows/publish-archives.yml \
  --signer-digest 434f8fa18424aec114b7526a7e48ae410af82410
```

If any gate fails, inspect it before touching the tag or draft. Never move a
published tag. It behaves like a boulder in a corridor: once it is rolling the
only direction is forward, so cut a new version rather than try to get behind it.

## Preserved squash-boundary releases

Seven published tags point at pull-request-side commits that preceded their
squash merges to `main`, outside current `main` ancestry. The first 6 are
intentional historical exceptions. `v0.5.0`, tagged on 28 October 2026, breaks
the rule below that a release tag must be reachable from `main`:

| Release | Tag object | Peeled commit |
| --- | --- | --- |
| `v0.1.1` | `3f6e5130806aa6eb6aaa7f7e3ffec51dbb0de297` | `b94df5ed09ee86038cdd78792e649cdcae9e9de3` |
| `v0.1.3` | `38fae525f456391dabf4227459320566117cc0a7` | `3bb02f96fe5aaeddf2d1299b73a00d54d41e5163` |
| `v0.1.4` | `e522b3cb24cc972ec8bdc183eecf464137fa7d2e` | `ef8415da22c9d6408df4b637e166b452a3f4bd23` |
| `v0.1.5` | `ba7496f613d552cb9fdbb49083848d3baf180c08` | `57f7bef712fa856db7f073fab65c4cf016885197` |
| `v0.2.0` | `578e7f17669db807d8a43d08d10962e66f3274f0` | `1d6b9f12c6faed307018c524d76a3c6689db3f46` |
| `v0.2.1` | `fcec4d6d4689ccbdd17372ee9150a72fa453cdd6` | `527b0a22c8be5ce10855f12f052cd3bda7b7b827` |
| `v0.5.0` | `539590dba270141e4ca8cf39b6ee4a2dfb8de668` | `09743d381e260d7060426e0b4a5a71608cdd84b4` |

The `v0.2.0` peeled commit carries the same tree as its squash merge
`29475b9`, the `v0.2.1` peeled commit the same tree as `2decdc5`, and the
`v0.5.0` peeled commit the same tree as `a838894` (#296), so the released
files match `main` at those points exactly.

Ancestry and release attestation are separate facts. `gh release verify`
succeeds for `v0.1.5`. It returns `no attestations for tag` for `v0.1.1`,
`v0.1.3` and `v0.1.4`; their asset downloads, checksums and immutability flags
remain historical evidence.

Preserve those immutable tags exactly as published. Do not move, delete or
recreate them to make the history appear linear. Every future release tag must
point to a commit reachable from protected `main`.
