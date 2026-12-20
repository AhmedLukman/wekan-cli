# Board integrations and webhook subscriptions

Integration commands target Wekan v13.65. All require `--board BOARD_ID` and
accept `--server URL`, `--profile PROFILE`, `--output human|json`,
`--allow-insecure-http`, and `--help` (`-h`). Raw output is unsupported.

## Commands

```console
wekan integration list --board BOARD_ID
wekan integration get INTEGRATION_ID --board BOARD_ID
wekan integration create --board BOARD_ID --url https://hooks.example.com/wekan
wekan integration update INTEGRATION_ID --board BOARD_ID --enabled false
wekan integration update INTEGRATION_ID --board BOARD_ID --title "Delivery" --url https://hooks.example.com/delivery
wekan integration update INTEGRATION_ID --board BOARD_ID --token-stdin
wekan integration update INTEGRATION_ID --board BOARD_ID --clear-token
wekan integration update INTEGRATION_ID --board BOARD_ID --activity createCard --activity addComment
wekan integration update INTEGRATION_ID --board BOARD_ID --clear-activities
wekan integration activity add INTEGRATION_ID --board BOARD_ID --activity createCard --activity addComment
wekan integration activity remove INTEGRATION_ID --board BOARD_ID --activity all
wekan integration delete INTEGRATION_ID --board BOARD_ID --yes
```

Creation requires a URL and accepts `--changed-field` and `--signing-secret-stdin`. Wekan creates an enabled integration of
type `outgoing-webhooks`, subscribed to `["all"]`, without a title or token.
Use update to configure those fields. The URL is sent unchanged; Wekan validates
HTTP/HTTPS and rejects unsafe or unresolvable destinations.

Update accepts any combination of `--enabled true|false`, `--title TEXT`,
`--url URL`, `--token-stdin` or `--clear-token`, and repeated `--activity VALUE`
or `--clear-activities`, changed field filters and signing options. Omitted fields stay unchanged. An update without field
flags sends `{}` and receives an acknowledgement. An empty title clears it.
The integration type is read-only through these REST operations.

`--token-stdin` reads UTF-8 through EOF, removes one final LF or CRLF, and
preserves all other bytes. Empty input is rejected before an HTTP request;
`--clear-token` explicitly sends an empty string. The two flags conflict.
Tokens cannot be supplied as command arguments or environment variables.
They are redacted from diagnostics and debug output and excluded from all
integration read results.

## Activity subscriptions

Update's `--activity` flags replace the entire subscription array.
`--clear-activities` sends `[]` and conflicts with those flags.
Activity add and remove each require at least one `--activity`; flags may repeat.
The CLI preserves input order, duplicates, and activity strings without imposing
an enum. Wekan controls cleaning and storage.

Activity add uses Wekan's native set addition: already present values are not
added again, and duplicates already in the array remain. Remove deletes all
matching occurrences; absent values have no effect. Both return the saved array.
Removal executes directly, without `--yes` or a confirmation prompt.

Adding a named activity to `["all"]` leaves `all` present. To narrow subscriptions,
replace the array with update or remove `all` explicitly. `integration get`
shows the current subscriptions; there is no separate subscription GET endpoint.

## Results, permissions, and pinned behavior

List returns `board_id` and `integrations` in server order. Both list and get
return `integration_id`, `board_id`, `enabled`, and `activities` to ordinary
board readers. Board and site administrators also see `user_id`, `title`,
`integration_type`, `url`, `created_at`, `modified_at` and delivery metadata.
An absent administrator title is JSON null. Dates are validated and preserved.
Each projection rejects unknown fields, missing required values and invalid types.
A mismatched resource ID produces `protocol_error`.

Create returns the board and new integration IDs. Update returns those IDs
and `submitted_fields`. Delete returns the board and integration IDs.
Activity mutations
return `board_id`, `integration_id`, `action` (`add` or `remove`),
`requested_activities`, and Wekan's returned `activities`. Human output renders
all mapped fields and escapes terminal controls.

