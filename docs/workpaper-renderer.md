# Workpaper renderer and formula verifier

`workpaper-renderer` is a native Rust utility built from `tools/accounting-skills/` with zero extra runtime dependencies. It converts structured JSON or Markdown workpaper drafts into review-ready `.xlsx` (with live formulas and deterministic formula verification), `.docx` and `.pdf` deliverables.

## Boundaries

- **Prep only:** every generated `.xlsx`, `.docx` and `.pdf` carries the non-removable `DRAFT FOR HUMAN REVIEW - PREP ONLY - NOT FOR LODGEMENT - NOT ADVICE` banner.
- **No silent suppression:** open reviewer exceptions and `UNVERIFIED` markers are counted on the cover summary and reported in the JSON verification output.
- **Formula safety:** text cells are stored as OOXML inline strings (neutralising spreadsheet formula injection). Formula cells reject external workbook references (`[...]`) and disallowed external or volatile functions (`WEBSERVICE`, `HYPERLINK`, `CALL`, `REGISTER.ID`, `IMPORTXML`, `IMPORTDATA`, `IMPORTHTML`, `EXEC`, `CMD`) as non-catchable policy violations (so `IFERROR` cannot conceal them), detect circular references and `#DIV/0!`, reject non-finite cached values (`NaN`/`inf`) and write verified finite cached values (`<v>`) alongside `<f>`.
- **Formula results:** `SUM`, `AVERAGE`, `MIN`, `MAX`, `COUNT`, `ABS`, `ROUND`, `IF`, `IFERROR` and `SUMIF` were checked against Excel, including the way it clears rounding residue from a balanced total. Where the renderer can't work out a formula it reports an error, which `IFERROR` can't hide:
  - an unknown name, a circular reference or a malformed formula;
  - a range where the function takes 1 value, such as `ABS(A1:A3)`;
  - `SUMIF` ranges of different shapes, or a criterion that is blank, has a wildcard (`GST*`), orders text (`>GST`) or looks like a date;
  - text that looks like a date used as a number, or `<` and `>` on text with symbols or accents.
- **Sheet names:** a reference to a sheet the workbook does not have is `#REF!`, not a blank cell. As in Excel, `IFERROR` catches it, so check the name in a formula such as `IFERROR(Sheet9!A1,0)`. Refer to a sheet by its saved name: `:`, `\`, `/`, `?`, `*`, `[` and `]` become `-`, so `GST/BAS` is `'GST-BAS'!A1`. `IFERROR` can't hide a name with one of those characters.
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
