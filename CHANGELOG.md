# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/2.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [4.1.0] - 2026-12-21

### Changed

- Commands start faster, and large card and comment lists use less time and memory. File uploads through `api request` and board imports also use larger chunks for faster transfers.
- Typed commands now return `not_found` for previously misclassified missing users, boards, cards, parent comments, assignees and bot runs. These cases previously returned `server_error`. HTTP 404 and exit 5 are unchanged.
- Failures opening or inspecting `api request --body-file` now return `file_io_error` and exit 4. Invalid arguments still return `invalid_input` and exit 2.
- Human output uses consistent card and comment lists, singular and plural counts, empty states and bulk update totals. JSON success fields are unchanged.

### Fixed

- Credential recovery keeps the selected profile and explains confirmation. Inbound email failures point to provider credentials, and public probes explain how to supply a server.
- The CLI distinguishes a Cloud Panel REST refusal from a missing board. Failed card edits suggest checking a destination only when Wekan identifies a move error.
- Oversized raw API responses no longer suggest repeating a mutation. Stale revisions, rejected board administrator changes, disabled assignee effort and invalid card destinations explain the cause.
- Trello imports report successful and failed counts. Empty updates, self-targeted account actions and deletion of rules with shared components describe what Wekan actually did.
- Usage errors show valid argument alternatives, identify the affected input and avoid duplicate error labels. Malformed `--output` arguments respect the final selection and the `--` separator.
- `comment create` warns that Wekan v13.65 can disable your account when the card is missing from the selected board.
- `skill show` explains Wekan behavior without internal tracking IDs. The comments guide no longer links to an unavailable topic.

## [4.0.0] - 2026-12-20

### Breaking changes

- Wekan CLI v4 supports Wekan v13.65 exclusively. CLI v3 targeted Wekan v13.28.
- Pass the current `--revision` to `board rename`, `board label delete`, `board view-settings update`, `card update`, `card set-custom-field`, `list update` and `swimlane update`. Use `data.revision` from the corresponding JSON read or `data.settings.revision` for board view settings. After an HTTP 412 response, review the latest state before retrying.

### Changed

- Read accounts with legal acceptances and inactivity timestamps, inactive directory members, imported Jira and Microsoft Lists boards, Jira remote links, comment delivery status and synced task and checklist metadata.
- Preserve stored effort in custom-field searches and show counts, last comment time and effort in scoped card tables.
- Support 18 additional admin CSV reports, scoped external exports and synchronized card IDs in exports and ZIP imports. Jira and OpenProject exports accept list settings, dropdown options and recurring cards. Missing personal export targets now identify the user.
- Bind lists to a swimlane with `list update --swimlane-id`, moving cards when the binding changes, or remove the binding with `--clear-swimlane`.
- Card listings include comment, attachment and checklist counts. Scoped attachment listings now return the requested scope. Checklist validation and partial bulk creation failures follow the new server responses.

### Added

- When a destination list rejects a card move, `card update` lists the missing fields and returns their IDs, label keys and names in JSON.
- List board-wide cards and comments, fetch changes by timestamp, reply to comments, inspect card history, update assignee effort and edit multiple cards in one request. Bulk edits can clear descriptions, dates, members and assignees with JSON `null`.
- Filter webhook deliveries by changed fields and set or remove a signing secret.
- Warn ordinary members that Wekan can disable their account after a denied private attachment export or board label deletion.
- List board member names and roles, delete board labels, set list widths, configure avatar display and domain invitations, and schedule and reorder checklists.
- Import 21 additional source formats and download personal ZIP archives and administrator CSV reports.

### Fixed

- Export scoped Jira estimates without spent time, Kanboard lists with hard WIP limits and Taiga projects with WIP limits, epics and issues.
- Export synced Scrum plans with provider settings and catalog hashes, and OpenProject boards with shared versions or cleared backlog positions.
- Read and export synchronized cards with provider-managed members, Jira mappings and OpenProject time entries, plus checklist items linked to Basecamp, Businessmap, Fizzy and Focalboard.
- Export Jira and OpenProject boards with filtered comments, reactions, descriptions and announcements. Preserve Jira watchers, cascading selections, planning records and Fixes links, and OpenProject schedules, story points, linked choices, file links and repository records.
- Read and export cards with Jira history or Notion description hashes, boards with Jira component labels and checklist items linked to Planner.
- Export Jira issue details and download Jira and OpenProject exports that contain worklogs.
- Reject positional arrays in bulk card input before sending changes. Preserve individual outcomes for bulk edits with up to 64 MiB of results.
- Identify the missing card when a scoped attachment listing returns HTTP 404.

