use time::{OffsetDateTime, format_description::well_known::Rfc3339};

use crate::{
    client::{WekanClient, WekanClientFactory},
    credentials::{CredentialMutation, CredentialRecord, CredentialStore, CredentialTarget},
    error::{AppError, ErrorCode, ErrorDetails},
    exit_code::StableExitCode,
};

use super::credential_ops::{
    credential_target, lock_credential_mutation, map_credential_load_error, preflight_credentials,
};

pub(crate) fn credential_recovery(profile: &str) -> String {
    format!(
        "Check that your account is active. To remove only this profile's local credential, run `wekan --profile {profile} auth logout --local-only` and confirm (add `--yes` for non-interactive use). Then run `wekan --profile {profile} auth login` with `--username <USERNAME>` or `--email <EMAIL>`."
    )
}

pub(crate) fn missing_credential(profile: &str) -> AppError {
    AppError::new(
        ErrorCode::CredentialNotFound,
        format!(
            "No credential is stored for profile `{profile}`. Run `wekan --profile {profile} auth login` or `wekan --profile {profile} auth register` with `--username <USERNAME>` or `--email <EMAIL>`."
        ),
        StableExitCode::Server,
    )
}

pub(crate) struct AuthenticatedContext {
    client: WekanClient,
    profile: String,
    server: String,
    credential_target: CredentialTarget,
    record: CredentialRecord,
    token_expires: String,
}

impl AuthenticatedContext {
    pub(crate) fn load(
        client_factory: &WekanClientFactory,
        credential_store: &dyn CredentialStore,
    ) -> Result<Self, AppError> {
        let client = client_factory.create()?;
        let server = client.server().as_str().to_owned();
        let profile = client_factory
            .profile()
            .expect("authenticated commands require a named profile")
            .to_owned();
        let credential_target = credential_target(
            &profile,
            client_factory
                .profile_store_namespace()
                .expect("authenticated commands require a profile credential namespace"),
            server.clone(),
        );
        preflight_credentials(credential_store, &credential_target)?;
        let record = credential_store
            .load(&credential_target)
            .map_err(map_credential_load_error)?
            .ok_or_else(|| missing_credential(&profile))?;
        let token_expires = record.token_expires().format(&Rfc3339).map_err(|_| {
            AppError::new(
                ErrorCode::InternalError,
                "the validated credential expiry could not be formatted",
                StableExitCode::Internal,
            )
        })?;
        if record.token_expires() <= OffsetDateTime::now_utc() {
            return Err(AppError::new(
                ErrorCode::CredentialExpired,
                format!(
                    "The stored credential expired at {token_expires}. {}",
                    credential_recovery(&profile)
                ),
                StableExitCode::Server,
            )
            .with_details(ErrorDetails {
                token_expires: Some(token_expires),
                ..ErrorDetails::default()
            }));
        }
        Ok(Self {
            client,
            profile,
            server,
            credential_target,
            record,
            token_expires,
        })
    }

    /// Keep the selected credential unchanged from confirmation through deletion.
    pub(crate) fn guard_deletion<'a>(
        &self,
        credential_store: &'a dyn CredentialStore,
        operation: &str,
    ) -> Result<Box<dyn CredentialMutation + Send + 'a>, AppError> {
        let credential_mutation =
            lock_credential_mutation(credential_store, self.credential_target())?;
        let guarded_record = credential_mutation
            .load()
            .map_err(map_credential_load_error)?
            .ok_or_else(|| {
                AppError::new(
                    ErrorCode::CredentialNotFound,
                    "the credential used to prepare this request is no longer stored",
                    StableExitCode::Credential,
                )
            })?;
        if !guarded_record.matches(self.record()) {
            let message = format!(
                "the stored credential changed while preparing {operation}; no HTTP request was sent"
            );
            return Err(AppError::new(
                ErrorCode::CredentialStoreFailed,
                message,
                StableExitCode::Credential,
            )
            .with_credential_stored(true));
        }
        Ok(credential_mutation)
    }

    pub(crate) const fn client(&self) -> &WekanClient {
        &self.client
    }

    pub(crate) fn profile(&self) -> &str {
        &self.profile
    }

    pub(crate) fn server(&self) -> &str {
        &self.server
    }

    pub(crate) const fn credential_target(&self) -> &CredentialTarget {
        &self.credential_target
    }

    pub(crate) const fn record(&self) -> &CredentialRecord {
        &self.record
    }

    pub(crate) fn token_expires(&self) -> &str {
        &self.token_expires
    }
}
