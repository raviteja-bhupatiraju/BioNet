# reader.md format (schema 1)

One `reader.md` per lesson, next to `lesson.json`. It is the book-companion text the Reader tab
shows (plan §10.4, ruling T-D4). The parser and lint live in `crates/bionet-tutorial-check`
(module `reader`); L-tutorial-ui renders the same syntax. Everything not listed here is plain
CommonMark (paragraphs, `-`/`1.` lists, `**bold**`, `*italic*`, `` `code` ``, links).
Raw HTML is not allowed.

## Line rules

| Syntax | Meaning | Rules |
|---|---|---|
| `# Title` | first line of the file | exactly one H1, on line 1 |
| `## Heading {#anchor}` | section with an anchor (H2 or H3) | anchor `[a-z0-9-]+`, unique in the file; every `reader_anchor` in `meta.json` must exist |
| `$$ T = \tau \ln\frac{RI}{RI - V_{th}} $$ {eq=2.29}` | display equation, one line | `{eq=N.M}` optional; N.M is the book's equation number |
| `$...$` | inline math | TeX subset of plan §10.5 |
| `{{figure 2.8a}}` | figure card, alone on its line | figure id must be in `figures.json` (letter suffix allowed; base id must exist) |
| `{{widget w_ohm}}` | inline widget, alone on its line | `widgets/w_ohm.json` must exist in the lesson |
| `{{try step_id}}` | "Try it" chip that jumps to a step | step id must exist in `lesson.json` |
| `[[term]]` | explicit glossary link (auto-linking also happens) | term or alias must exist in `glossary.json` |

## Blocks

A block opens with `:::name key=value ...` on its own line and closes with `:::` on its own line.
Blocks do not nest. Values contain no spaces.

| Block | Attributes | Meaning and rules |
|---|---|---|
| `:::book` | `pages=57-59` (or `pages=64`) | "Read along: Maida, *Brain Simulation*, pp. 57-59". **The file must end with one** (plan §1.2). Pages inside the lesson's manifest ranges or `also_pages`. |
| `:::quote` | `page=96 words=21` | A short quote from the book. `words` must equal the counted words of the body; at most 25 words; at most 2 quote blocks per lesson (copyright, plan §1.2). |
| `:::erratum` | `page=64` | Kind correction box for a book slip (plan §12.1). |
| `:::note` | none | Side remark. |
| `:::optional` | `title=Skip_the_maths` (underscores shown as spaces) | A section the learner may skip (units 5-6 maths). |
| `:::original` | none | Marks long original BioNet prose: a paragraph of more than 120 words is allowed only inside this block (reviewer checklist, plan §11.3 `copyright_lint`). |
| `:::further` | none | "Further reading" list; each item `Author (year) Title.`, title level only. |
| `:::code` | `lang=python` | BioNet's own code (never a transcription of a book listing longer than a quote). |

## Lints (bionet-tutorial-check)

- `copyright_lint`: quote rules above; no paragraph over 120 words outside `:::original`;
  no `<img`, no `![` image syntax (book figures are never shipped as images).
- `writing_level`: prose outside `$$`, `:::code`, `:::quote` and `:::further` joins the lesson's
  learner-facing text for the sentence-length lint (mean <= 12.5 words, none > 30).
- Structure: H1 on line 1, unknown directive names, unclosed blocks, malformed attributes,
  duplicate anchors and unresolved references are errors.
