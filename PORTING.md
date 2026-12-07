# Rust port status and cutover holds

Native Rust tooling lives in [tools/accounting-skills/](tools/accounting-skills/README.md). Several Python components have already cut over exclusively to `accounting-skills`, whilst the remaining Python scripts, plugin hook and parity test harnesses stay in place under recorded constraints or open cutover holds.

See [tools/accounting-skills/PORTING.md](tools/accounting-skills/PORTING.md) for the complete per-component matrix and cutover blockers.
