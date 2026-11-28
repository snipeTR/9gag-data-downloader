# Anonymization

**Anonymize** (info screen) writes a copy of the export with personal information removed — handy for sharing, bug reports or tests.

## Rules

- **The source file is never modified.**
- The source can be the loaded export or any other export picked with "Choose another file…".
- Output goes next to the source: `<name>_anon.html` (e.g. `Your 9GAG data_anon.html`).
- If the output exists, the user is asked before overwriting.
- Afterwards the app offers to load the new file.
- Before writing, the result is **parsed again and checked** (§3). If the check fails, nothing is written.

## 1. What gets removed

### Account table
Values become `[REDACTED]` (rows stay, so the structure is intact).

| Key | Why |
|---|---|
| Account ID, Username | identify the account |
| Email | contact info |
| Full name | personal |
| Gender, Birthday | sensitive |
| Bio, Status | free text |
| Hometown, Last location | location |
| Device ID | device identifier |

Kept: `Creation`, `Verified`, `Google/Facebook/Apple login`, `Last active`.
**Unknown new keys are redacted too** (safe side).

### IP Addresses
Section and header row stay, **all data rows are removed**.

### Untouched
- 9GAG's legal sections (generic text).
- Uploads, Saved, Upvotes, Downvotes, Comments — that's the content to download.

> **Heads-up (also shown in the app):** upload and comment links point to public posts that show your username,
> so a determined person could still connect an anonymized file to your account.

## 2. How

The export comes from a fixed template, so the transformation is **text-level, section by section**, keeping the rest byte-for-byte:

1. Split the file at `<h3>…</h3>` headings.
2. In `Account`, read the first `<td>` (key) of every `<tr>`; if it isn't on the keep list, replace the second `<td>`'s content with `[REDACTED]`.
3. In `IP Addresses`, remove every `<tr>` that contains a `<td>`.
4. Copy everything else as-is.

## 3. Checks before writing

The output is parsed with `parser::parse` and:
- every non-kept Account key is `[REDACTED]`
- IP Addresses has 0 rows
- Uploads/Saved/Upvotes/Downvotes/Comments counts equal the original
- the original email, username, full name, account ID and IPs (≥ 4 chars, not `N/A`) do **not** appear in the Account/IP sections → otherwise **error, nothing written**
- if those values still appear elsewhere (e.g. your username in a post title) the file is written but a **warning** is shown; that's content to download, so it isn't changed

## 4. Tests
- Fake fixture (`tests/fixtures/ornek.html`): all of the above.
- A real export, if present locally (skipped otherwise; never committed).
