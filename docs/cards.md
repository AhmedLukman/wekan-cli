# Cards

`card member list/add/remove` and `card assignee list/add/remove` inspect and
merge individual assignments. See [board and card memberships](memberships.md)
for syntax and pinned behavior. The existing create/update flags continue to
supply complete replacement arrays.

Card-to-card dependency management is covered by the root
[`wekan dependency` family](dependencies.md). Its list endpoints return normalized
metadata. `card get` preserves raw optional/null/empty dependency metadata and
accepts stored dependency type strings without imposing the normalized enum.

Both forms of `card get` include `jira_remote_links` for imported Jira web
links. Each link has a URL and title and may include a summary and relationship.
The field is null when Wekan stores no link metadata.

Imported issue changes appear in `jira_issue_history` on both read routes
and in custom-field searches. Each entry contains an ID, optional creation
time and author, and a list of `changes`. Changes preserve the field name,
field ID and type, original and new values (`from` and `to`), and their
display strings (`from_string` and `to_string`). The history is null when
Wekan has no stored changelog.

The singular `wekan card` family covers board/list-scoped core CRUD, archive,
and restore operations, plus custom-field assignment and board-wide lookup:

```console
wekan card count --board <BOARD_ID> [--list <LIST_ID>]
wekan card list --board <BOARD_ID> (--list <LIST_ID> | --swimlane <SWIMLANE_ID>)
wekan card get <CARD_ID> [--board <BOARD_ID> --list <LIST_ID>]
wekan card create --board <BOARD_ID> --list <LIST_ID> [--title <TITLE> | --null-title] --swimlane-id <ID> [FIELDS...]
wekan card update <CARD_ID> --board <BOARD_ID> --list <LIST_ID> <FIELDS...> --revision <REVISION>
wekan card archive <CARD_ID> --board <BOARD_ID> --list <LIST_ID>
wekan card restore <CARD_ID> --board <BOARD_ID> --list <LIST_ID>
wekan card delete <CARD_ID> --board <BOARD_ID> --list <LIST_ID> [--yes]
wekan card set-custom-field <CARD_ID> --board <BOARD_ID> --list <LIST_ID> --custom-field <CUSTOM_FIELD_ID> [--value <TEXT>] [--value-json <JSON>] --revision <REVISION>
wekan card find-by-custom-field --board <BOARD_ID> --custom-field <CUSTOM_FIELD_ID> --value <TEXT>
```

Create also supports linked cards; update supports movement, archive/restore,
votes, poker, custom-field values, stickers, and locations. Dedicated ordering
endpoints, attachments, comments, and checklists are outside this family.

`set-custom-field` changes an already attached field entry; its text and JSON
value modes conflict. `find-by-custom-field` uses a string value and requires
board scope without a list selector. Both inherit the usual global options.
Lookup rejects empty and exact dot-only (`.` or `..`) values before HTTP because
the URL library cannot preserve those path segments.
Both custom-field commands also reject dot-only target IDs before HTTP.
See [custom-field commands](custom-fields.md) for exact input forms, cleaned
response values, full lookup output, and pinned server limitations.

## Remaining reads and copying

Omit both selectors for board-wide results containing `cards` and `removed_ids`.
Use `--modified-since <TIMESTAMP>` with a time zone to request changes and
removed IDs. This option conflicts with both selectors. Card summaries include
`comments_count`, `last_comment_at`, `attachments_count`, `checklist_items_total`
and `checklist_items_finished`. Select at most one of `--list` or `--swimlane`.
List results
preserve `{board_id, list_id, cards}`; swimlane results use
`{board_id, swimlane_id, cards}`, with `list_id` on each card summary.
List-scoped summaries normalize omitted assignees to `[]`; swimlane-scoped
summaries preserve null assignee arrays and null elements. Both use the server's
active-card projection and sort order. Each summary includes the board ID, modification and activity timestamps, labels, members and custom field values returned by the server. A missing list or
swimlane returns an empty collection after the board access check. Both scopes
accept successful response bodies up to 64 MiB.

`card count` returns `{board_id, list_id, count}`, with null `list_id` for
board totals. Counts come from native endpoints and exclude archived cards;
a missing list returns zero. A missing board returns HTTP 404 and `not_found`
for either count scope and all three `card list` scopes. A Cloud Panel refusal
also returns HTTP 404, with a plain-text message about REST access. The CLI
reports `server_error` in that case.

