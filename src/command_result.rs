mod admin;
mod api;
pub mod attachments;
mod auth;
mod board_settings;
mod boards;
mod bulk_cards;
mod cards;
mod checklist_items;
mod checklists;
mod comments;
mod custom_field_items;
mod custom_fields;
mod dependencies;
mod exports;
mod imports;
mod integrations;
mod lists;
mod profiles;
mod rules;
mod self_update;
mod skills;
mod swimlanes;
mod users;

use serde::Serialize;

pub use admin::*;
pub use api::{
    ApiResponseSuccess, RawApiResponseData, RawResponseBody, RawResponseHeader, RawValueEncoding,
};
pub use attachments::*;
pub use auth::{
    AuthPreflightSuccess, AuthStatusEmail, AuthStatusSuccess, AuthStatusUser, AuthSuccess,
    LogoutScope, LogoutSuccess,
};
pub use board_settings::*;
pub use boards::{
    AssigneeEffortSettings, BoardCopySuccess, BoardCountSuccess, BoardCreateSuccess,
    BoardDeleteSuccess, BoardDetail, BoardDetailDomain, BoardDetailLabel, BoardDetailMember,
    BoardDetailOrganization, BoardDetailTeam, BoardDetailWatcher, BoardDirectory,
    BoardDirectoryMember, BoardLabelAdded, BoardLabelCollection, BoardLabelDeleted, BoardListScope,
    BoardListSuccess, BoardMemberCollectionSuccess, BoardMemberMutationSuccess,
    BoardMemberSubmittedField, BoardMemberUpdateSuccess, BoardRenameSuccess, BoardSummary,
    UserBoardSummary,
};
pub use bulk_cards::*;
pub use cards::{
    AssigneeEffort, AssigneeEffortSuccess, BoardCardCollectionSuccess, BoardCardCustomField,
    BoardCardSummary, BotRunReport, BotRunStatus, CardArchiveSuccess,
    CardAssigneeCollectionSuccess, CardCollectionSuccess, CardCopySuccess, CardCountSuccess,
    CardCreateSuccess, CardCustomFieldQuerySuccess, CardCustomFieldSetSuccess, CardDeleteMode,
    CardDeleteSuccess, CardDetail, CardDetailCustomField, CardDetailCustomFieldValue,
    CardDetailDependency, CardDetailLocation, CardDetailPoker, CardDetailSticker,
    CardDetailStickerHighlight, CardDetailVote, CardHistory, CardHistoryEntry, CardLabelCollection,
    CardMemberCollectionSuccess, CardMembershipKind, CardMembershipMutationSuccess,
    CardRestoreSuccess, CardSubmittedField, CardSummary, CardUpdateSuccess, EffortTotals,
    IndividualEffort, MissingCardField, SwimlaneCardCollectionSuccess, SwimlaneCardSummary,
};
pub use checklist_items::{
    ChecklistItemCreateSuccess, ChecklistItemDeleteMode, ChecklistItemDeleteSuccess,
    ChecklistItemDetail, ChecklistItemSubmittedField, ChecklistItemUpdateSuccess,
};
pub use checklists::{
    ChecklistCollectionSuccess, ChecklistCreateSuccess, ChecklistDeleteMode,
    ChecklistDeleteSuccess, ChecklistDetail, ChecklistItemSummary, ChecklistSummary,
};
pub use comments::{
    BoardCommentSummary, BoardComments, CommentCollectionSuccess, CommentCreateSuccess,
    CommentDeleteMode, CommentDeleteSuccess, CommentDetail, CommentSummary,
};
pub use custom_field_items::{
    CustomFieldItemCreateSuccess, CustomFieldItemDeleteMode, CustomFieldItemDeleteSuccess,
    CustomFieldItemSubmittedField, CustomFieldItemUpdateSuccess,
};
pub use custom_fields::{
    CustomFieldCollectionSuccess, CustomFieldCreateSuccess, CustomFieldDeleteMode,
    CustomFieldDeleteSuccess, CustomFieldDetail, CustomFieldDropdownItem, CustomFieldSettings,
    CustomFieldSubmittedField, CustomFieldSummary, CustomFieldUpdateSuccess,
};
pub use dependencies::{
    BoardDependencyCollectionSuccess, CardDependencyCollectionSuccess, DependencyCreateSuccess,
    DependencyDeleteSuccess, DependencyLine, DependencySubmittedField, DependencySummary,
    DependencyUpdateSuccess,
};
pub(crate) use exports::StagedExport;
pub use exports::{ExportResource, ExportSuccess};
pub use imports::*;
pub use integrations::*;
pub use lists::{
    ImportSyncStatus, ListArchiveSuccess, ListCollectionSuccess, ListCreateSuccess, ListDeleteMode,
    ListDeleteSuccess, ListDetail, ListSummary, ListTransferSuccess, ListUpdateSuccess,
    ListUpdatedField, ListWipLimitDetail,
};
pub use profiles::{ProfileItem, ProfileListSuccess, ProfileRemoveSuccess};
pub use rules::*;
pub(crate) use self_update::StartupUpdateOutcome;
pub use self_update::{InstallationMethod, SelfUpdateStatus, SelfUpdateSuccess};
pub use skills::{SkillListSuccess, SkillShowSuccess, SkillTopicSummary};
pub use swimlanes::{
    SwimlaneCollectionSuccess, SwimlaneCreateSuccess, SwimlaneDeleteMode, SwimlaneDeleteSuccess,
    SwimlaneDetail, SwimlaneSummary, SwimlaneTransferSuccess, SwimlaneUpdateSuccess,
    SwimlaneUpdatedField,
};
pub use users::{
    UserBoardMembership, UserBoardsSuccess, UserCard, UserCardsSuccess, UserCreateSuccess,
    UserDeleteSuccess, UserDetail, UserDialogOptionsDetail, UserEmail, UserListSuccess,
    UserLoginAction, UserLoginChangeSuccess, UserOrganization, UserOwnershipSuccess,
    UserProfileDetail, UserProfileNotificationDetail, UserProfileStarredPageDetail,
    UserSessionData, UserSummary, UserTeam, UserTokenCreateSuccess, UserTokenDeleteScope,
    UserTokenDeleteSuccess, UserWorkspaceNodeDetail,
};