## [3.0.0] - 2026-11-23

Wekan v13.28 is the sole supported server version for this release.

### Changed

- Target Wekan v13.28. Card listings include sync timestamps, labels, members and custom fields. Card creation accepts `--parent-id`; zero sort, empty descriptions and overtime updates follow the repaired server behavior.
- Expand board import to 85 sources, single-board export to 75 formats, all-board export to 71 formats and chart export to 33 chart types.

- Card deletion now reports completion, and missing cards and users return HTTP 404. `user take-ownership` lists the boards Wekan processed, including boards with inactive administrator memberships. Self-deletion respects the site setting and last-administrator guard.
- Board display settings expose blocked status, class of service, MoSCoW, WSJF and attachment controls. Global settings include the login background color.
- Integration reads now accept Wekan's member view with ID, board ID, enabled status and activities. Board and site administrators receive the full integration settings.

### Added

- Add `wekan board import-upload` to stage files or stdin and return the upload ID and byte count.

### Fixed

- Allow list- and swimlane-scoped card collections up to 64 MiB so large custom-field values can be listed.
- Board reads and JSON exports preserve Scrum meeting settings. Card reads and JSON exports preserve lasso groups on drawing strokes.
- Integration protocol errors identify the failing field in both administrator and member responses.
- Teams, Ghost and WordPress JSON exports reject positional arrays where Wekan requires objects.

- Background uploads now flag the known HTTP 500 after Wekan stores the image as unsafe to retry.
- Human-readable card lists escape terminal control characters in labels, members and custom fields.
- Ghost, Teams and Trello export validation reads one record at a time, reducing peak memory use on large boards.
- Taskwarrior, Asana, OpenProject and Jira board exports now preserve card dependency links that previously caused a protocol error.
- The `user take-ownership` confirmation now warns that you can lose access and that a target with multiple membership entries can keep administrator access.
- Card deletion and both user login toggles now report `not_found` for missing targets. Custom-field, dropdown item and dependency commands identify the resource Wekan reports as missing.
- Integration lookup, update, delete and activity commands now identify which board or integration Wekan reports as missing.

## [2.1.0] - 2026-10-24

### Added

- Interactive startup notifications for new stable CLI releases, with optional
  installation, daily check caching, and `WEKAN_NO_UPDATE_NOTIFIER` opt-out.
- `wekan self update` with `--check`, `--yes`, and JSON output, preserving official
  release and tracked crates.io installation methods. Cargo updates keep the
  installed CLI available while downloading and compiling, including if interrupted.

## [2.0.0] - 2026-10-24

### Added

- Add native ZIP import into a new board with `--new-board` and member selection,
  and `card update --move-reason` for native list and board moves.
- Map v12.57 rule filters, cron schedules, bot and comment actions, copy
  destinations, email inclusion options, integration delivery settings, user
  channels and custom-field metadata in typed results.
- Support Trello HTTP import member handling through `--members-mode`.

- Checklist and comment editing; list archival and restoration; attachment
  recovery and board-scoped deletion.
- Board view settings, card section ordering, calendar and chart exports, and
  exporting multiple boards in one native request.
- OAuth provider, passwordless, and problem-report administration; native bot
  run reporting and incoming-email and bounce submissions. Amazon SES/SNS
  integration is excluded from typed CLI support.
- Explicit raw-byte attachment and background uploads alongside JSON transport,
  and WebDAV attachment storage configuration with protected password input.

### Changed

- **Breaking:** Wekan v12.57 is the sole supported server baseline. Import and
  export catalogs follow that version, with strict typed decoding of its native
  resource, metadata, and artifact fields.
- **Breaking:** Board creation always uses the authenticated caller as its
  initial active administrator. Remove ignored owner and initial-role options;
  use board membership commands to change roles after creation.
- **Breaking:** User token creation requires `--reason` for Wekan's audit log.
  User creation returns the created ID, user deletion reports `deleted`, board
  counts include `instance`, and checklist listings include full documents.
- Attachment deletion confirmations describe recoverable deletion and retained
  file bytes.

### Fixed