`card get` accepts both parent selectors together or neither. Omitting both
uses the ID-only endpoint and the same full typed detail result, including
archived cards. Scoped lookup retains its active-card filter. Unknown fields,
including nested fields, cause a protocol error in either mode.

For `card copy`, destination selectors, positions, and child resource behavior,
see [copy and move](copy-and-move.md).

## Create and update fields

Create accepts `--description`, repeated `--member` and `--assignee`, and
`--received-at`, `--start-at`, `--due-at`, and `--end-at`. Wekan interprets
timestamps, date-only and textual dates, and numeric epoch milliseconds. Repeated member and assignee flags supply the complete
initial arrays. Swimlane ID is required. Omitting title uses Wekan's empty default; empty text is allowed. `--null-title` and `--null-description`
send explicit null and conflict with their text forms. `--linked-id` selects an existing source card. Wekan checks read access to the source board
and ignores other content fields when creating a linked card.

To create a subtask, pass `--parent-id <CARD_ID>`. Wekan stores that ID in
`parentId`. On the newly created subtask, `card get` returns the supplied ID
in `parent_id` and JSON null in `parent_ids`.

Update accepts:

- `--title`, `--parent-id`, `--description`, `--color`, `--requested-by`, and
  `--assigned-by`;
- repeated `--label`, `--member`, and `--assignee` replacement arrays, or the
  corresponding `--clear-labels`, `--clear-members`, and
  `--clear-assignees` flags; `--labels <JSON>` also permits null label elements
  and conflicts with `--label` and `--clear-labels`;
- date values accepted by Wekan, or one of `--clear-received-at`, `--clear-start-at`,
  `--clear-due-at`, and `--clear-end-at`;
- finite `--sort` and `--spent-time`;
- `--is-over-time <true|false>`;
- `--due-complete <true|false>` and `--archive <true|false>`;
- `--swimlane-id` and `--list-id` for movement within the source board;
- `--move-reason` supplies the reason for a native list or board move; the server trims it and limits it to 1000 UTF-16 code units;
- `--new-board-id`, `--new-swimlane-id`, and `--new-list-id` for movement
  between boards; and
- `--vote`, `--poker`, `--custom-fields`, `--stickers`, and `--locations`
  containing JSON with the fields described below.

At least one update field is required. Set and clear forms conflict. IDs and
text are treated separately: IDs cannot be empty after trimming. Text is sent
unchanged, so whitespace can trigger Wekan's text-clearing behavior. An empty title or description clears the stored text. Colors use Wekan v13.65's card palette or
exactly `#rrggbb`.

A sort value of zero moves the card to that numeric position. Both values of `--is-over-time` update the stored overtime flag.

Update results report submitted fields in this fixed order, regardless of option order:
`title`, `sort`, `parent_id`, `description`, `color`, `label_ids`, `requested_by`,
`assigned_by`, `received_at`, `start_at`, `due_at`, `end_at`, `spent_time`,
`is_over_time`, `members`, `assignees`, `due_complete`, `swimlane_id`, `list_id`,
`new_board_id`, `new_swimlane_id`, `new_list_id`, `move_reason`, `archive`, `vote`, `poker`,
`custom_fields`, `stickers`, `locations`. These are the fields
sent to Wekan.

Read the card with `wekan --output json card get CARD_ID` and pass its
`data.revision` unchanged as `--revision`. Wekan checks it before editing.
A stale revision produces HTTP 412. Review a fresh read before resubmitting.
The CLI never retries the edit automatically.

## Movement and structured fields

`--board` and `--list` identify the card's source scope; `--list-id` identifies
its destination list. Supply all three `--new-*-id` flags for a cross-board
move. Wekan ignores an incomplete cross-board destination and ignores
same-board movement fields during a complete cross-board move. Moves require
write access to the destination board and place the card at the top of its list.
Wekan saves `--due-complete`, `--stickers` and `--locations` together with a
valid move. Invalid movement leaves the submitted title unchanged.

An invalid same-board destination list or swimlane returns HTTP 400. A missing
cross-board destination list or swimlane returns HTTP 404 and `not_found`.
The CLI identifies the destination when Wekan names it. A title-only update
on an archived card also returns HTTP 404. The CLI reports the failed update
without suggesting a move.

When a destination list requires fields the card lacks, Wekan rejects the move
with HTTP 422. The CLI exits with status 5 and lists the missing fields. In
JSON, `error.details.server_code` is `list-entry-requirements` and
`error.details.missing_fields` contains each field's `id`, `label_key` and
`name`. Date fields have a label key and custom fields have a name. The other
value is `null`.

