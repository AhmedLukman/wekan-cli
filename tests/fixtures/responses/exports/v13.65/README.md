The `live` artifacts came from a Wekan v13.65 Docker server with a board, list, card, checklist and comment. The `rich` and `minimal` fixtures exercise populated and restricted shapes independently of the live captures. The Scrum transfer fixture exercises the native sprint, release and event projection in the live catalog.

The four `dependencies` fixtures exercise the Taskwarrior, Asana, OpenProject and Jira formatters. Prepare blocks Review, Review blocks Deploy, Prepare duplicates Deploy, and Review is related to Refine. Standalone has no links. Only Deploy has a comment, so the OpenProject fixture covers relations with and without activities.

[Wekan v13.65 formatters](https://github.com/wekan/wekan/blob/v13.65/models/lib/externalExportFormatters.js)
