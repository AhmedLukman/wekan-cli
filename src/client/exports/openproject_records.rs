//! Closed record shapes normalized by Wekan v13.65 models/lib/openProjectDurations.js.
#![allow(dead_code)]
use super::validation::{Date, DiscardVec, optional};
use crate::client::decoding::{Object, string_enum};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(untagged)]
enum FileId {
    Text(String),
    Numeric(u64),
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Plain {
    Plain,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum TextFormat {
    Plain,
    Markdown,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Href {
    href: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Link {
    href: String,
    #[serde(default, deserialize_with = "optional")]
    title: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(super) struct RevisionLinks {
    #[serde(rename = "self", default, deserialize_with = "optional")]
    self_link: Option<Object<Href>>,
    #[serde(default, deserialize_with = "optional")]
    author: Option<Object<Link>>,
    #[serde(default, deserialize_with = "optional")]
    project: Option<Object<Link>>,
    #[serde(default, deserialize_with = "optional")]
    show_revision: Option<Object<Link>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(super) struct PlainText {
    #[serde(deserialize_with = "string_enum")]
    format: Plain,
    raw: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, tag = "_type", rename_all_fields = "camelCase")]
pub(super) enum Revision {
    Revision {
        id: u64,
        identifier: String,
        created_at: Date,
        #[serde(default, deserialize_with = "optional")]
        formatted_identifier: Option<String>,
        #[serde(default, deserialize_with = "optional")]
        author_name: Option<String>,
        #[serde(default, deserialize_with = "optional")]
        message: Option<Object<PlainText>>,
        #[serde(rename = "_links", default, deserialize_with = "optional")]
        links: Option<Object<RevisionLinks>>,
    },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(super) struct FileOrigin {
    id: FileId,
    name: String,
    #[serde(default, deserialize_with = "optional")]
    mime_type: Option<String>,
    #[serde(default, deserialize_with = "optional")]
    size: Option<u64>,
    #[serde(default, deserialize_with = "optional")]
    created_at: Option<Date>,
    #[serde(default, deserialize_with = "optional")]
    last_modified_at: Option<Date>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(super) struct FileLinks {
    #[serde(default, deserialize_with = "optional")]
    storage: Option<Object<Href>>,
    #[serde(default, deserialize_with = "optional")]
    container: Option<Object<Href>>,
    #[serde(rename = "self", default, deserialize_with = "optional")]
    self_link: Option<Object<Href>>,
    #[serde(default, deserialize_with = "optional")]
    static_origin_open: Option<Object<Href>>,
    #[serde(default, deserialize_with = "optional")]
    static_origin_open_location: Option<Object<Href>>,
    #[serde(default, deserialize_with = "optional")]
    static_origin_download: Option<Object<Href>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, tag = "_type", rename_all_fields = "camelCase")]
pub(super) enum FileLink {
    FileLink {
        id: u64,
        origin_data: Object<FileOrigin>,
        #[serde(default, deserialize_with = "optional")]
        created_at: Option<Date>,
        #[serde(default, deserialize_with = "optional")]
        updated_at: Option<Date>,
        #[serde(rename = "_links", default, deserialize_with = "optional")]
        links: Option<Object<FileLinks>>,
    },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(super) struct ReactionLinks {
    reactable: Object<Href>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, tag = "_type", rename_all_fields = "camelCase")]
pub(super) enum EmojiReaction {
    EmojiReaction {
        id: String,
        reaction: String,
        emoji: String,
        reactions_count: u64,
        first_reaction_at: Date,
        #[serde(rename = "_links")]
        links: Object<ReactionLinks>,
    },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(super) struct ActionLinks {
    #[serde(rename = "self")]
    self_link: Object<Href>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, tag = "_type", rename_all_fields = "camelCase")]
pub(super) enum CustomAction {
    CustomAction {
        #[serde(default, deserialize_with = "optional")]
        name: Option<String>,
        description: Option<String>,
        #[serde(rename = "_links")]
        links: Object<ActionLinks>,
    },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(super) struct Label {
    title: String,
    #[serde(default, deserialize_with = "optional")]
    color: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(super) struct User {
    #[serde(default, deserialize_with = "optional")]
    name: Option<String>,
    #[serde(default, deserialize_with = "optional")]
    username: Option<String>,
    #[serde(default, deserialize_with = "optional")]
    avatar_url: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(super) struct FormattedText {
    #[serde(deserialize_with = "string_enum")]
    format: TextFormat,
    raw: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(super) struct RepositoryLinks {
    #[serde(rename = "self", default, deserialize_with = "optional")]
    self_link: Option<Object<Link>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(super) struct BranchLinks {
    #[serde(rename = "self", default, deserialize_with = "optional")]
    self_link: Option<Object<Link>>,
    #[serde(default, deserialize_with = "optional")]
    work_package: Option<Object<Link>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(super) struct MergeRequestLinks {
    #[serde(rename = "self", default, deserialize_with = "optional")]
    self_link: Option<Object<Link>>,
    #[serde(default, deserialize_with = "optional")]
    pipelines: Option<Object<Href>>,
    #[serde(default, deserialize_with = "optional")]
    latest_pipeline: Option<Object<Link>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(super) struct PipelineLinks {
    #[serde(rename = "self", default, deserialize_with = "optional")]
    self_link: Option<Object<Link>>,
    #[serde(default, deserialize_with = "optional")]
    merge_request: Option<Object<Link>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, tag = "_type", rename_all_fields = "camelCase")]
pub(super) enum GithubCheckRun {
    GithubCheckRun {
        id: u64,
        name: String,
        #[serde(default, deserialize_with = "optional")]
        status: Option<String>,
        #[serde(default, deserialize_with = "optional")]
        conclusion: Option<String>,
        #[serde(default, deserialize_with = "optional")]
        output_title: Option<String>,
        #[serde(default, deserialize_with = "optional")]
        started_at: Option<Date>,
        #[serde(default, deserialize_with = "optional")]
        completed_at: Option<Date>,
        #[serde(default, deserialize_with = "optional")]
        html_url: Option<String>,
        #[serde(default, deserialize_with = "optional")]
        details_url: Option<String>,
        #[serde(default, deserialize_with = "optional")]
        app_owner_avatar_url: Option<String>,
        #[serde(default, deserialize_with = "optional")]
        output_summary: Option<String>,
    },
}

// Repository records share the same metadata but have different required identities,
// link types and payloads. Keep each collection closed to all other variants.
macro_rules! repository_record {
    ($kind:ident { $($fields:tt)* }) => {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields, tag = "_type", rename_all_fields = "camelCase")]
        pub(super) enum $kind {
            $kind {
                id: u64,
                #[serde(default, deserialize_with = "optional")]
                state: Option<String>,
                #[serde(default, deserialize_with = "optional")]
                project_name: Option<String>,
                #[serde(default, deserialize_with = "optional")]
                author_name: Option<String>,
                #[serde(default, deserialize_with = "optional")]
                external_updated_at: Option<Date>,
                #[serde(default, deserialize_with = "optional")]
                created_at: Option<Date>,
                #[serde(default, deserialize_with = "optional")]
                updated_at: Option<Date>,
                #[serde(default, deserialize_with = "optional")]
                authored_at: Option<Date>,
                #[serde(default, deserialize_with = "optional")]
                started_at: Option<Date>,
                #[serde(default, deserialize_with = "optional")]
                completed_at: Option<Date>,
                #[serde(default, deserialize_with = "optional")]
                web_url: Option<String>,
                #[serde(default, deserialize_with = "optional")]
                labels: Option<DiscardVec<Object<Label>>>,
                #[serde(default, deserialize_with = "optional")]
                author: Option<Object<User>>,
                $($fields)*
            }
        }
    };
}

repository_record!(RepositoryIssue {
    display_id: String,
    title: String,
    #[serde(default, deserialize_with = "optional")]
    description: Option<Object<FormattedText>>,
    #[serde(rename = "_links", default, deserialize_with = "optional")]
    links: Option<Object<RepositoryLinks>>,
});

repository_record!(RepositoryMergeRequest {
    display_id: String,
    title: String,
    #[serde(default, deserialize_with = "optional")]
    description: Option<Object<FormattedText>>,
    #[serde(default, deserialize_with = "optional")]
    comments_count: Option<u64>,
    #[serde(default, deserialize_with = "optional")]
    review_comments_count: Option<u64>,
    #[serde(default, deserialize_with = "optional")]
    additions_count: Option<u64>,
    #[serde(default, deserialize_with = "optional")]
    deletions_count: Option<u64>,
    #[serde(default, deserialize_with = "optional")]
    changed_files_count: Option<u64>,
    #[serde(default, deserialize_with = "optional")]
    draft: Option<bool>,
    #[serde(default, deserialize_with = "optional")]
    merged: Option<bool>,
    #[serde(default, deserialize_with = "optional")]
    merged_at: Option<Date>,
    #[serde(default, deserialize_with = "optional")]
    merged_by: Option<Object<User>>,
    #[serde(default, deserialize_with = "optional")]
    repository_url: Option<String>,
    #[serde(default, deserialize_with = "optional")]
    github_check_runs: Option<DiscardVec<Object<GithubCheckRun>>>,
    #[serde(rename = "_links", default, deserialize_with = "optional")]
    links: Option<Object<MergeRequestLinks>>,
});

repository_record!(RepositoryBranch {
    name: String,
    #[serde(rename = "_links", default, deserialize_with = "optional")]
    links: Option<Object<BranchLinks>>,
});

repository_record!(RepositoryCommit {
    sha: String,
    #[serde(default, deserialize_with = "optional")]
    message: Option<Object<FormattedText>>,
    #[serde(rename = "_links", default, deserialize_with = "optional")]
    links: Option<Object<RepositoryLinks>>,
});

repository_record!(RepositoryPipeline {
    status: String,
    #[serde(default, deserialize_with = "optional")]
    details_url: Option<String>,
    #[serde(rename = "_links", default, deserialize_with = "optional")]
    links: Option<Object<PipelineLinks>>,
});