`--archive true` archives and `--archive false` restores. Wekan hides archived
cards from scoped `card get`. Use `card get CARD_ID` to read the current
revision and list of an archived card before restoring it.

Structured flags accept one JSON object or array, using Wekan's wire field names:

| Flag | JSON shape and supported fields |
|---|---|
| `--vote` | Object: `question` (string), `positive`/`negative` (string arrays), `end` (Wekan date string or null), `public`/`allowNonBoardMembers` (booleans). Wekan requires a question and defaults omitted booleans to false. |
| `--poker` | Object: `question` (boolean or null), `one`, `two`, `three`, `five`, `eight`, `thirteen`, `twenty`, `forty`, `oneHundred`, `unsure` (string arrays or null), `end` (Wekan date string or null), `allowNonBoardMembers` (boolean or null), `estimation` (number or null). Omitted `allowNonBoardMembers` defaults to false. |
| `--custom-fields` | Array of objects: `_id` (string or null), `value` (JSON value, including objects and mixed arrays; Wekan cleans these to its supported stored types). Both keys may be omitted. |
| `--stickers` | Array of objects: optional `icon`/`name` (strings), `highlight` (`underline` or `round`), `position` (a JSON value cleaned by Wekan, including numeric strings). |
| `--locations` | Array of objects: optional `_id`/`name`/`address` (strings or null), `latitude`/`longitude` (JSON values coerced by Wekan, including numbers, strings, booleans and null). Wekan generates omitted IDs, defaults omitted names/addresses to empty strings, and converts null coordinates to zero. |

Unknown keys and invalid object/array shapes fail argument parsing. Custom-field
values, coordinates, sticker positions and date strings are interpreted by Wekan;
server-side rejection retains the mutation error and partial-outcome details. Vote and poker objects
replace their settings; Wekan resets every voter array regardless of supplied
values. Custom fields, stickers, and locations replace their complete arrays;
`[]` clears them. Explicit null values are preserved.

```console
wekan card create --board board-id --list list-id --swimlane-id lane-id --linked-id source-card-id
wekan card update card-id --board board-id --list list-id --list-id destination-list-id --revision <REVISION>
wekan card update card-id --board board-id --list list-id --custom-fields '[{"_id":"field-id","value":"Ready"}]' --revision <REVISION>
```

## Dedicated archive and restore

`card archive` and `card restore` each send one bodyless POST request to the
dedicated `/archive` or `/unarchive` endpoint. Both run directly without a
confirmation prompt or `--yes`. They also accept `--server`, `--profile`,
`--output <human|json>`, `--allow-insecure-http`, and `--help`.

Supply the card's actual board and list IDs. Archive requires an active card;
restore requires an archived card. Both recursively change child cards, even
when the children belong to other lists. Archived cards disappear from scoped
`card list` and `card get`; restored cards become visible again. Restore keeps
the document's previous `archived_at` timestamp.

The existing `card update --archive <true|false>` remains available for requests
that combine fields. Both restore paths require the card's current board and list.

A missing or out-of-scope card returns HTTP 404. The CLI reports the native status for archive and restore failures.

## Stable output

Use `--output json` for stable machine-readable envelopes. Collection, create,
update, archive, restore, and delete data have these shapes:

```json
{"board_id":"board-id","list_id":"list-id","cards":[{"card_id":"card-id","title":"Todo","description":"Details","swimlane_id":"swimlane-id","received_at":null,"start_at":null,"due_at":null,"end_at":null,"assignees":[],"sort":0,"board_id":"board-id","modified_at":"2030-01-02T03:04:05.000Z","date_last_activity":"2030-01-02T03:04:05.000Z","members":[],"label_ids":[],"custom_fields":[]}]}
{"board_id":"board-id","list_id":"list-id","card_id":"card-id"}
{"board_id":"board-id","list_id":"list-id","card_id":"card-id","submitted_fields":["title","due_at"]}
{"board_id":"board-id","list_id":"list-id","card_id":"card-id","archived":true,"archived_at":"2030-01-02T03:04:05.000Z"}
{"board_id":"board-id","list_id":"list-id","card_id":"card-id","archived":false}
{"board_id":"board-id","list_id":"list-id","card_id":"card-id","deletion_requested":true,"deleted":true,"delete_mode":"hard"}
```

