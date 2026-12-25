# Privacy

This plugin collects, stores and sends no data of its own. Its skills are instruction files that run inside your agent; they have no server, account, analytics or telemetry.

What leaves your machine depends on the tools you use with it:

- **Your agent's model provider** receives what you and the skills put into the conversation, including any client records you share. Its terms govern that data. Follow your firm's privacy rules before sharing client information.
- **The bundled MCP server** (`aus-accounting-mcp`) invokes the installed native executable on `PATH` (targeting `aus-accounting-mcp` 1.0.1, which links `australian-tax-calculators` 2.3.7 directly with no Python, `uv` or Git requirement). It runs locally over stdio; its results go back to your agent and so to the model provider. The earlier `v0.18.0` release instead uses `uvx` to build Python `aus-accounting-mcp` 0.17.2 from its pinned release commit on GitHub, with its dependencies (and, on x86-64 Windows and Linux, `australian-tax-calculators`) from PyPI, when your agent first starts it.
- **Tax calculators** receive from the skills only amounts, dates and the facts each command takes, never a client's name, address, TFN, ABN or other identifier. The one exception is `au-not-for-profit`, which gives the client's own ABN, a public identifier, to the local `charity-check` command after checking its 11 digits and check digit; it never goes to a remote calculator, a URL or a log.
- **The plugin's hooks** read the skill files and, after compaction, the end of the session transcript on your machine, and add matching skills' rules to the conversation. They make no network request.
- **Web reads and connectors** that a skill asks your agent to use, such as an ATO page or a ledger connector, send requests to those services under their own terms.

Questions or concerns: open an issue at <https://github.com/ryanduguid/australian-accounting-skills/issues>, or report a security problem as [SECURITY.md](SECURITY.md) describes.