- Update TLS certificate verification and bundled trust roots to reject
  distrusted emSign intermediates (RUSTSEC-2026-0382 and RUSTSEC-2026-0383),
  and address Tokio's asynchronous I/O safety issue (RUSTSEC-2026-0386).
- Support native multi-select custom fields and Jira time/estimate settings in
  typed reads, settings input, and JSON board exports.
- Preserve explicit null values in bot reports, including native numeric resets
  and option-label behavior; reject null status and options before HTTP.
- Report card upload acceptance with `upload_confirmed: false` and preserve
  native receipt text as `server_message` while validation remains pending.
- Preserve the known raw background helper failure's HTTP 401 as `server_error`
  without advising replacement of a valid credential; mark the partial mutation
  as attempted and unsafe to retry.
- Correct missing-user compatibility documentation: lookup returns HTTP 500,
  while updates return empty HTTP 200 responses rejected by typed decoding.
- Reject explicit null rule enablement before sending an update, instead of
  silently ignoring it. Raw background uploads now retain the documented PNG
  MIME default when `--file-type` is omitted.
- Correct upload request schemas to describe base64 file contents and update
  comment permissions and domain error documentation for Wekan v12.57.
- Document native raw background upload's partial failure: its attachment can
  persist even though Wekan returns HTTP 401 before selecting the background.
- Document native filename normalization removing valid streamed uploads during
  deferred validation while leaving renamed backing bytes orphaned.
- Keep GitLab board exports working for release-linked cards, undated planned
  sprints, and comments whose authors were deleted.
- Keep OpenProject exports working with undated releases and sprints, sprint
  goals, and release-linked cards. Preserve comments by deleted authors in
  Kanboard, Deck, OpenProject, Jira, Asana, and Zenkit exports.
- Keep user reads and authentication status working after scheduled tray
  notifications arrive, preserving their visibility timestamps as `show_at`.
- Keep JSON board exports working after custom-field creation and card movement,
  preserving custom-field visibility, kind and order metadata and movement reasons.
- Decode all native card settings, milestone and shared-label metadata, group and
  custom-role memberships, and assigned or linked checklist items in resource
  reads and native exports.
- Reject `board import --members-mode` without an explicit `--source`, preventing
  silently ignored member handling and unintended placeholder users.
- Correct the mass-export API authentication contract and the raw-token deletion
  example, which acknowledges the request without revoking the issued token.
- Update authentication errors, disabled-account login behavior, delete-all
  session revocation, and missing-card comment handling for Wekan v12.57.


## [1.0.0] - 2026-10-19

### Added

- A portable agent discovery skill and offline `skill list` / `skill show [TOPIC]`
  commands provide core workflow guidance and on-demand behavioral references
  bundled with the installed CLI, with human/JSON output. Shared output/error
  guidance is retrieved separately from resource-specific result schemas.

- `board import-trello` imports Trello JSON boards and ZIP archives through the
  native HTTP importer, completing all 144 audited Wekan v11.06 REST operations.
  Supports file/stdin input, JSON member mapping, all four native authentication
  forms, and timeout controls. ZIP failures return exit 5 with every returned
  board ID and error; partial failures remain explicit.

### Changed

- The documented CLI syntax, structured output, errors, exit statuses, and
  configuration behavior now follow Semantic Versioning; incompatible changes
  require a new major release.
- **Breaking:** Mutations report completed actions directly except where verified
  Wekan v11.06 defects can prevent them. Those operations report accepted requests
  with direct explanations of concrete limitations; copies disclose omitted attachments. User,
  list, card, and swimlane deletion return `deletion_requested` instead of
  `deleted`. Remove generic confirmation-status and `outcome_unknown` fields;
  errors report their actual failure. Successful raw API responses contain only
  status, headers, and body.

### Fixed

- Card-list help and usage errors show `--list` and `--swimlane` as required
  alternatives instead of suggesting board-only usage or requiring both.
- Ownership-action help and guidance explain that Wekan can select inactive or
  non-administrator memberships and that returned boards do not confirm completion.
- Import/export guidance explains that importing the detailed XLSX report can
  create extra cards from report rows.
- Attachment export guidance explains that native JSON can omit the file bytes
  as `file: null`, including for readable GridFS-only attachments.
- Command help clarifies that `--server` and `--profile` are not accepted by
  profile-management commands.
- **Breaking:** User-profile dialog preferences now expose typed `board_id`,
  `swimlane_id`, `list_id`, and nullable `card_id` values under dynamic board IDs.
  Typed user/auth responses reject unmapped dialog properties, missing required
  IDs, invalid ID types, and nonnumeric list constraints.