Update result board/list IDs identify the request's source scope, including after
movement.

Archive's `archived_at` is the timestamp returned in the acknowledgement; Wekan
creates it separately from the stored document timestamp. Restore does not
return a timestamp, so its result omits `archived_at`. Both results require the
requested card ID and expected archived state. Unknown response fields,
missing required fields, invalid types or timestamps, and mismatched IDs or
states cause `protocol_error`.

These objects appear under the usual `{"ok":true,"data":...}` envelope.
`card get` returns the complete supported Wekan v13.65 card document in snake
case; `_id` becomes `card_id` and `type` becomes `card_type`. Omitted collections become arrays except `watchers`, which is `null`
when absent and preserves `[]` when present and empty. Omitted optional scalars become
JSON `null`. The card, custom-field, sticker, location, dependency, vote, and
poker objects are strict; unknown fields are protocol errors. Custom-field
values retain their string, number, boolean, string-array (including null
members), or null union. Known IDs,
timestamps, colors, card types, sticker highlights, nested values, and required
types are also validated.

A missing scoped card returns HTTP 404 and the CLI reports `not_found`.

## Hard deletion

`card delete` requires confirmation or `--yes`. On success the JSON result includes `deleted: true`, `deletion_requested: true`, and `delete_mode: "hard"`. Wekan verifies the board, list and card before removing the card and its children. A repeated deletion or a request with the wrong list returns HTTP 404 and the CLI reports `not_found`.

## Bot run reports

```console
wekan card bot-run report RUN_ID --board BOARD_ID --card CARD_ID --file report.json
```

`--file PATH|-` supplies a typed JSON report. Optional native keys are `status`,
`text`, `tool`, `question`, `options`, `tokens`, and `costUsd`. Status values are
`queued`, `running`, `awaiting_input`, `review`, `done`, `failed`, and `stopped`.
Each option requires `value` and optionally includes `label`. Unknown fields or
invalid types are rejected before sending. `status` and `options` cannot be null.
Explicit nulls in `text`, `tool`, `question`, `tokens`, `costUsd`, and an option's
`label` are forwarded unchanged. In particular, Wekan converts null numeric
totals to zero; omitting those totals leaves them unchanged. An omitted option
label defaults to its value; null suppresses that fallback.
The native route checks the bot run,
card scope, and caller authorization and returns the run ID and stored status.

## History and estimated effort

```console
wekan card list --board BOARD_ID --modified-since 2026-12-01T00:00:00Z
wekan card history CARD_ID --board BOARD_ID --field dueAt --offset 0 --limit 100
wekan card effort CARD_ID --board BOARD_ID --assignee USER_ID --estimated 4 --remaining 2
wekan card effort CARD_ID --board BOARD_ID --assignee USER_ID --clear
```

History returns the selected `field`, `board_id`, `card_id` and `changes` in
newest-first order. Choose `dueAt` (default), `startAt`, `endAt` or `listId`.
The limit is 1 to 500. Each change reports its date, user, old and new values.

Effort uses the hours or days configured on the board. The user must be an
assignee. Supply both values together or use `--clear` alone. Wekan returns
HTTP 404 if the user is not assigned, and HTTP 409 if effort is disabled
or the assignment changes during the write. Card reads expose `assignee_effort` with
individual estimates and totals when enabled. Each write returns `card_id`
and `user_id`. See [bulk updates](bulk-cards-and-labels.md#update-cards)
for editing several cards at once.
`card find-by-custom-field` returns the stored `assignee_effort` object keyed
by hex-encoded user ID. Each entry contains `user_id`, `estimated_hours` and
`remaining_hours`. An absent record is null and clearing the last entry can
leave an empty object. Card details also preserve Microsoft To Do due and
reminder strings in `sync_last_source`, including an empty reminder. The same
object can include `start_date` (a calendar date, timestamp or empty string
when cleared), `start_date_mapping` (the Jira custom field ID) and
`due_complete` (the source's completion flag). These values describe the
last synchronized source, which can differ from the current Wekan card.
For a linked Notion card, `sync_last_source.description_hash` holds the
64-character hexadecimal digest Wekan stores for the source description.

Synchronized cards can also include provider-managed member IDs, label and
task-order baselines, `open_project_time_entries` and the count of omitted
entries. `sync_last_source` includes mapped Jira fields, past sprint IDs and
OpenProject planning values when available. A cleared value can be null
while its field mapping remains present.
