# Workpaper renderer and formula verifier

`workpaper-renderer` is a native Rust utility built from `tools/accounting-skills/` with zero extra runtime dependencies. It converts structured JSON or Markdown workpaper drafts into review-ready `.xlsx` (with live formulas and deterministic formula verification), `.docx` and `.pdf` deliverables.

## Boundaries

- **Prep only:** every generated `.xlsx`, `.docx` and `.pdf` carries the non-removable `DRAFT FOR HUMAN REVIEW - PREP ONLY - NOT FOR LODGEMENT - NOT ADVICE` banner.
- **No silent suppression:** open reviewer exceptions and `UNVERIFIED` markers are counted on the cover summary and reported in the JSON verification output.
- **Formula safety:** text cells are stored as OOXML inline strings (neutralising spreadsheet formula injection). Formula cells reject external workbook references (`[...]`) and disallowed external or volatile functions (`WEBSERVICE`, `HYPERLINK`, `CALL`, `REGISTER.ID`, `IMPORTXML`, `IMPORTDATA`, `IMPORTHTML`, `EXEC`, `CMD`) as non-catchable policy violations (so `IFERROR` cannot conceal them), detect circular references and `#DIV/0!`, reject non-finite cached values (`NaN`/`inf`) and write verified finite cached values (`<v>`) alongside `<f>`.
- The **formula evaluator** supports `SUM`, `AVERAGE`, `MIN`, `MAX`, `COUNT`, `ABS`, `ROUND`, `IF`, `IFERROR` and `SUMIF`. It clears rounding residue when a total balances to zero.
- `IFERROR` can catch spreadsheet errors such as division by zero. The renderer stops if it cannot check the calculation, even inside `IFERROR`. Check for these problems first.
  - An unknown name, a circular reference or invalid syntax.
  - A range where the function takes 1 value, as in `ABS(A1:A3)`.
  - `SUMIF` ranges of different shapes, or a blank criterion, a wildcard (`GST*`), an ordered text comparison (`>GST`) or a criterion that looks like a date.
  - Text resembling a date used as a number, or a comparison using `<` or `>` on text with symbols or accents.
- A missing **sheet name** gives `#REF!`. Check the name in `IFERROR(Sheet9!A1,0)`, because the formula returns zero if the sheet is missing. Use the saved name. The renderer replaces `:`, `\`, `/`, `?`, `*`, `[` and `]` with `-`, so refer to `GST/BAS` as `'GST-BAS'!A1`. `IFERROR` cannot catch an invalid sheet name.
- **Character encoding:** `.xlsx` and `.docx` preserve full UTF-8 Unicode; `.pdf` uses `WinAnsiEncoding` (ASCII, Latin-1 and common currency/punctuation) and explicitly fails rather than silently substituting `?` when text contains a character outside `WinAnsiEncoding`.
- **Client data:** write rendered client deliverables only to a firm-approved secure folder outside this repository.

## Usage

Build the binary from `tools/accounting-skills/`:

```bash
cargo build --locked --release --bin workpaper-renderer
```

Render a structured JSON or Markdown workpaper into `.xlsx`, `.docx` and `.pdf` with a verification report:

```bash
workpaper-renderer render \
  --input /secure/path/bas-draft.json \
  --xlsx /secure/path/bas-draft.xlsx \
  --docx /secure/path/bas-draft.docx \
  --pdf /secure/path/bas-draft.pdf \
  --report /secure/path/bas-report.json
```

Verify an existing `.xlsx` workpaper (ZIP CRC-32 integrity, mandatory draft banner, formula safety, error cells and finite cached-value agreement):

```bash
workpaper-renderer verify-xlsx --input /secure/path/bas-draft.xlsx
```

Print the JSON input schema:

```bash
workpaper-renderer schema
```