- Human/JSON `api request` output write and flush failures after HTTP success
  retain the known status and mutation/retry-safety metadata, so
  automation can avoid repeating a mutation whose output could not be delivered.
- Parser errors honor output-format overrides on nested commands and do not
  treat positional values after `--` as output options.
- Full card and list reads now preserve optional watcher IDs, including empty
  arrays left after unwatching, instead of failing strict response decoding.
- Integration reads accept null titles, and global settings reads and JSON updates
  support explicit null for the 34 optional REST settings.
- Rule create/update/get/list map the built-in trigger `description` field.
- `user create` accepts username-only or email-only accounts.
- Missing-comment errors retain the actual HTTP 200 status without inventing
  an embedded Wekan 404 or server error text.
- Correct the API reference's accepted media types, input coercions, nullability,
  no-op responses and conditional failures, and repair escaped coverage-table cells.

## [0.21.0] - 2026-10-17

### Added

- Complete all 143 Wekan v11.06 API operations with `board attachment list`
  for legacy attachment links, `system schema-upgrade-status` for typed startup
  migration progress, and `auth preflight <login|register|logout>` for anonymous
  OPTIONS checks. Public probes accept an explicit server before a profile or
  login exists, without creating a profile or accessing stored credentials.

## [0.20.0] - 2026-10-17

### Added

- `user token create` and `user token delete` expose both native API token
  operations, with secret delivery and explicit unconfirmed status on creation,
  stdin input for single-token deletion, explicit delete-all confirmation, and
  human/JSON output. Wekan
  v11.06's unconfirmed single-token matching and missing-user issuance behavior
  are preserved and documented. Self-targeted delete-all rejects changed
  credentials and serializes concurrent local logout/login through its request.

## [0.19.0] - 2026-10-17

### Added

- `board import`, `board import-zip`, and `card import-ics` expose all four native
  import operations with file/stdin input, member mapping, CSV and XLSX encoding,
  ZIP scope/section controls, timeout overrides, and typed human/JSON results.
  Pinned HTTP-200 errors, ignored ZIP checklist scope, and attachment timeouts
  remain explicit failures or documented server behavior. ICS destination/access
  rejections report permission errors while retaining native HTTP metadata.

## [0.18.0] - 2026-10-16

### Added

- `board export`, `card export`, and `attachment export` for all ten native export
  operations, with format, scope, section, locale, and explicit authentication
  controls. Pinned ZIP and Excel/PDF failures remain explicit errors.
- Export files use protected atomic destinations or validated raw stdout, with
  disk staging, strict JSON decoding, and no aggregate 64 MiB export limit.
  Native board JSON includes import history and its source metadata.

### Fixed

- Board JSON exports accept watched cards and subtasks, preserving watcher IDs
  and empty watcher arrays after unwatching.
- Board JSON exports accept UI-created checklists and preserve their optional
  creator IDs.
- Trello board exports preserve null card label IDs instead of failing with a
  protocol error.

## [0.17.0] - 2026-10-16

### Changed

- **Breaking:** Rename `checklist-item` commands to `checklist item` and
  `custom-field-item` commands to `custom-field item`. The old spellings are no
  longer accepted; arguments and structured output are unchanged.

## [0.16.0] - 2026-10-15

### Added

- `admin domain list`, `admin org list`, and `admin team list` for domain user
  counts and organization/team feature summaries.
- Individual and instance-wide organization/team feature updates, with typed
  booleans, complete human/JSON results, and confirmation for bulk changes.

## [0.15.0] - 2026-10-15

### Added

- `admin settings get/update` and `admin attachment-settings get/update` for
  global REST settings, storage backends, upload restrictions, transfer limits,
  and migration configuration, with typed flags and strict JSON file/stdin input.
- Cloud credential file/stdin inputs, masked credential-presence output, complete
  human/JSON settings, and explicit errors for unmapped response fields.

## [0.14.0] - 2026-10-15

### Added

- `rule list/get/create/update/delete` for board automation, with bounded typed
  JSON definitions from arguments, files, or stdin and complete human/JSON output.
- Rule payloads cover all built-in activity, schedule, button, and action fields.
  Updates preserve native merge semantics and unconfirmed effects; deletion
  requires confirmation or `--yes` and removes referenced trigger/action documents.

### Fixed

