# Native exports

Native JSON export validation includes milestone and shared-label metadata,
group and custom-role memberships, and checklist item assignee and linked-card
references. Their original field names and omission are preserved in the artifact.
Custom-field records preserve `readOnly`, `adminOnly`, `cardKinds`, and `sort`;
movement activities preserve `moveReason`, including an empty reason. These
properties may be absent on older records, and unrelated activities omit the
movement reason. Present values must have their native types; unknown fields
continue to fail validation.

Export artifacts with the resource that owns them:

```console
wekan board export BOARD --format json --destination board.json
wekan board export BOARD --format xlsx --destination board.xlsx --auth-token-query
wekan card export CARD --board BOARD --list LIST --format pdf --destination card.pdf --auth-token-query
wekan attachment export ATTACHMENT --board BOARD --destination attachment.json --auth-token-query
wekan --output raw board export BOARD --format csv --destination - --no-auth
```

All 75 board formats are supported:

```text
json csv tsv xlsx pdf zip ics scsv
kanboard deck openproject github gitlab gitea forgejo trello
jira asana zenkit markdown leo todotxt taskwarrior focalboard
todoist planner meistertask obsidian linear ticktick clickup nullboard
kanri pivotal redmine tasksorg monday businessmap superproductivity taiga
vikunja wrike wrikeworkflow teamwork quire notion opml orgmode
trellozip fizzy mbox enex mattermost rocketchat wordpress wordpressjson
ghost blogger markdownsite htmlsite azuredevops mslists msproject outlook
onenote teams sandstormprioritize sandstormyatl sandstormmutodo sandstormsandchat sandstormethercalc sandstormradicalecalendar
sandstormradicalecontacts sandstormdavros sandstormhackercms
```

Card formats are `xlsx` and `pdf`. Attachment export produces Wekan's
native JSON object containing metadata and nullable base64 file data; use
`attachment download` for the decoded file. Formats are required for board/card
exports and are never inferred from the destination extension.

