# Comments

The singular `wekan comment` command family covers every card-comment
operation exposed by the Wekan v13.65 REST API:

```console
wekan comment list --board <BOARD_ID> [--card <CARD_ID> | --since <TIMESTAMP>]
wekan comment get <COMMENT_ID> --board <BOARD_ID> --card <CARD_ID>
wekan comment create --board <BOARD_ID> --card <CARD_ID> --text <TEXT> [--parent-id <COMMENT_ID>]
wekan comment update <COMMENT_ID> --board <BOARD_ID> --card <CARD_ID> --text <TEXT>
wekan comment delete <COMMENT_ID> --board <BOARD_ID> --card <CARD_ID> [--yes]
```

Identifiers are trimmed and must not be empty. Comment creation and updating
send the text unchanged and reject text that is blank under
JavaScript's whitespace rules. Wekan trims that whitespace before insertion;
U+0085 (next line) is preserved, including when it is the entire comment, while
U+FEFF is trimmed. Pass `--parent-id` to create a reply to a comment on the
same card. For a board-wide feed, omit `--card`. Use `--since` with a timestamp
including the time zone to limit that feed. The board result includes `board_id`
and `comments`, with a `card_id` on each comment.

## Stable output

Use `--output json` for stable machine-readable envelopes. Collection, detail,
create/update, and delete data have these shapes:

```json
{"board_id":"board-id","card_id":"card-id","comments":[{"comment_id":"comment-id","text":"Hello","author_id":"user-id","parent_id":"","created_at":"2030-01-02T03:04:05Z","modified_at":"2030-01-02T03:04:05Z"}]}
{"comment_id":"comment-id","board_id":"board-id","card_id":"card-id","text":"Hello","parent_id":null,"created_at":"2030-01-02T03:04:05Z","modified_at":"2030-01-02T03:04:05Z","author_id":"user-id","sync_comment_id":null,"open_project_journal":null,"open_project_activity_detail_lengths":null,"open_project_comment_send_started_at":null,"open_project_sent_comment_id":null,"jira_comment_send_started_at":null,"jira_comment_delivery_id":null,"jira_sent_comment_id":null,"planka_comment_send_started_at":null,"planka_sent_comment_id":null,"planka_comment_sent_baseline":null,"todoist_send_started_at":null}
{"board_id":"board-id","card_id":"card-id","comment_id":"comment-id"}
{"board_id":"board-id","card_id":"card-id","comment_id":"comment-id","deleted":true,"delete_mode":"hard"}
```

These objects appear under the usual `{"ok":true,"data":...}` envelope.
Wekan's compact collection fields (`comment` and `authorId`) and full-document
fields (`text` and `userId`) are normalized to the same stable `text` and
`author_id` names. Empty, null, or omitted top-level `parentId` becomes JSON
`null`. All response objects reject unknown fields; IDs must be non-empty,
text must not be blank under JavaScript's whitespace rules, and timestamps
must be RFC3339 date-times. List and get preserve the returned text, including
U+0085.

A missing individual comment returns HTTP 404 and the CLI error `not_found`.
Listing or creating comments for a card missing from the selected board also
returns HTTP 404 and `not_found`.

**Check the board and card IDs before creating a comment.** Wekan v13.65 can
disable your account after rejecting a comment on a missing card, even if you
are a site administrator. Later requests can return HTTP 401. A site administrator
can check the account status. See [W13-007](compatibility.md).

## Verified Wekan behavior

List and get use Wekan's board-access check: normal and read-only members may
read, while no-comments, comment-only, and worker roles are rejected. Creation
uses the separate comment capability: normal, comment-only, and worker members
may create comments, while read-only and no-comments members receive HTTP 403.
Per-list role exceptions can also change creation permission. Site administrators
bypass these membership checks. The CLI preserves each native route's checks.

`comment delete` is a hard deletion and requires interactive confirmation or
command-local `--yes`. Authors may delete their own comments. A board admin may
delete another author's comment only when the board does not restrict comment
editing; other members receive a permission error. Wekan returns the card ID
after deletion, so the CLI verifies that ID before reporting the requested
comment as deleted. A malformed or mismatched successful response is reported
with `protocol_error`. A missing board or comment during deletion produces
`not_found` and is known not to have deleted anything. Declining deletion uses
cancellation operation `comment_delete`.

## Editing comments

`wekan comment update COMMENT_ID --board BOARD_ID --card CARD_ID --text TEXT`
replaces comment text through the native PUT operation. Wekan applies its
author, board administrator, and restricted-editing rules.

## Synchronization metadata

Imported OpenProject comments can include `open_project_journal` with details,
an ID, author and comment, and `open_project_activity_detail_lengths`.
Use `comment get` to read these fields.

For comments sent from Wekan, a start time records an attempt. Wekan clears
it and stores a remote comment ID when delivery is confirmed. Absent values
appear as JSON `null`.

| Provider | Send started | Remote comment ID |
|---|---|---|
| OpenProject | `open_project_comment_send_started_at` | `open_project_sent_comment_id` |
| Jira | `jira_comment_send_started_at` | `jira_sent_comment_id` |
| Planka | `planka_comment_send_started_at` | `planka_sent_comment_id` |
| Todoist | `todoist_send_started_at` | `sync_comment_id` |

`jira_comment_delivery_id` identifies a delivery attempt. Planka can also
store the source key, remote card ID and text used for synchronization as
`planka_comment_sent_baseline` with `source_key`, `card_id` and `text`.