- Rule creation and updates reject invalid `lastRunAt` timestamps before writing
  definitions that rule reads cannot decode.
- Rule get/list accept responses up to 64 MiB so large definitions accepted by
  create/update remain readable.

## [0.13.0] - 2026-10-15

### Added

- `board card-settings get/update` for all card display controls and aging
  thresholds, with explicit boolean/integer inputs and complete typed human/JSON
  output. Updates require at least one setting and preserve omitted fields.
- `board domain list/add/remove` for native domain-sharing operations. Listing
  requires site administration; valid writes preserve Wekan v11.06's
  `not-authorized` failure as exit-5 errors with native metadata.

## [0.12.0] - 2026-10-15

### Added

- `integration list/get/create/update/delete` for board webhooks, including
  stdin token input, explicit token clearing, and complete typed human/JSON output.
- `integration activity add/remove` for webhook subscriptions, plus complete
  replacement or clearing through integration update. Removal runs directly;
  integration deletion requires confirmation or `--yes`.
- Integration update and delete report unconfirmed matched effects. Update errors
  preserve possible partial writes, and missing reads/subscription targets retain
  Wekan v11.06's HTTP 200 metadata in `not_found` errors.

## [0.11.0] - 2026-10-14

### Added

- Native board, card, list, and swimlane copying, plus list/swimlane moving,
  with destination selectors and numeric or exact JSON position inputs.
- `card count` for board/list totals, `card list --swimlane`, and `card get`
  by ID alone, including archived cards. Existing scoped reads remain available.
- All copy/move results report `mutation_confirmed: false` and explain unconfirmed
  effects in human output. Explicit ambiguous-outcome errors preserve
  Wekan v11.06's source-list retention, asynchronous default-swimlane insertion,
  and partial cross-board move failures.
- Copy documentation records Wekan v11.06 returning success while omitting
  card attachments in board, card, list, and swimlane copies.

### Security

- Upgrade the TLS dependency to rustls 0.23.46, including upstream fixes for
  RUSTSEC-2026-0346, RUSTSEC-2026-0347, RUSTSEC-2026-0348, and RUSTSEC-2026-0349.

## [0.10.0] - 2026-10-14

### Added

- Grouped `card bulk create`, `card bulk delete`, and `card bulk labels` commands
  for native batches of up to 500 cards. Creation accepts inline JSON, files,
  or stdin; incomplete batches return exit 5 with every returned outcome.
- `board label add`, `board label list`, and `card label list` for reusable board
  labels and focused reads with typed human/JSON output.

### Fixed

- Bulk card creation bounds JSON input to 50 MiB and rejects non-regular file
  sources before reading, preventing unbounded buffering and pipe hangs.
- Bulk label updates preserve stored null label IDs in successful and incomplete
  results instead of rejecting Wekan's HTTP 200 response.
- Bulk card deletion rechecks stored credentials after confirmation and sends
  no request if the credential was replaced, removed, or expired while waiting.
- Bulk-delete help and confirmation disclose that Wekan v11.06 retains ordinary
  attachment metadata and file bytes even after successful card deletion.

## [0.9.0] - 2026-10-13

### Added

- Nested `board member`, `card member`, and `card assignee` commands for
  membership lists and individual additions/removals, plus board member roles
  and permission updates. Typed human/JSON output distinguishes unconfirmed
  board acknowledgments from returned scoped card snapshots and preserves
  Wekan v11.06 errors and no-op behavior.

## [0.8.0] - 2026-10-13

### Added

- Complete `dependency` commands for board/card listings, create-or-update,
  nullable and empty metadata updates, and confirmed removal. Typed human/JSON
  output preserves Wekan v11.06 defaults, server errors, and unconfirmed
  acknowledgments for updates/removals that may match no edge.

### Fixed

- Card detail reads accept raw dependency type strings, including empty and
  unfamiliar stored values, while retaining strict field and type decoding.

## [0.7.0] - 2026-10-13

### Added

- Complete `attachment` commands for board/scoped listings, metadata, file or
  stdin uploads, file or raw stdout downloads, board backgrounds, copying,
  moving, and confirmed deletion. Downloads preserve existing files unless
  `--overwrite` is supplied and report completed-file context on output errors.
  Strict typed output exposes the board-wide results returned for deeper list
  scopes by Wekan v11.06. Upload, background-upload, copy, and move use 60-second
  deadlines so the pinned server's HTTP 408 failures can be reported.

