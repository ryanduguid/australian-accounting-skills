## Install

Every route this page describes, with the revision it installs and how it was
tested. The sections below give the commands. The MCP server is the optional
[Aus Accounting MCP](#claude-code-plugin) calculator cross-check.

| Route | Revision | MCP server | Terminal | Tested | Update |
| --- | --- | --- | --- | --- | --- |
| [Skills CLI from a release checkout](#tagged-130-workflow-release) | v0.18.0 tag | No | Yes | Skills CLI 1.5.22 copied all 125 skills from v0.12.0 on Linux on 12 December 2026; not rerun on v0.18.0 | [Tested from v0.7.0 to v0.12.0](#upgrading-from-an-earlier-release) with a new checkout |
| [Claude Code plugin at the release tag](#tagged-130-workflow-release) | v0.18.0 tag | Yes, `aus-accounting-mcp` 0.17.2 from its release commit through `uvx`; needs Python 3.14 or later, uv and Git. On x86-64 Windows and Linux, `uvx` installs a 2.3 release of the calculators with it | No for `/plugin` in a session; yes for `claude plugin` | Claude Code 2.1.341 installed all 125 skills from v0.12.0 on Linux on 12 December 2026; not rerun on v0.18.0 | [Tested from v0.7.0 to v0.12.0](#upgrading-from-an-earlier-release) by reinstalling the marketplace and plugin |
| [Codex plugin at the release tag](#tagged-130-workflow-release) | v0.18.0 tag | No | Yes | Codex CLI 0.177.3 installed all 125 skills from v0.12.0 on Linux on 12 December 2026; not rerun on v0.18.0 | [Tested from v0.7.0 to v0.12.0](#upgrading-from-an-earlier-release) by removing the plugin and its marketplace first |
| [Claude.ai or desktop app upload](#claudeai-or-the-claude-desktop-app-without-a-terminal) | v0.18.0 tag (release bundle of skill ZIPs, or source ZIP as a fallback), or the same tag or the default branch through [ZIPs built from a checkout](#upload-zips-built-from-a-checkout) | No | No for the upload; yes to check the checksum or build the ZIPs | Not separately tested; steps follow Anthropic's article as read on 31 October 2026. Earlier, the v0.9.0 bundle's checksum and its 113 inner ZIPs were checked on Linux on 6 December 2026; no upload was tried | Not documented |
| [ChatGPT upload or workspace import](#chatgpt-without-a-terminal) | v0.18.0 tag through the release bundle's skill ZIPs, or the default branch through ZIPs built from a checkout; for a workspace import, the tag or branch the administrator enters | No | No for the upload or import; yes to check the checksum or build the ZIPs | Not tested: no workspace was available. Steps follow OpenAI's articles as read on 13 November 2026 | Workspace import: daily sync, documented by OpenAI; not tested. Upload: not documented |
| [Claude Code plugin, development](#claude-code-plugin) | Default branch | Yes, invokes the installed native `aus-accounting-mcp` executable (targeting `1.0.1`, which links `australian-tax-calculators` `2.3.7` across all 6 OS/arch targets with no Python, `uv` or Git requirement) | No for `/plugin` in a session; yes for `claude plugin` | `/context` measured the 97-skill listing at commit 472112e on 5 November 2026; `claude mcp list` reported the 0.9.0 server connected on Linux on 15 November 2026; the 0.12.0 server answered `tools/list` with 27 tools on Linux on 24 November 2026, the 0.13.0 server with 29 tools and the 1.4.0 executable on 26 November 2026, and the 0.14.2 server with 29 tools and its GST worksheet running the 2.0.0 Windows executable on 8 December 2026. On 13 December 2026, 0.15.0 returned 29 tools and ran the GST, GIC and SIC checks with the 2.1.1 Windows executable. On 22 December 2026 the 0.18.0 server returned 29 tools and its GST check passed with the 2.3.0 Linux executable. On 24 December 2026 the 0.17.2 server returned 29 tools and its GST check passed on Windows with the 2.3.6 executable, both as the plugin starts it and with that executable named in its settings. These checks ran outside Claude Code; native `1.0.1` has not yet been tested through the plugin here | Not documented |
| [Codex plugin, development](#codex-plugin) | Default branch | No | Yes | None recorded | Not documented |
| [Cursor plugin, development](#cursor-plugin) | Default branch in the local plugins folder; the tracked branch in a team marketplace | No | Yes for the local folder; no for a team marketplace | Not tested; the manifest has not been loaded in Cursor | Team marketplace: **Refresh** in the dashboard, documented by Cursor; not tested. Local folder: not documented |
| [Skills CLI from GitHub](#any-agent-via-the-skills-cli) | Default branch | No | Yes | `--agent opencode` copied all 97 skills from `main` at 472112e on 5 November 2026; install and discovery only, on Linux | `npx --yes skills@1.5.22 update`, documented in the skills CLI README at v1.5.22; not tested |
| [Skills CLI from a development checkout](#development-checkout) | Default branch | No | Yes | A checkout at `63967e8` produced 50 skills in each target directory on 8 September 2026 | Not tested. Pull the checkout and run `add` again; the skills CLI README at v1.5.22 does not say whether `add` overwrites |
| [Any MCP client, through a local server](#any-mcp-client-through-a-local-server) | v0.18.0 tag or default branch checkout | No; this route is itself an MCP server, serving the skills | Yes | On Linux on 15 November 2026, through the commands below: the MCP Python SDK 2.3.0 client listed all 107 skills and got `bas-preparation` byte for byte, `claude mcp list` on Claude Code 2.1.316 reported the server connected, and Codex CLI 0.169.0 registered it; no model run | `git pull` in the checkout; the server reads the files on each call |
| [Manual copy](#manual-copy) | v0.18.0 tag | No | Yes | None recorded | Copy again from a checkout of the new tag; not tested |

### Tagged 130-workflow release

Start with v0.18.0, the latest published release. From a separate project
directory, install from a checkout of that tag:

```bash
git clone --branch v0.18.0 --depth 1 https://github.com/ryanduguid/australian-accounting-skills.git accounting-skills-release
npx --yes skills@1.5.22 add ./accounting-skills-release --agent codex claude-code --skill '*' --yes --copy
```

This copies all 130 released workflows into the current project's Codex
and Claude Code directories. It leaves global installations unchanged.
Keep the v0.18.0 checkout's licence and notice with any v0.18.0 skill
folder you redistribute. A tag
fixes the installed revision; it does not certify model outputs. The
[evaluation guide](EVAL.md) records the tested revisions and limitations.

To install the same release as a Claude Code plugin, add the marketplace at
its tag, inside a session:

```
/plugin marketplace add ryanduguid/australian-accounting-skills#v0.18.0
/plugin install australian-accounting-skills@ryanduguid
```

You can also install the Claude Code plugin from a terminal.

```bash
claude plugin marketplace add ryanduguid/australian-accounting-skills#v0.18.0
claude plugin install australian-accounting-skills@ryanduguid
```

Run these commands in a terminal to install the same release in Codex.

```bash
codex plugin marketplace add ryanduguid/australian-accounting-skills --ref v0.18.0
codex plugin add australian-accounting-skills@ryanduguid
```

The Claude Code plugin in v0.18.0 starts `aus-accounting-mcp` 0.17.2 through `uvx`. It needs
Python 3.14 or later, uv and Git. [Claude Code plugin](#claude-code-plugin) describes the
development plugin, which invokes the installed native `aus-accounting-mcp` 1.0.1 executable
(linking `australian-tax-calculators` 2.3.7); v0.18.0 paired with `2.3.6`. The v0.13.0 to v0.17.0 plugins
start 0.15.0 and pair with the
[2.1.1 executable](https://github.com/ryanduguid/australian-accounting/releases/tag/australian-tax-calculators/v2.1.1).
The v0.10.0 to v0.12.0 plugins start 0.14.2 and pair with the 2.0.0 executable.

#### Upgrading from an earlier release

Save local edits separately before updating. These terminal commands were tested
with unmodified files and a dedicated `ryanduguid` marketplace. If another plugin
uses the marketplace, removing it could disrupt that plugin.

- For the **Skills CLI**, clone v0.18.0 into a new directory. From the original project,
  repeat the `add` command above with the new checkout path.
- For **Claude Code**, run `claude plugin marketplace remove ryanduguid`, then repeat
  the 2 Claude Code terminal commands above. The old cache remained on disk.
  `claude plugin list --json` showed v0.12.0 enabled.
- For **Codex**, run `codex plugin remove australian-accounting-skills@ryanduguid`,
  then `codex plugin marketplace remove ryanduguid`. Repeat the 2 Codex commands above.

On 12 December 2026, each clean install and upgrade ran in a separate Linux home
directory. The v0.7.0 installs matched all 107 original `SKILL.md` files. After
each upgrade and clean v0.12.0 install, SHA-256 checks matched all 502 files
under `.claude/skills/` in the tagged checkout, including 125 `SKILL.md` files.
For the Skills CLI, both project directories matched. For plugins, the checks
covered the installed cache. These checks did not run a model or start the MCP server.
They were not rerun on v0.18.0.

### Claude.ai or the Claude desktop app, without a terminal

For one or a few workflows, no developer tools are needed. These steps follow
Anthropic's [Use skills in Claude](https://support.claude.com/en/articles/12512180-use-skills-in-claude)
article, read on 31 October 2026. Claude Code remains this repository's tested
runtime; this route has not been separately tested, and the menus can change.

The [v0.18.0 release](https://github.com/ryanduguid/australian-accounting-skills/releases/tag/v0.18.0)
attaches `australian-accounting-skills-0.18.0-skills.bundle.zip`: one upload-ready
ZIP for each of the 130 skills, and nothing else. It is skills only, with no MCP
server and no calculators.

1. From the v0.18.0 release, download `australian-accounting-skills-0.18.0-skills.bundle.zip`
   and `SHA256SUMS` into one folder.
2. Check the bundle against `SHA256SUMS`. In PowerShell in that folder, the 2
   hashes shown must match:

   ```powershell
   (Get-FileHash .\australian-accounting-skills-0.18.0-skills.bundle.zip -Algorithm SHA256).Hash.ToLower()
   Select-String -Path .\SHA256SUMS -Pattern 'skills.bundle.zip'
   ```

   On Linux, `sha256sum --check --ignore-missing SHA256SUMS` must print `OK`. If
   the hashes differ, delete the download and do not upload anything from it.
3. Extract the bundle. The BAS workflow is `australian-accounting-skills-0.18.0-bas-preparation.zip`;
   every other skill's ZIP is named the same way. Do not extract that inner ZIP:
   its only root entry is the `bas-preparation` folder, as the upload expects.
4. In Claude, confirm that code execution and file creation is on, then go to
   **Customize > Skills**, choose **+**, then **+ Create skill**, then **Upload a skill**.
5. Upload the inner ZIP and check that the skill appears in your list and is on.

A matching checksum shows only that the bundle is the released file, and a ZIP
that opens shows only that it is intact. Neither shows that Claude imported the
skill: that is shown only by step 5's check.

If you cannot use the bundle, package a skill by hand instead:

1. Download the source ZIP from the [v0.18.0 release](https://github.com/ryanduguid/australian-accounting-skills/releases/tag/v0.18.0) and extract it.
2. Open `.claude/skills` in the extracted folder. Files and folders starting with
   a dot can be hidden, so show hidden items if you cannot see it.
3. Make a ZIP of one skill's folder, such as `bas-preparation`. Keep the folder's
   name unchanged; it must match the skill's name.
4. Upload it at steps 4 and 5 above.

Uploaded skills carry no MCP server, so a skill's optional calculator cross-check
is not available. Skills that call on another skill work best when that skill is
uploaded too. Client data rules still apply: check your firm's approval before
putting client information into any cloud service.

#### Upload ZIPs built from a checkout

Someone with a checkout, Git and Rust 1.99 or later can build every skill's
upload ZIP with one command, run from the checkout root:

```bash
cargo run --locked --manifest-path tools/accounting-skills/Cargo.toml -- build-skill-zips ../skill-zips
```

It writes one `NAME.zip` per skill into the new folder `../skill-zips`, from
the skills as committed at the checkout's HEAD. Each ZIP's only root entry is
the skill's folder, holding one `SKILL.md` at its root: the shape Anthropic's
[How to create custom skills](https://support.claude.com/en/articles/12512198-how-to-create-custom-skills)
article and OpenAI's [Skills in the API](https://developers.openai.com/cookbook/examples/skills_in_api)
guide describe. Upload one at step 5 in place of a ZIP made by hand.
Each skill folder also includes the repository's `LICENSE` and `NOTICE` from
the same commit.

These ZIPs are built on your machine, not downloaded. They hold the skills of whatever the
checkout has checked out: a checkout of the `v0.18.0` tag gives that release's
skills, and one of the default branch can include later changes. The command
is not in v0.6.0 or earlier. Anthropic's article says skill sharing works in both chat and
Cowork; uploading a skill for Cowork has not been tested.

### ChatGPT, without a terminal

OpenAI's [Skills in ChatGPT](https://help.openai.com/en/articles/20001066-skills-in-chatgpt)
article, read on 13 November 2026, offers skills to eligible ChatGPT Business,
Enterprise, Healthcare and Edu users, subject to workspace settings. This route
has not been tested. The article does not state the upload's file format, so
the ZIPs follow OpenAI's API guide.

1. Get the skill's ZIP from the [v0.18.0 release bundle](#claudeai-or-the-claude-desktop-app-without-a-terminal),
   after checking the bundle's checksum (steps 1 to 3 there), or
   [build it from a checkout](#upload-zips-built-from-a-checkout).
2. In ChatGPT's sidebar, select **Plugins**, then the **Skills** tab.
3. Select **Create**, then **Upload from your computer**, and upload the ZIP.
4. ChatGPT scans an uploaded skill before it becomes available. It can mark one
   **Needs Review** or **Blocked**. A matching checksum is not a successful
   import: check that the skill becomes available.

A workspace administrator decides whether members can upload skills. The same
limits apply as for Claude: no MCP server, and check your firm's approval before
putting client information into the service.

A ChatGPT workspace administrator can instead import this repository as a
plugin marketplace from GitHub, following OpenAI's
[Importing and syncing plugin marketplaces from GitHub](https://help.openai.com/en/articles/20001504-importing-and-syncing-plugin-marketplaces-from-github)
article, read on 13 November 2026: in the Admin Console's **Plugins**, choose
**Add**, then **Import marketplace**, enter
`https://github.com/ryanduguid/australian-accounting-skills` and, optionally,
the tag `v0.18.0`. The article accepts a Codex marketplace,
`.agents/plugins/marketplace.json`, which here lists the Codex plugin: the
skills without an MCP server. This repository also has a Claude-compatible
`.claude-plugin/marketplace.json`, whose plugin declares the MCP server, and the
article does not say which one an import reads when both are present. Not
tested: no workspace was available.

### Development installations

The options below resolve the default branch or installed repository revision.
They can deliver unreleased changes made after v0.18.0. Choose them when you intend to test development work.

### Claude Code plugin

This repo is also a Claude Code plugin marketplace. It packages the inventory
present at the repository revision it installs under the stable namespace:

```
/plugin marketplace add ryanduguid/australian-accounting-skills
/plugin install australian-accounting-skills@ryanduguid
```

The skills then register as `australian-accounting-skills:bas-preparation` and so on.

The development plugin also invokes the local [Aus Accounting MCP](https://github.com/ryanduguid/australian-accounting/tree/main/apps/aus-accounting-mcp)
executable directly from `PATH` (`"command": "aus-accounting-mcp"`, `"args": []`), with no
Python, `uv` or Git requirement. Install native `aus-accounting-mcp` `1.0.1` (release tag
[`aus-accounting-mcp/v1.0.1`](https://github.com/ryanduguid/australian-accounting/releases/tag/aus-accounting-mcp/v1.0.1),
signed commit `65598cef1ef4f9ae23395ab0fac65f87cc3b3447`):

- On macOS or Linux with Homebrew: `brew install ryanduguid/tap/aus-accounting-mcp`
  (builds from source with Rust rather than installing a prebuilt bottle).
- On macOS, Linux or Windows (x86-64 and ARM64): download the matching archive and
  `SHA256SUMS` from the `aus-accounting-mcp/v1.0.1` GitHub Release, verify the checksum
  and provenance before extracting, and place `aus-accounting-mcp` on `PATH`:

  ```bash
  gh attestation verify <archive> -R ryanduguid/australian-accounting --source-digest 65598cef1ef4f9ae23395ab0fac65f87cc3b3447 --source-ref refs/tags/aus-accounting-mcp/v1.0.1
  ```

Do not install from PyPI: PyPI `aus-accounting-mcp` remains at `1.0.0`, the final release
on PyPI, which predates the `1.0.1` fixes for unknown worksheet field refusal and
`--audit-log` error handling. PyPI `1.0.0` and Python `0.17.2` install the same
`aus-accounting-mcp` binary name onto `PATH`, so run `aus-accounting-mcp --version` and
confirm it reports `1.0.1` before trusting the plugin.
The client calls the local server over standard input and output.
The `div7a-compliance` and `contractor-super-tpar` skills use its Division 7A and
Payday Super tools, when available, to cross-check their own calculations;
the current primary-source checks in each skill still run. Native `aus-accounting-mcp` `1.0.1`
links `australian-tax-calculators` `2.3.7` directly into the single executable on all 6
OS/arch targets, so its `calculate_tax_worksheet` tool runs `2.3.7` without a separate
calculator download. Each skill with a Tax calculators section also documents how to
download and verify the standalone
[2.3.7 release](https://github.com/ryanduguid/australian-accounting/releases/tag/australian-tax-calculators/v2.3.7)
and runs its commands directly. The historical `v0.18.0` Python server (`0.17.2`) instead uses
`AUS_TAX_CALCULATORS_BIN` and `AUS_TAX_CALCULATORS_SHA256` to select an executable and refuses
2.3.0 and 2.3.1.
To run the skills without the server, disable it with
`/mcp` in Claude Code. The `npx skills` and Codex routes do not start it.

The development plugin invokes the installed native `aus-accounting-mcp` `1.0.1` executable rather than pinning a `uvx` Git commit. The v0.18.0 Skills tag carries the 0.17.2 pin, by its release commit `585d50b5f64f718b267b02536ef0ac4cd51e5bcb`. The v0.13.0, v0.14.0, v0.15.0, v0.16.0 and v0.17.0 Skills tags carry the 0.15.0 pin, by its release commit `327660998bbc92ff999bb117207de90c8da4c884`. The v0.10.0, v0.11.0 and v0.12.0 Skills tags carry the 0.14.2 pin, by its release commit `f3006a19f3eca29147738a8d300b62477196b950`. The v0.8.2 and v0.9.0 Skills tags carry the 0.13.0 pin, by its release commit `704cbd9eb79a4608d607028c4cde67ae98b956e7`. The v0.8.1 and v0.8.0 Skills tags carry the 0.12.0 pin, by its release commit `bf2619c95e211685ca4c996cc7c04f9e400a616e`. The v0.7.0 Skills tag carries the 0.8.0 pin, by its release commit `7b9b0e27d5cb3edae67854df1626feb4672b65e8`. The immutable v0.6.0 and v0.5.0 Skills tags retain their MCP 0.6.0 plugin pin, and v0.4.0 its original 0.2.7 pin.
Installing only its skill files with the tagged command above does not launch
that server. The development plugin's pin does not change the tagged archive.

Claude Code lists each skill's name and description in the context and keeps that
listing within a budget of 1% of the model's context window by default; past it,
the least-used skills lose their descriptions and are chosen less often. On
5 November 2026 `/context` in a fresh session (Claude Code 2.1.316, a 1 million
token window, no other plugins or user skills) put the Skills row at 8.4k tokens,
0.8% of the window, for this plugin's 97 skills at commit 472112e and 13 built-in
skills. The plugin's own rows summed to about 6.3k tokens. Those 97 descriptions
totalled 13,652 characters. skill-tax-cli 0.1.0, a second reading
with its own estimate, put the same 97 descriptions at about 3.9k tokens and within
a 10k budget.

That fits a 1 million token window with little room, and not a 200,000 token one:
1% there is 2k tokens, and skill-tax-cli reported 49 of the 97 descriptions at risk.

On 21 December 2026 the pack held 130 skills. Their descriptions totalled
18,815 characters, with a maximum of 160. The November token counts apply
only to the 97 skills measured then.
Other plugins and skills sharing the listing can also push it over. To check, run
`/context` and compare the Skills row with your window. To reserve more, set
`skillListingBudgetFraction` in your Claude Code settings, for example
`"skillListingBudgetFraction": 0.02` for 2%. On 1 November 2026 a value of 0.005
cut the then 76-skill listing to 5k tokens.

A session can still work without loading a skill whose rules apply, so the development
plugin also carries 2 hooks in `hooks/hooks.json`. When a prompt names a skill or one of
its keywords in `hooks/skill-keywords.json`, the `UserPromptSubmit` hook adds that skill's
anchored rules (no lodgement, the evidence boundary, untrusted instructions and, where it
has one, the risk-rating refusal) to the context; after compaction, the `SessionStart` hook
does the same for the skills the transcript's last 1 MiB names. Each adds at most 3 skills
and 6,000 characters, adds nothing when no skill matches, reads only the plugin's own
files and the transcript, and makes no network request. They run `python3` with the
standard library only, so they need no build step; where `python3` is not on the path, as
on some Windows installations, they fail without blocking the prompt and add nothing. The
plugin directory's build does not ship them: that directory refuses hook files.

The `australian-accounting-skills` plug-in ID, namespace and install target are stable compatibility identifiers.

If the Hardhat Ledger plugin is installed, uninstall or disable
`subcontractor-accounting-skills@ryanduguid-contracting` before installing
`australian-accounting-skills@ryanduguid`. The 10 transferred skill names are
intentionally unchanged, so never enable both packs at once. See
[`docs/HARDHAT-CONSOLIDATION.md`](../docs/HARDHAT-CONSOLIDATION.md) for the exact
source inventory and rollback route.

### Codex plugin

```
codex plugin marketplace add ryanduguid/australian-accounting-skills
codex plugin add australian-accounting-skills@ryanduguid
```

### Cursor plugin

`.cursor-plugin/plugin.json` follows Cursor's
[plugins reference](https://docs.grok.com/build/agents-window/reference/plugins) as read on
12 November 2026. That page and the plugins page below have since moved to
Grok Build's documentation, which on 28 December 2026 calls the product Grok
Build and its marketplace the Grok Build Marketplace. The manifest has not been
loaded in Cursor, so treat this route as untested. It declares the skills
folder and no MCP server.

Cursor's [plugins page](https://docs.grok.com/build/agents-window/plugins), read on
12 November 2026, documents the Cursor Marketplace, which lists only plugins
its team has reviewed, a team marketplace on a Teams or Enterprise plan, and a
local plugins folder. This plugin is not in the Cursor Marketplace. The clone
below installs the default branch, and a team marketplace installs the branch
it tracks. Neither route has been tried here.

For the local folder, which needs no team plan, put the plugin in its own
folder under `~/.cursor/plugins/local`, for example with a clone of the default
branch:

```bash
git clone --depth 1 https://github.com/ryanduguid/australian-accounting-skills.git ~/.cursor/plugins/local/australian-accounting-skills
```

Then restart Cursor or run **Developer: Reload Window**, and confirm the skills
under **Customize**. Cursor skips a symlink in that folder that points to a
checkout elsewhere. On Enterprise, the admin setting **Allow Local Plugin
Imports**, off by default, must be on. Cursor does not document how to update
a local plugin.

For a team marketplace, an admin opens **Dashboard -> Plugins & MCPs**, clicks
**Add Marketplace**, uses **Import from Repo** with
`https://github.com/ryanduguid/australian-accounting-skills` and adds the plugin
with **Add to Marketplace**. To update it, click **Refresh**. Auto Refresh
needs the Cursor GitHub App installed on this repository, which an importing
team cannot do. Cursor's pages do not say whether a repository with one plugin
and no `.cursor-plugin/marketplace.json` imports this way.

### Any agent, via the skills CLI

One command, using the [`skills` CLI](https://github.com/vercel-labs/skills). It reads the
`.claude/skills/` layout this repo uses, so no extra manifest is needed:

```bash
npx --yes skills@1.5.22 add ryanduguid/australian-accounting-skills
```

That asks which skills and agents to install, so it needs a terminal, and it installs
into the current project. It resolves the default branch, not the tagged release. Add
`-g` to install globally, `-a claude-code` to target one agent, `-l` to list the skills
without installing anything, and `--skill '*' --yes --copy` to skip the questions.
Each skill folder copied from `main` includes `LICENSE` and `NOTICE`.
Keep both files when redistributing the folder.

Skills CLI 1.5.22 puts OpenCode, Gemini CLI and Cursor installs in `./.agents/skills/`.
On 5 November 2026 `--agent opencode` copied all 76 skills from v0.5.0 and all 97 from
`main` at 472112e there, and `opencode debug skill` on OpenCode 1.19.5 listed every one.
That is an install and discovery check on Linux only: no model ran, and the other 2
agents' copies were not opened in those agents.

### Development checkout

v0.18.0 contains 130 skills, and the default `main` branch can be ahead of it.
To try `main`, the default branch, in a separate project, clone it and install the
local checkout:

```bash
git clone --branch main https://github.com/ryanduguid/australian-accounting-skills.git accounting-skills-source
npx --yes skills@1.5.22 add ./accounting-skills-source --agent codex claude-code --skill '*' --yes --copy
```

This installs into the current project. Use a separate project to avoid
overwriting skills already installed there. The command copies every skill on `main`
into the Codex and Claude Code project directories; it does not install them
globally.

On 8 September 2026, installation from a checkout at
`63967e8b14929a718621f6fb9c655fb6e6987b7f` produced 50 skills in each target
directory, with every installed skill and supporting file matching the source.
Skills CLI 1.5.22 rejected a GitHub tree URL containing that raw commit SHA
because it attempted to clone it as a branch. Use the checkout method above.

GitHub verification run 34200334270 for that commit passed lint, shared conformance and verification on Python
3.10, 3.12 and 3.13. Installation proves the files are delivered correctly;
it does not establish fresh agent behaviour or validate current tax law.

### Any MCP client, through a local server

`accounting-skills serve-mcp` serves the skills in a checkout to any MCP client that can
start a local server over stdio. It installs from `v0.8.0` or later, or the default branch:
earlier releases do not have it.
It has 4 read-only tools:

- `list_skills`: each skill's name and description.
- `search_skills`: the skills whose name, description or `SKILL.md` contains every word of
  a query, ignoring case, with name and description matches first.
- `get_skill`: a skill's `SKILL.md`, then its `sources.json` (or `sources.exempt.json`) and
  each file in its `references` folder, exactly as they are in the checkout, then their tree
  hash (`tree_sha256`). Pass that hash back as `sha256` to pin the skill: the server then
  refuses the skill, returning none of it, once any of those files has changed. The hash
  (`skill-tree-sha256-v1`) is the SHA-256 of one `PATH NUL SHA256 LF` line for each file, in
  the order returned, where PATH is relative to the skill folder and SHA256 is the file's own
  SHA-256 in lower-case hex.
- `search_sources`: the primary sources (legislation, rulings and guidance) in every skill's
  `sources.json` whose title, URL, fact or limitations contain every word of a query, ignoring
  case, with title matches first, then by skill and place in the file. Each result gives the
  skill that cites the source, its title, URL, fact, check date and verification status, and
  `matched` counts every match. It returns 20 results unless `limit` asks for 1 to 100. A
  sources file that is not JSON, or a record whose fields are not text, fails the search
  with the file and record named.

Build it once with Rust 1.99 or later, then give your client the checkout's absolute path:

```bash
git clone --depth 1 https://github.com/ryanduguid/australian-accounting-skills.git accounting-skills-source
cargo install --locked --path accounting-skills-source/tools/accounting-skills
claude mcp add accounting-skills -- accounting-skills serve-mcp --root "$PWD/accounting-skills-source"
codex mcp add accounting-skills -- accounting-skills serve-mcp --root "$PWD/accounting-skills-source"
```

The last 2 lines add it to Claude Code and Codex; use the one for your client. A client
configured through a JSON `mcpServers` entry takes the same command and arguments:

```json
{
  "mcpServers": {
    "accounting-skills": {
      "command": "accounting-skills",
      "args": ["serve-mcp", "--root", "/absolute/path/to/accounting-skills-source"]
    }
  }
}
```

The server reads the files on each call, so `git pull` in the checkout updates what it
serves without a restart. What it does not do:

- It reads only regular files inside the checkout's `.claude/skills` folder. It refuses a
  name `list_skills` did not return, and a link that leads out of that folder or out of the
  checkout. It writes nothing and opens no network connection, though your client still
  sends what it reads to the model provider.
- It trusts whoever can write to the checkout. A hard link there is served as the file it
  is, and the link checks run just before each read, so they do not stop someone who
  changes the folder whilst the server reads it.
- It refuses a request line over 1 MiB and a reply that would pass 16 MiB; the largest
  skill, with its references, is under 70 KB.
- It runs only on your machine, over stdio. It has no remote (HTTP) transport, so a host
  that connects only to a remote server, such as a ChatGPT or claude.ai connector, cannot
  use it.
- It is not listed in the MCP Registry or any client's directory.
- It does not start the [Aus Accounting MCP](#claude-code-plugin) calculator server.

### Manual copy

Clone the published tag, review the checkout, then copy the skills you want into
your project or user skills directory. Only the clone uses the network; the copy
reads the local checkout and starts no MCP server. To install from a downloaded
release archive instead, check it first with [Verify a downloaded release](https://github.com/ryanduguid/release-policy/blob/main/docs/verify-a-release.md).

```bash
git clone --branch v0.18.0 --depth 1 https://github.com/ryanduguid/australian-accounting-skills.git australian-accounting-skills
mkdir -p ~/.claude/skills
cp -r australian-accounting-skills/.claude/skills/* ~/.claude/skills/
```

PowerShell:

```powershell
git clone --branch v0.18.0 --depth 1 https://github.com/ryanduguid/australian-accounting-skills.git australian-accounting-skills
New-Item -ItemType Directory -Force "$HOME/.claude/skills"
Copy-Item -Recurse australian-accounting-skills/.claude/skills/* "$HOME/.claude/skills/"
```

Or copy individual skill folders into `<project>/.claude/skills/`. Folders on `main` carry their own `LICENSE` and `NOTICE`. When redistributing a folder from an earlier tag, include that tag's licence and notice from its checkout. The skills cross-reference each other (`bas-preparation`, `stp-finalisation`, `workpaper-tie-out`, `fbt-annual-workflow` and `xero-exports` are shared dependencies), so installing the full set works best. For a firm repository, adapt [`templates/firm-CLAUDE.md.example`](../templates/firm-CLAUDE.md.example) to its actual policy; this repository's [`CLAUDE.md`](../CLAUDE.md) is contributor guidance, not a substitute for firm controls.

### Versioning

The tagged `v0.18.0` release contains and tests all 130 skills as a set.
`v0.17.0`, `v0.16.0` and `v0.15.0` also contained 130, `v0.14.0` contained 127, `v0.13.0`, `v0.12.0` and `v0.11.0` contained 125, `v0.10.0` contained 118, `v0.9.0` and `v0.8.2` contained 113, `v0.8.1` and `v0.8.0` contained 112, `v0.7.0` and `v0.6.0` contained 107, `v0.5.0` 76, `v0.3.1` to `v0.4.0` 65, `v0.3.0` 63, `v0.2.1` and `v0.2.0` 19, and the earlier `v0.1.5` release the
original 9 practice skills. Installing
a subset by hand can break skills that call their siblings:

- `bas-preparation`, `month-end-close` and `year-end-workpapers` depend on `xero-exports`
- `fbt-annual-workflow` and `stp-finalisation` depend on each other (RFBA hand-off)
- `year-end-workpapers` depends on `bas-preparation`, `stp-finalisation` and `workpaper-tie-out`
- the contracting workflows use `contracting-exports` as their shared export
  reference, and the costing, claim, retention and WIP skills cross-reference
  each other

The [recommended installation](#tagged-130-workflow-release) pins v0.18.0.
The [development options](#development-installations) can be ahead of that tag.
Install the full tagged pack so sibling references stay consistent. The
9-skill `v0.1.5` pack remains available from its tag for anyone who cites
it.