#[derive(Debug, Eq, PartialEq)]
pub enum CommandSuccess {
    SelfUpdate(SelfUpdateSuccess),
    BotRunReported(BotRunReport),
    InboundEmailSubmitted(InboundEmailReceipt),
    EmailBounceSubmitted(BounceReceipt),
    SkillList(SkillListSuccess),
    SkillShown(SkillShowSuccess),
    AuthPreflight(AuthPreflightSuccess),
    SchemaUpgradeStatus(crate::client::system::SchemaUpgradeState),
    BoardAttachments(attachments::BoardAttachmentCollectionSuccess),
    BoardImported(BoardImportSuccess),
    ImportUploaded(ImportUploadSuccess),
    TrelloImported(TrelloImportResult),
    ZipImported(ZipImportSuccess),
    IcsImported(IcsImportSuccess),
    Exported(ExportSuccess),
    AdminDomains(AdminDomainCollectionSuccess),
    OauthProviderSettings(Box<OauthProviderSettings>),
    PasswordlessSettings(PasswordlessSettings),
    ProblemsOverview(ProblemsOverview),
    ProblemStream(ProblemPage),
    ProblemAcknowledged(ProblemAcknowledgment),
    AdminOrganizations(AdminOrganizationCollectionSuccess),
    AdminTeams(AdminTeamCollectionSuccess),
    AdminOrganizationUpdated(Box<AdminOrganizationUpdateSuccess>),
    AdminTeamUpdated(Box<AdminTeamUpdateSuccess>),
    AdminOrganizationFeaturesUpdatedAll(AdminFeaturesUpdateAllSuccess),
    AdminTeamFeaturesUpdatedAll(AdminFeaturesUpdateAllSuccess),
    GlobalSettings(Box<GlobalSettingsSuccess>),
    GlobalSettingsUpdated(Box<GlobalSettingsUpdateSuccess>),
    AttachmentSettings(Box<AttachmentSettingsSuccess>),
    AttachmentSettingsUpdated(Box<AttachmentSettingsUpdateSuccess>),
    RuleCollection(RuleCollectionSuccess),
    RuleShown(Box<RuleDetail>),
    RuleCreated(RuleCreateSuccess),
    RuleUpdated(RuleUpdateSuccess),
    RuleDeleted(RuleDeleteSuccess),
    BoardCardSettings(BoardCardSettingsSuccess),
    BoardViewSettings(BoardViewSettingsSuccess),
    BoardCardFieldOrder(BoardCardFieldOrderSuccess),
    BoardCardSettingsUpdated(BoardCardSettingsUpdateSuccess),
    BoardDomains(BoardDomainCollectionSuccess),
    BoardDomainChanged(BoardDomainMutationSuccess),
    IntegrationCollection(IntegrationCollectionSuccess),
    IntegrationShown(IntegrationDetail),
    IntegrationCreated(IntegrationCreateSuccess),
    IntegrationUpdated(IntegrationUpdateSuccess),
    IntegrationDeleted(IntegrationDeleteSuccess),
    IntegrationActivitiesChanged(IntegrationActivityMutationSuccess),
    BoardCopied(boards::BoardCopySuccess),
    CardCopied(cards::CardCopySuccess),
    ListCopied(lists::ListTransferSuccess),
    ListMoved(lists::ListTransferSuccess),
    SwimlaneCopied(swimlanes::SwimlaneTransferSuccess),
    SwimlaneMoved(swimlanes::SwimlaneTransferSuccess),
    CardCount(CardCountSuccess),
    BoardCards(BoardCardCollectionSuccess),
    SwimlaneCards(SwimlaneCardCollectionSuccess),
    CardHistory(CardHistory),
    AssigneeEffort(AssigneeEffortSuccess),
    CardBatch(CardBatchResult),
    CardLabels(CardLabelCollection),
    BoardLabels(BoardLabelCollection),
    BoardLabelAdded(BoardLabelAdded),
    BoardLabelDeleted(BoardLabelDeleted),
    BoardDirectory(BoardDirectory),
    BoardMembers(BoardMemberCollectionSuccess),
    BoardMemberChanged(BoardMemberMutationSuccess),
    BoardMemberUpdated(BoardMemberUpdateSuccess),
    CardMembers(CardMemberCollectionSuccess),
    CardAssignees(CardAssigneeCollectionSuccess),
    CardMembershipChanged(CardMembershipMutationSuccess),
    BoardDependencies(BoardDependencyCollectionSuccess),
    CardDependencies(CardDependencyCollectionSuccess),
    DependencyCreated(DependencyCreateSuccess),
    DependencyUpdated(DependencyUpdateSuccess),
    DependencyDeleted(DependencyDeleteSuccess),
    AttachmentList(AttachmentCollectionSuccess),
    AttachmentShown(crate::client::attachments::AttachmentInfo),
    AttachmentUploaded(attachments::AttachmentUploadSuccess),
    BackgroundUploaded(crate::client::attachments::BackgroundUploadResponse),
    AttachmentCopied(crate::client::attachments::AttachmentCopyResponse),
    AttachmentMoved(crate::client::attachments::AttachmentMoveResponse),
    AttachmentDeleted(crate::client::attachments::AttachmentDeleteResponse),
    AttachmentSoftDeleted(AttachmentSoftDeleteSuccess),
    AttachmentRestored(AttachmentRestoreSuccess),
    DeletedAttachments(DeletedAttachmentCollectionSuccess),
    AttachmentDownloaded(AttachmentDownloadSuccess),
    ApiResponse(ApiResponseSuccess),
    Cancelled(CancellationSuccess),
    Registration(AuthSuccess),
    Login(AuthSuccess),
    Logout(LogoutSuccess),
    AuthStatus(AuthStatusSuccess),
    UserCurrent(UserDetail),
    UserList(UserListSuccess),
    UserShown(UserDetail),
    UserUpdated(UserDetail),
    UserCards(UserCardsSuccess),
    UserCreated(UserCreateSuccess),
    UserBoards(UserBoardsSuccess),
    UserOwnershipTaken(UserOwnershipSuccess),
    UserLoginChanged(UserLoginChangeSuccess),
    UserDeleted(UserDeleteSuccess),
    UserTokenCreated(UserTokenCreateSuccess),
    UserTokenDeleted(UserTokenDeleteSuccess),
    BoardList(BoardListSuccess),
    BoardCount(BoardCountSuccess),
    BoardShown(Box<BoardDetail>),
    BoardCreated(BoardCreateSuccess),
    BoardRenamed(BoardRenameSuccess),
    BoardDeleted(BoardDeleteSuccess),
    ListCollection(ListCollectionSuccess),
    ListShown(ListDetail),
    ListCreated(ListCreateSuccess),
    ListUpdated(ListUpdateSuccess),
    ListArchived(ListArchiveSuccess),
    ListRestored(ListArchiveSuccess),
    ListDeleted(ListDeleteSuccess),
    CardCollection(CardCollectionSuccess),
    CardShown(Box<CardDetail>),
    CardCreated(CardCreateSuccess),
    CardUpdated(CardUpdateSuccess),
    CardArchived(CardArchiveSuccess),
    CardRestored(CardRestoreSuccess),
    CardDeleted(CardDeleteSuccess),
    ChecklistCollection(ChecklistCollectionSuccess),
    ChecklistShown(ChecklistDetail),
    ChecklistCreated(ChecklistCreateSuccess),
    ChecklistUpdated(ChecklistCreateSuccess),
    ChecklistDeleted(ChecklistDeleteSuccess),
    ChecklistItemShown(ChecklistItemDetail),
    ChecklistItemCreated(ChecklistItemCreateSuccess),
    ChecklistItemUpdated(ChecklistItemUpdateSuccess),
    ChecklistItemDeleted(ChecklistItemDeleteSuccess),
    CustomFieldCollection(CustomFieldCollectionSuccess),
    CustomFieldShown(CustomFieldDetail),
    CustomFieldCreated(CustomFieldCreateSuccess),
    CustomFieldUpdated(CustomFieldUpdateSuccess),
    CustomFieldDeleted(CustomFieldDeleteSuccess),
    CustomFieldItemsCreated(CustomFieldItemCreateSuccess),
    CustomFieldItemUpdated(CustomFieldItemUpdateSuccess),
    CustomFieldItemDeleted(CustomFieldItemDeleteSuccess),
    CardCustomFieldSet(CardCustomFieldSetSuccess),
    CardCustomFieldQuery(CardCustomFieldQuerySuccess),
    BoardComments(BoardComments),
    CommentCollection(CommentCollectionSuccess),
    CommentShown(CommentDetail),
    CommentCreated(CommentCreateSuccess),
    CommentUpdated(CommentCreateSuccess),
    CommentDeleted(CommentDeleteSuccess),
    SwimlaneCollection(SwimlaneCollectionSuccess),
    SwimlaneShown(SwimlaneDetail),
    SwimlaneCreated(SwimlaneCreateSuccess),
    SwimlaneUpdated(SwimlaneUpdateSuccess),
    SwimlaneDeleted(SwimlaneDeleteSuccess),
    ProfileAdded(ProfileItem),
    ProfileList(ProfileListSuccess),
    ProfileShown(ProfileItem),
    ProfileUsed(ProfileItem),
    ProfileUpdated(ProfileItem),
    ProfileRemoved(ProfileRemoveSuccess),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MembershipAction {
    Add,
    Remove,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DestructiveOperation {
    SelfUpdate,
    AdminOrganizationFeaturesUpdateAll,
    AdminTeamFeaturesUpdateAll,
    IntegrationDelete,
    RuleDelete,
    CardBulkDelete,
    DependencyDelete,
    AttachmentDelete,
    ApiRequest,
    AuthLogout,
    ProfileRemove,
    UserTakeOwnership,
    UserDisableLogin,
    UserDelete,
    UserTokenDelete,
    BoardDelete,
    BoardLabelDelete,
    ListDelete,
    CardDelete,
    ChecklistDelete,
    ChecklistItemDelete,
    CustomFieldDelete,
    CustomFieldItemDelete,
    CommentDelete,
    SwimlaneDelete,
}

impl DestructiveOperation {
    pub const fn as_command(self) -> &'static str {
        match self {
            Self::SelfUpdate => "self update",
            Self::AdminOrganizationFeaturesUpdateAll => "admin org features update-all",
            Self::AdminTeamFeaturesUpdateAll => "admin team features update-all",
            Self::IntegrationDelete => "integration delete",
            Self::RuleDelete => "rule delete",
            Self::CardBulkDelete => "card bulk delete",
            Self::DependencyDelete => "dependency delete",
            Self::AttachmentDelete => "attachment delete",
            Self::ApiRequest => "api request",
            Self::AuthLogout => "auth logout",
            Self::ProfileRemove => "profile remove",
            Self::UserTakeOwnership => "user take-ownership",
            Self::UserDisableLogin => "user disable-login",
            Self::UserDelete => "user delete",
            Self::UserTokenDelete => "user token delete",
            Self::BoardDelete => "board delete",
            Self::BoardLabelDelete => "board label delete",
            Self::ListDelete => "list delete",
            Self::CardDelete => "card delete",
            Self::ChecklistDelete => "checklist delete",
            Self::ChecklistItemDelete => "checklist item delete",
            Self::CustomFieldDelete => "custom-field delete",
            Self::CustomFieldItemDelete => "custom-field item delete",
            Self::CommentDelete => "comment delete",
            Self::SwimlaneDelete => "swimlane delete",
        }
    }
}

#[derive(Debug, Eq, PartialEq, Serialize)]
pub struct CancellationSuccess {
    pub cancelled: bool,
    pub operation: DestructiveOperation,
}

impl CancellationSuccess {
    pub const fn new(operation: DestructiveOperation) -> Self {
        Self {
            cancelled: true,
            operation,
        }
    }
}