### Fixed

- Attachment uploads reject named pipes and other non-regular file sources before
  opening them, avoiding FIFO hangs on Unix.
- Attachment deletion rejects credentials removed, replaced, or expired during
  confirmation before sending a destructive request.

## [0.6.0] - 2026-10-13

### Added

- Full `custom-field` and `custom-field-item` commands for definition and dropdown
  management, plus `card set-custom-field` and `card find-by-custom-field`, with
  strict typed human/JSON output and exact JSON input forms for Wekan v11.06.
  Custom-field deletions report a requested, unconfirmed operation; missing
  definition lookups preserve HTTP 200 without invented server metadata. Card
  lookup rejects empty and dot-only values before HTTP instead of sending an
  incorrect endpoint. Definition and dropdown-item deletion prompts warn that
  deletion affects all boards associated with a shared field. Optional settings
  preserve explicit nulls in requests and accept nullable Wekan responses.
  Dot-only target IDs and settings whose dropdown item IDs become dot-only after
  Wekan trims whitespace are rejected before HTTP instead of losing selectors.
  Custom-field ID parsing preserves Wekan's U+0085 characters so distinct dropdown
  options remain distinct update and deletion targets.

## [0.5.0] - 2026-10-12

### Added

- Full `checklist` and `checklist-item` command families for creating, reading,
  updating items, and confirmed hard deletion, with typed human/JSON output
  and all corrected Wekan v11.06 input forms.

### Fixed

- Read UI-created checklists and checklist items through REST without rejecting
  their creator IDs, and expose optional `user_id` in detail output.
- Read checklists and items after REST card moves between boards while preserving
  the source `board_id` metadata returned by Wekan v11.06.

## [0.4.0] - 2026-10-11

### Added

- Secure raw stdin passwords for multiline and empty input, and SHA-256 password
  digest input for administrative user creation.
- Initial board owner administrator/active controls and a no-action user update.

### Fixed

- Reject unmapped workspace-node fields, including nested children, in typed
  user responses and preserve the known node fields in profile output.
- Preserve Wekan's accepted Unicode comment text during creation and reads,
  including comments containing only U+0085 (next line).
- Support partial WIP updates, nullable starred state, nullable/empty card
  creation text, Wekan date inputs and reversed user-card query ranges.
- Read back extended-year card dates, empty custom-field IDs and null labels;
  accept Wekan's custom-field value and coordinate coercions and text clearing.
- Preserve user profile settings and metadata in detail/action output, and send
  confirmed self-actions with Wekan v11.06's actual behavior.

### Security

- Escape terminal control characters in user profile map keys in human output.

## [0.3.0] - 2026-10-11

### Added

- Dedicated `card archive` and `card restore` commands, including recursive
  child-card changes and typed archive timestamps.
- Linked-card creation with `card create --linked-id`.
- Card updates for list/swimlane and cross-board movement, archive/restore,
  vote and poker settings, custom-field values, stickers, and locations.

### Fixed

- Missing linked source cards report `not_found`.
- Card detail output accepts null members in custom-field string arrays.

### Security

- Updated TLS handling to reject handshake messages sent at the wrong encryption
  level, fixing [RUSTSEC-2026-0285](https://rustsec.org/advisories/RUSTSEC-2026-0285)
  by upgrading rustls to 0.23.45.

## [0.2.1] - 2026-09-06

### Fixed

- Authentication status and user commands accept unread notifications without a
  read timestamp instead of failing with a protocol error.

## [0.2.0] - 2026-09-06

### Added

- Safe response field paths and failure categories in protocol errors.
- Command examples and grouped help for scoped resources and card updates.

### Changed

- Scoped list, swimlane, card, and comment commands use named parent selectors
  (`--board`, `--list`, and `--card`). The resource's own ID remains positional.

## [0.1.0] - 2026-08-30

### Added

- Profiles for connecting to different Wekan servers, with credentials stored
  securely by the operating system.
- Commands to register, log in, check authentication status, and log out,
  including two-factor authentication support.
- Commands to view and manage Wekan users.
- Commands to view and manage boards, lists, swimlanes, cards, and comments.
- Human-readable and JSON output.
- `wekan api request` for API operations without dedicated commands, including
  raw response output.
- Interactive confirmation prompts for destructive commands, with a `--yes`
  flag to skip the prompt.
- Strict response validation against the supported Wekan API contract.
