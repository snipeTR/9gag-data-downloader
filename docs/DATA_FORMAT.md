# `Your 9GAG data.html` format

The static HTML 9GAG sends you after a personal data request. No JavaScript, no `<img>`/`<video>` — just text and links.
It is generated from a server-side template, so the structure is very regular.

## Sections

```
<h1>Your 9GAG data
  <h2> × 5      Legal notes (ul/li + one table). Not user-specific → IGNORED
  <h2>The Personal Information We Have On You
    <h3>Account                       table: key | value
    <h3>Uploads                       table: Creation Time | Link | Title
    <h3>Saved                         table: Creation Time | Link | Title
    <h3>Upvotes                       table: Creation Time | Link | Title
    <h3>Downvotes                     table: Creation Time | Link | Title
    <h3>Comments                      table: Creation Time | Link
    <h3>IP Addresses                  table: ID (= IP) | Time
    <h3>Recommendation System Data    a <p> only → ignored
```

**Parsing rule:** the first `<table>` after an `<h3>` (before the next `<h2>`/`<h3>`) belongs to that section. The `<th>` row is the header, the remaining `<tr>`s are data.
Unknown sections produce a warning, never a crash.

## Account

No `<th>`. Each row has two cells: `key`, `value`. Keys seen so far:

`Account ID, Username, Email, Creation, Verified, Google login, Facebook login, Apple login, Full name, Status, Hometown, Gender, Birthday, Bio, Last location, Last active, Device ID`

- A value can be empty (`Status`) or `N/A` (`Birthday`, `Device ID`).
- The key list is not hard-coded: rows are kept in order as `Vec<(String, String)>`.

## Uploads / Saved / Upvotes / Downvotes

| Column | Example | Notes |
|---|---|---|
| Creation Time | `2020-05-05 12:00:03` | No time zone (probably UTC). Time of the upload/save/vote. |
| Link | `<a href="https://9gag.com/gag/aXXXXXX">…</a>` | Post ID = everything after `/gag/` (7 chars `[A-Za-z0-9]` so far). |
| Title | `Some title` | Contains HTML entities (`&#039;` `&rsquo;` `&hellip;` `&quot;`) → decoded. May be empty. |

Newest first. A post ID does not repeat within a category.

## Comments

Two columns: `Creation Time`, `Link`.

```html
<td>
    <a href="https://9gag.com/gag/aXXXXXX#cs_comment_id=c_100000000000000001" target="_blank">
        https://9gag.com/gag/aXXXXXX#cs_comment_id=c_100000000000000001                        </a>
</td>
```

- The `<a>` spans several lines with whitespace → the **`href` attribute** is used, not the text.
- `/gag/([A-Za-z0-9]+)#cs_comment_id=([A-Za-z0-9_]+)` → `post_id`, `comment_id`.
- **The export does NOT contain comment text.**
- Several comments can point to the same post → the post's media is downloaded once.

## IP Addresses

Two columns: `ID` (actually the IP address), `Time`.
The timestamps match the Uploads one-to-one, so this is the list of IPs your uploads were made from, not a general login history. Display only.

## Data model (Rust)

```rust
pub struct ExportData {
    pub account: Vec<(String, String)>,
    pub uploads: Vec<PostEntry>,
    pub saved: Vec<PostEntry>,
    pub upvotes: Vec<PostEntry>,
    pub downvotes: Vec<PostEntry>,
    pub comments: Vec<CommentEntry>,
    pub ip_addresses: Vec<IpEntry>,
    pub warnings: Vec<String>,      // unknown section, broken row, …
}

pub struct PostEntry    { pub time: Timestamp, pub post_id: String, pub url: String, pub title: String }
pub struct CommentEntry { pub time: Timestamp, pub post_id: String, pub comment_id: String, pub url: String }
pub struct IpEntry      { pub ip: String, pub time: Timestamp }
pub struct Timestamp    { pub raw: String, pub parsed: Option<NaiveDateTime> }
```

## Robustness

- Read as UTF-8, a leading BOM is skipped.
- An unparsable date keeps the row (`parsed: None`, raw text kept; file name prefix `0000-00-00`).
- A row without a `/gag/<id>` link is skipped with a warning.
- HTML is parsed with `scraper` (html5ever); regex is only used to pull IDs out of links.
