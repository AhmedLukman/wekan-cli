# Checklists and checklist items

The `wekan checklist` family and its `item` subcommands cover all nine checklist
operations exposed by Wekan v13.65:

```console
wekan checklist list --board <BOARD_ID> --card <CARD_ID>
wekan checklist get <CHECKLIST_ID> --board <BOARD_ID> --card <CARD_ID>
wekan checklist create --board <BOARD_ID> --card <CARD_ID> [--title <TEXT>] [--start-at <TIME>] [--due-at <TIME>] [--sort <NUMBER>] [--item <TEXT>]... [--items <JSON>]
wekan checklist update <CHECKLIST_ID> --board <BOARD_ID> --card <CARD_ID> [--title <TEXT>] [--start-at <TIME> | --clear-start-at] [--sort <NUMBER>] [--due-at <DATE_TIME> | --clear-due-at]
wekan checklist delete <CHECKLIST_ID> --board <BOARD_ID> --card <CARD_ID> [--yes]
wekan checklist item get <ITEM_ID> --board <BOARD_ID> --card <CARD_ID> --checklist <CHECKLIST_ID>
wekan checklist item create --board <BOARD_ID> --card <CARD_ID> --checklist <CHECKLIST_ID> --title <TEXT> [--sort <NUMBER>] [--sort-json <JSON>] [--due-at <DATE_TIME>]
wekan checklist item update <ITEM_ID> --board <BOARD_ID> --card <CARD_ID> --checklist <CHECKLIST_ID> [--title <TEXT>] [--is-finished <BOOL>] [--is-finished-json <JSON>] [--due-at <DATE_TIME> | --clear-due-at]
wekan checklist item delete <ITEM_ID> --board <BOARD_ID> --card <CARD_ID> --checklist <CHECKLIST_ID> [--yes]
```

Every command also accepts `--server <URL>`, `--profile <PROFILE>`,
`--output <human|json>`, `--allow-insecure-http`, and `--help`/`-h`.
Identifiers are trimmed and must not be blank. Text is sent unchanged, including
empty strings; Wekan performs its own cleaning and validation. Successful reads
preserve returned titles and collection order.

Wekan has no REST endpoint for listing items separately. Use `checklist get` to
read its item summaries, then `checklist item get` for an item's full metadata.

## Creation and exact input forms

Checklist creation defaults to the title `Checklist` when no title is supplied
or the supplied title is empty.
Repeated `--item` flags send an array of initial item titles in argument order.
They conflict with `--items`, which accepts a JSON string, string array, or null.
Omitted items, null, an empty string, and an empty array create no items; a
nonempty singleton string creates one item. Use `--sort` to set the checklist
position. When omitted, Wekan uses 0 for the first checklist on a card and
one more than the current maximum for later checklists. Initial item sorts
start at 0 and follow input order.

```console
wekan checklist create --board board-id --card card-id --title Release --item Verify --item Ship
wekan checklist create --board board-id --card card-id --items '["Verify","Ship"]'
wekan checklist create --board board-id --card card-id --items '"Verify"'
wekan checklist create --board board-id --card card-id --items null
```

Item creation requires a title. Omitted sort appends after the current maximum
sort, or uses 0 for an empty checklist. `--sort` accepts finite numbers, including
negative and fractional values. It conflicts with `--sort-json`, which sends an
exact JSON number, string, or null. Wekan number-coerces that value: numeric
strings set a position, null and an empty string become 0, and nonfinite input
such as `"Infinity"` or `"NaN"` appends. The CLI does not coerce these JSON values.
New items start unchecked.

```console
wekan checklist item create --board board-id --card card-id --checklist checklist-id --title Verify
wekan checklist item create --board board-id --card card-id --checklist checklist-id --title Verify --sort -1.5
wekan checklist item create --board board-id --card card-id --checklist checklist-id --title Verify --sort-json '"4.5"'
```

Item update accepts any subset of title, completion, and deadline, including no fields.
An empty update sends `{}` and acknowledges the existing item. Boolean
`--is-finished` conflicts with `--is-finished-json`, which accepts a JSON boolean
or string. Wekan treats case-insensitive `"true"` as true and every other string
as false; it does not trim the completion string. Item sort cannot be updated
through this endpoint.

## Stable output

JSON output uses the usual `{"ok":true,"data":...}` envelope. Checklist list data
contains `board_id`, `card_id`, and `checklists`, with complete checklist
documents and item summaries. Checklist detail maps every known field:

```json
{"checklist_id":"checklist-id","card_id":"card-id","board_id":"board-id","user_id":"creator-id","title":"Release","finished_at":null,"created_at":"2030-01-01T00:00:00Z","modified_at":"2030-01-01T00:00:00Z","sort":0,"hide_checked_checklist_items":null,"hide_all_checklist_items":null,"show_checklist_at_minicard":null,"last_reset_at":null,"reset_interval":null,"due_at":null,"items":[{"item_id":"item-id","title":"Verify","is_finished":false,"due_at":null}]}
```

Item detail contains `item_id`, `title`, `sort`, `is_finished`, `checklist_id`,
`card_id`, `board_id`, `user_id`, `created_at`, `modified_at`, `due_at`,
`assignee_id`, and `linked_card_id`. The last two identify the board member
responsible for the item and the subtask card created from it. They are null
when omitted; the native checklist and card summaries do not include them.
Native JSON exports preserve both fields. Both detail
commands include the optional creator `user_id`: Wekan UI/DDP creation populates
it, while REST creation omits it. The CLI reads both kinds through REST; absent
creator IDs appear as null in JSON and are omitted in human output. Optional
metadata appears as null when absent. Present assignee and linked-card references
must be strings; explicit server nulls are rejected. Required fields remain required. All response
objects reject additional fields, including nested summaries and mutation
acknowledgements. Returned checklist, card, and item IDs must match the requested
scope. The optional `board_id` preserves Wekan's denormalized metadata, which can
retain the source board after a REST card move. Timestamps must be valid Wekan
date-times.

Creation data includes the requested board/card scope and returned checklist ID,
or the checklist scope and returned item ID. Update data includes all scope IDs,
`item_id`, and `submitted_fields`, ordered `due_at`, `title`, then `is_finished`. Empty
updates return `submitted_fields: []` and the human summary says that no changes
were requested. Deletion data includes the same scope IDs, `deleted: true`,
and `delete_mode: "hard"`.

## Verified Wekan v13.65 behavior

- A cross-board card move also moves its checklists and items. Fetch them with
  the destination board ID. Their stored and returned `board_id` changes to the destination.
- Missing or wrongly scoped cards, checklists and items return HTTP 404.
- Normal writable and no-comments members can mutate checklists and items.
  Read-only members can read but receive HTTP 403 for mutations. Comment-only
  and worker roles are also denied mutations. Site administrators bypass board
  membership checks. The former read-only mutation defect W11-036 is fixed.
- Wekan validates all initial items before inserting the checklist. An empty
  item or an empty replacement item title returns HTTP 400. A rejected title
  leaves the completion state unchanged.
- Item updates trigger completion and activity hooks. Removing an item preserves
  its earlier activities and records its removal.
- Deleting a checklist removes its items. A later item read returns HTTP 404.

Both deletion commands require interactive confirmation or command-local
`--yes`. JSON and non-terminal invocations require `--yes`. Declining a prompt
returns exit 0 with a cancellation operation of `checklist_delete` or
`checklist_item_delete`. Malformed or mismatched successful mutation responses
produce `protocol_error`; mutations are never
retried automatically.

## Updating checklists and deadlines

```console
wekan checklist update CHECKLIST_ID --board BOARD_ID --card CARD_ID --title "Release checklist"
wekan checklist update CHECKLIST_ID --board BOARD_ID --card CARD_ID --due-at 2030-06-15T12:00:00Z
wekan checklist update CHECKLIST_ID --board BOARD_ID --card CARD_ID --clear-due-at
```

Creation and updates accept `--start-at`, `--due-at` and numeric `--sort`. Use a time zone with dates. Updates require at least one change. `--start-at` and `--clear-start-at` conflict. `--due-at` and `--clear-due-at` conflict.
Checklist item creation and updating also support `--due-at`; item updates
support `--clear-due-at`. Checklist collections now return complete typed
documents, including their items and deadline metadata.

For Planka-synchronized checklists and items, detail reads preserve
`planka_remote_id`, `planka_sync_source_key`, `planka_sync_title`,
`planka_sync_sort` and `planka_create_started_at`. Item details can also
include `planka_sync_finished`. Embedded checklist items remain summaries.

For a linked Microsoft Planner item, `checklist item get` returns
`planner_sync_source_key` and `planner_sync_baseline` with the last synced
`title`, `sort` and `is_finished` values. These fields are null when absent.
Focalboard, Fizzy, Basecamp and Businessmap items have the same fields with
their provider name in place of `planner`. Basecamp and Businessmap baselines
can also include `due_at`.