These commands call the corresponding native export operations. They make one request,
without resource lookups, retries, authentication fallback, or export emulation.
The server determines which information each format contains. External-tool JSON
exports are Wekan's format projections, not a complete backup.
The default detailed XLSX is a report. Excel import interprets its first-sheet
rows as card data and can create extra cards; see [import behavior](imports.md#new-boards).
Trello exports preserve null entries in card label ID arrays, including those
stored by `card update --labels '[null]'`.
GitLab exports preserve release milestones and sprint iterations, with planned
dates omitted when unset. Retained comments whose authors were deleted preserve
the native empty `author` object. Jira omits the entire `author` object for a deleted author.
Kanboard, Deck, OpenProject, Asana, and
Zenkit also retain comments whose authors were deleted, preserving omitted
identity properties and any remaining empty author objects.

When two exported cards have a blocking dependency, Taskwarrior lists blocker
UUIDs in `depends`, and Asana lists blocker IDs in `dependencies`. OpenProject
links the waiting work package to its blocker in `_embedded.relations`, even
when the card has no comments. Jira records the link direction in
`fields.issuelinks`, including both directions of `Fixes`.

Jira and OpenProject exports preserve board descriptions, announcements and
comment reactions when Wekan includes them. Selecting `--field comments`
alone omits timestamps. Jira exports can also include watchers, cascading
dropdown selections, release and sprint catalogs, and sprint snapshots.
OpenProject exports can include activity details and reactions, linked choices,
story points, schedule and workload fields, version links from labels, file
links, revisions, custom actions and repository records.

OpenProject exports preserve cleared backlog positions, version sharing
settings, release version links and sprint goals as descriptions. Release
descriptions and release/sprint planned dates may be
omitted when unset. Present properties remain typed, and unknown properties
still fail validation.

## Authentication and timeouts

The default sends the selected profile's stored credential as a Bearer token.
`--auth-token-query` instead sends that token as Wekan's `authToken` query
parameter. `--no-auth` skips credential access and sends no token, for public
exports. These two flags conflict. All existing profile, server, output, and
insecure-HTTP global options remain available.

For a private board, Wekan v13.65 returns HTTP 403 to an ordinary member
exporting board CSV, TSV or Excel, or card Excel, with default Bearer
authentication (W11-057). The same member can export those files using
`--auth-token-query`.

**Private attachment exports can disable an ordinary member's account (W12-002).**
On Wekan v13.65, `attachment export` with default Bearer authentication
returned HTTP 403 and disabled the member's login. The same member could export
the attachment with `--auth-token-query` before the denial. After the denial,
the same request returned HTTP 401. A site administrator could use Bearer.
The CLI sends one request using the selected authentication mode. Query tokens
can appear in URL logs.

`--timeout SECONDS` overrides the 30-second total HTTP request timeout with a
positive integer. Validation and file delivery happen after the network response
has been received. Tokens are omitted from diagnostics and success metadata.

## Selecting content

Repeat `--field SECTION` to send one native comma-separated fields selection.
Omitting it requests Wekan's default selection. Card sections are:

```text
labels people board-info dates description custom-fields checklists subtasks
comments attachments voting poker stickers locations dependencies sort
```

Board exports additionally accept `board-header`, `activities`, `card-details`, and `scrum`.
`card-details` selects the card-style board Excel layout; an explicit selection
without it selects the legacy table workbook. Kanboard has no field selection.
The CLI validates section names, while Wekan decides which sections affect each
format. External JSON formats gate description, labels, and dates where those
exist. CSV applies the column selection to public and private boards.

Board JSON/XLSX/PDF/ZIP/ICS support `--swimlane ID`, `--list ID`, `--card ID`, and
`--checklist ID`. Scope IDs must contain 1–64 ASCII letters, digits, underscores,
or hyphens. The card selector takes precedence over the checklist selector.
List and swimlane selectors always narrow the result, even for a single card. A checklist scope
selects its parent card. The card selector also accepts `sync-` or `sync-replacement-`
followed by 64 lowercase hexadecimal digits.

Card, list and swimlane scope also work for `github`, `gitlab`, `gitea`, `forgejo`, `jira`, `openproject`, `deck`, `kanboard`, `taiga`, `asana`, `zenkit`, `taskwarrior`, `markdown`, `obsidian`, `orgmode`, `todotxt`, `opml`, `leo`, `csv`, `scsv`, `todoist`, `meistertask`, `linear`, `ticktick`, `clickup`, `pivotal`, `redmine`, `quire`, `notion`, `mslists`, `azuredevops`, `tsv`, `planner`, `monday`, `businessmap`, `teamwork`, `wrike`, `mbox`, `enex`.
These formats reject checklist scope. Jira and OpenProject exports preserve
list policies, split flags, WIP limits, dropdown choices and custom field
display settings on full boards. List exports preserve the selected list's
policy and split flag. With dates included, recurring cards retain their
daily, weekly or monthly interval. Jira exports preserve named labels,
project categories and components, issue changelogs, priorities, resolution,
creator, votes, watch counts and progress when available. With dates
included, eligible time entries appear
as Jira worklogs or OpenProject time entries. A single priority label can
also appear in OpenProject's `_links.priority`.

In Jira exports, `--field custom-fields` includes original and remaining
estimates when mapped. `--field dates` includes time spent. Kanboard columns
include `task_limit` for enabled, positive hard WIP limits. Taiga includes
both soft and hard limits on statuses. Cards in swimlanes named `Epics` and
`Issues` export as those Taiga types, including links to selected stories.

Native JSON includes imported OpenProject journal metadata, Jira component
labels and issue history, Planner checklist baselines and Notion description
hashes when Wekan retains them. Native Scrum transfers include provider
version settings and sync catalog hashes. Wekan omits pending provider edits.

Board JSON also accepts `--attachments true|false`; false omits base64 file data,
without dropping attachment metadata when the attachments section is selected.
CSV accepts `--delimiter TEXT`; TSV uses the CSV endpoint with a tab and does not
accept a delimiter override.

Board/card XLSX and PDF accept `--language CODE`, `--date-format FORMAT`, and
`--timezone ZONE`. Date formats are `YYYY-MM-DD`, `DD-MM-YYYY`, or `MM-DD-YYYY`, including
the corresponding `-date-only` variants;
timezone strings may contain at most 64 UTF-16 code units. Empty means UTC.
Wekan can prefer the saved profile language and applies its native language
fallback. Native card-style Excel output stores dates as Excel date cells in
UTC with `yyyy-mm-dd hh:mm` formatting in both public and private workbooks;
those cells retain native spreadsheet values rather than formatted date text.
Unsupported format/option combinations fail with exit 2 before target or
credential access or HTTP.

## File delivery and output

`--destination PATH` is required. Exports stream to a temporary file beside the
destination, then undergo validation before being published atomically. Existing
files are protected unless `--overwrite` is supplied. Parent directories must
already exist. Staging files are cleaned up on failure.

`--destination -` requires `--output raw` and stages in the system temporary
directory. It emits the validated original bytes without an envelope, added
newline, or status text. File destinations require `--output human` or `json`.
`--overwrite` conflicts with stdout. Shell redirection can truncate a file before
the CLI starts; use a file destination for replacement protection.

There is no aggregate 64 MiB export limit. The CLI needs disk space for the entire
artifact. JSON is validated one array element at a time; validation memory depends
on the current record/string rather than the total export. Large individual
attachment strings can still require substantial memory. JSON objects, including
activity and rule payloads, reject unmapped fields, invalid types, and missing
required values. Custom schemaless payload properties can therefore cause
`protocol_error`; they are never silently discarded. The native bytes are
preserved after validation, including import activities' `source` metadata:
`system`, optional `id` (omitted on native Wekan reimports without an `id`), and
optional Trello `url`. Native checklist records preserve the optional `userId`
creator field: UI/DDP creation supplies it, while REST creation omits it.
Card and subtask records preserve optional `watchers` user ID arrays. Untouched
cards omit the field; removing the last watcher leaves an empty array.
Binary validation checks the expected content type and file signature; it does
not prove that every page/workbook entry is intact.

Successful file exports return `resource` (`board`, `boards`, `chart`, `card`, or `attachment`),
`board_id`, nullable `chart_key`, `list_id`, `card_id`, and `attachment_id`, `format`,
`destination`, `bytes_written`, `file_saved: true`, `http_status`, and
`content_type`. JSON output wraps this metadata in the normal success envelope;
the artifact contents and staging path are excluded. Human output escapes terminal
control characters. If completion output fails after saving, error details retain
`file_saved: true` and `destination`.

## Pinned Wekan v13.65 behavior

- Native ZIP export now produces an archive; the old CommonJS interop failure is fixed.
- A missing board XLSX export returns HTTP 404.
- Card XLSX accepts selected fields such as `description` without requiring
  `board-info`. The workbook contains the selected sections.
- A missing attachment ID exports `{}` successfully. A missing board still uses
  the route's native failure behavior.

Other invalid response shapes/media/signatures use `protocol_error`, exit 4.
Board and attachment JSON exports include base64 data for readable GridFS files.
File staging/read/save failures use `file_io_error`, exit 4. Native non-200
responses use the existing server, permission, authentication, and not-found
classifications and retain their actual HTTP status.


## Calendar, reports, and multiple boards

```console
wekan board export BOARD --format ics --destination calendar.ics
wekan board chart export burndown --board BOARD --format pdf --destination burndown.pdf
wekan board chart export scrumSprint --board BOARD --sprint SPRINT --format xlsx --destination sprint.xlsx
wekan board export-all --format wekan --board BOARD --destination boards.zip
```

Calendar exports support the board scope selectors and retain native VEVENT
content. Chart exports support `pdf|xlsx` and these 33 chart keys:

```text
dashboard burndown burnup cumulativeFlow controlChart cycleTime flowEfficiency
leadTime throughputHistogram wipRun gantt time pulse scrumVelocity scrumSprint
scrumDaily agingWip blockerAnalysis monteCarlo processBehavior sizeCycleTime
createdResolved netFlow timeInList averageAge throughputRun workload distribution
dueDatePerformance releaseBurndown epicProgress dependencyMap activityHeatmap
```

`scrumSprint` and `scrumDaily` require `--sprint`. Report controls are
`--target-count 1..10000`, `--history-days 7..365`, `--target-date YYYY-MM-DD`,
and `--size-field poker|CUSTOM_FIELD_ID`. Language, date-format, timezone,
authentication, timeout, and artifact-delivery options follow the other exports.

`board export-all` accepts `wekan`, `csv`, `scsv`, `tsv`, `excel`, and every
external board format listed above. Repeat `--board` to select boards; omission
uses all eligible boards. Repeat `--field` to select sections and use
`--attachments true|false` to control bytes where supported. Excel produces one
workbook with a sheet per board; other formats produce ZIPs. Wekan records
skipped boards and errors in `skipped.txt`, which must be inspected for partial
outcomes. `--no-auth` is unavailable for mass export.

Mass CSV, SCSV and TSV exports contain the requested board's rows in a ZIP
archive. Inspect the archive for `skipped.txt` if any boards are missing.

Native ZIP exports contain independently readable file bytes, including GridFS
files and distinct entries for duplicate filenames. The exporter prefixes each filename with the attachment ID, so scoped imports
can associate each file with the correct attachment. New-board ZIP
imports return the created board's ID, including with `--members-mode me`.

## Personal data and site reports

```console
wekan user export --auth-token-query --destination personal.zip
wekan admin export boards --auth-token-query --destination boards.csv
```

A personal export contains a ZIP of JSON documents. Site administrators can
supply `--user-id USER_ID` for another account. Site reports require a site
administrator and one of the 62 dataset names without the `.csv` suffix. Run
`wekan admin export --help` for the complete list.

These routes require `--auth-token-query`. Wekan receives the stored credential
in the URL, which can appear in proxy or server logs. Protect both logs and
downloaded files. Use `--overwrite` to replace a file, `--timeout SECONDS` to
change the deadline, or `--destination - --output raw` to write validated bytes
to stdout.