Board access permits reads; mutations require board administration.
Integration deletion uses the existing confirmation flow, or `--yes` for scripts.
Declining confirmation returns a cancellation result without sending HTTP.

Lookups, updates, deletions, and activity changes return HTTP 404 for a
missing board or an integration absent from the selected board. The CLI
identifies the missing resource and preserves Wekan's `Board not found` or
`Integration not found` in `details.server_error`. When a submitted URL fails
validation, Wekan responds with HTTP 400 and preserves the existing title and
enabled state.

Source evidence: pinned [REST routes](https://github.com/wekan/wekan/blob/v13.65/server/models/integrations.js)
and [integration schema](https://github.com/wekan/wekan/blob/v13.65/models/integrations.js).
The isolated lifecycle suite verifies these behaviors against the pinned Compose
image. Outbound webhook delivery is outside this slice.

Declining integration deletion returns the shared cancellation result with
operation `integration_delete`.

## Delivery overrides and metadata

`integration update` accepts `--notification-delivery JSON`, for example
`'{"webhook":{"text":false,"schedule":"daily","dailyTime":"09:30","timezone":"Africa/Nairobi"}}'`.
The typed webhook keys are `text`, `fields`, `grouping`, `schedule`,
`intervalMinutes`, `dailyTime`, `quietStart`, `quietEnd`, and `timezone`.
`--clear-notification-delivery` conflicts with the JSON input and restores
inheritance from board/administrator defaults. Wekan validates delivery settings
before any field writes. Reads expose `notification_delivery`,
`mattermost_direct_messages`, and `bot`; omitted metadata becomes null.

## Incoming email providers

```console
wekan integration inbound-email submit --file message.json --headers-file provider-headers.json
wekan integration inbound-email bounce mailgun --file bounce.json --headers-file provider-headers.json
```

These endpoints use provider authentication, without the selected profile's
session token. `--file PATH|-` preserves original bytes, including signed bodies.
`--headers-file PATH` is a regular JSON object of string header values; stdin is
reserved for the payload. Header values are secret inputs and are redacted from
diagnostics. `submit` and `bounce` accept `--content-type`, defaulting to
`application/json`; RFC822 and multipart messages require their native media
type and boundary.

Bounce providers are `mailgun`, `sendgrid`, `postmark`, `brevo`, `mailjet`,
`sparkpost`, `mandrill`, and `resend`. The server's configured provider secrets,
signatures and recipient matching determine acceptance.
Results are typed native receipts; the CLI does not fabricate signatures or
convert provider payloads.

The Amazon SES/SNS endpoint is intentionally excluded from typed CLI support.

## Change filters and webhook signing

```console
wekan integration create --board BOARD_ID --url https://hooks.example.com/wekan --changed-field dates --changed-field listId --signing-secret-stdin
wekan integration update INTEGRATION_ID --board BOARD_ID --changed-field members
wekan integration update INTEGRATION_ID --board BOARD_ID --clear-changed-fields --clear-signing-secret
```

Create and update accept repeated `--changed-field` values from `dates`,
`members`, `customFields` and `listId`. The filter limits subscribed events
to the selected kinds of changes. An update replaces the full filter.
`--clear-changed-fields` clears it and conflicts with `--changed-field`.
Administrators can read `changed_fields`.

Use `--signing-secret-stdin` to read a secret through EOF. The CLI removes
one trailing newline and rejects empty input. On update, this option conflicts
with `--token-stdin` and `--clear-signing-secret`. Wekan omits the signing
secret from reads. Omit the signing options to leave the secret unchanged.
Wekan trims surrounding whitespace when storing a signing secret. An update
with only spaces can remove the stored secret even without `--clear-signing-secret`.
Use a nonblank secret with no surrounding whitespace and configure the receiver
with that same value. A successful read always excludes the secret.
