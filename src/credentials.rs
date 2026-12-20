mod keyring;
mod prompt;
mod source;
mod stdin;

use std::io::{self, IsTerminal};

use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

pub use keyring::KeyringCredentialStore;
pub use source::{SecretInputFuture, SecretSource};

const PASSWORD_STDIN_GUIDANCE: &str = "pass --password-stdin to read the password from stdin";
const TWO_FACTOR_STDIN_GUIDANCE: &str = "replace --code with --password-stdin --code-stdin to read the password and two-factor code from stdin";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LoginSecretMode {
    PromptPassword,
    PromptPasswordAndCode,
    StdinPassword,
    RawStdinPassword,
    StdinPasswordAndCode,
}

#[derive(Debug)]
pub struct LoginSecrets {
    password: SecretString,
    code: Option<SecretString>,
}

impl LoginSecrets {
    pub fn new(password: SecretString, code: Option<SecretString>) -> Self {
        Self { password, code }
    }

    pub fn into_parts(self) -> (SecretString, Option<SecretString>) {
        (self.password, self.code)
    }
}

pub trait SecretInputProvider: Send + Sync {
    /// Read a bounded UTF-8 storage credential, removing one final LF or CRLF.
    fn read_storage_secret(&self, _source: SecretSource, _limit: usize) -> SecretInputFuture<'_> {
        Box::pin(async {
            Err(crate::error::AppError::invalid_input(
                "storage credential input is unavailable",
            ))
        })
    }

    /// Read exact UTF-8 bytes through EOF, including line endings and empty input.
    fn read_raw_secret(&self) -> Result<SecretString, crate::error::AppError> {
        Err(crate::error::AppError::invalid_input(
            "raw secret input is unavailable",
        ))
    }
    fn read_new_account_password(
        &self,
        from_stdin: bool,
    ) -> Result<SecretString, crate::error::AppError>;

    fn read_login_secrets(
        &self,
        mode: LoginSecretMode,
    ) -> Result<LoginSecrets, crate::error::AppError>;
}

/// Read through EOF and remove exactly one final LF or CRLF for tokens and signing secrets.
pub(crate) fn read_nonempty_secret(
    input: &dyn SecretInputProvider,
    empty_message: &'static str,
) -> Result<SecretString, crate::error::AppError> {
    let raw = input.read_raw_secret()?;
    let value = raw.expose_secret();
    let secret = match value
        .strip_suffix("\r\n")
        .or_else(|| value.strip_suffix('\n'))
    {
        Some(text) => SecretString::from(text.to_owned()),
        None => raw,
    };
    if secret.expose_secret().is_empty() {
        return Err(crate::error::AppError::invalid_input(empty_message));
    }
    Ok(secret)
}

#[derive(Clone, Copy, Debug, Default)]
pub struct SystemSecretInputProvider;

impl SecretInputProvider for SystemSecretInputProvider {
    fn read_storage_secret(&self, source: SecretSource, limit: usize) -> SecretInputFuture<'_> {
        Box::pin(source::read_storage_secret(source, limit))
    }

    fn read_raw_secret(&self) -> Result<SecretString, crate::error::AppError> {
        stdin::read_raw_secret(io::stdin().lock())
    }
    fn read_new_account_password(
        &self,
        from_stdin: bool,
    ) -> Result<SecretString, crate::error::AppError> {
        if from_stdin {
            return stdin::read_password_line(io::stdin().lock());
        }
        require_terminal(PASSWORD_STDIN_GUIDANCE)?;

        prompt::read_confirmed_password()
    }

    fn read_login_secrets(
        &self,
        mode: LoginSecretMode,
    ) -> Result<LoginSecrets, crate::error::AppError> {
        match mode {
            LoginSecretMode::RawStdinPassword => self
                .read_raw_secret()
                .map(|password| LoginSecrets::new(password, None)),
            LoginSecretMode::PromptPassword => {
                require_terminal(PASSWORD_STDIN_GUIDANCE)?;
                let password = prompt::read_password()?;
                Ok(LoginSecrets::new(password, None))
            }
            LoginSecretMode::PromptPasswordAndCode => {
                require_terminal(TWO_FACTOR_STDIN_GUIDANCE)?;
                let password = prompt::read_password()?;
                let code = prompt::read_code()?;
                Ok(LoginSecrets::new(password, Some(code)))
            }
            LoginSecretMode::StdinPassword | LoginSecretMode::StdinPasswordAndCode => {
                let mut input = io::stdin().lock();
                let password = stdin::read_password_line(&mut input)?;
                let code = if mode == LoginSecretMode::StdinPasswordAndCode {
                    Some(stdin::read_code_line(&mut input)?)
                } else {
                    None
                };
                Ok(LoginSecrets::new(password, code))
            }
        }
    }
}

fn require_terminal(guidance: &str) -> Result<(), crate::error::AppError> {
    if io::stdin().is_terminal() {
        Ok(())
    } else {
        Err(crate::error::AppError::invalid_input(format!(
            "standard input is not a terminal; {guidance}"
        )))
    }
}

fn validate_password(
    password: String,
    confirmation: Option<String>,
) -> Result<SecretString, crate::error::AppError> {
    if password.is_empty() {
        return Err(crate::error::AppError::invalid_input(
            "password must not be empty",
        ));
    }
    if confirmation.is_some_and(|confirmation| password != confirmation) {
        return Err(crate::error::AppError::invalid_input(
            "password and confirmation do not match",
        ));
    }
    Ok(SecretString::from(password))
}

fn validate_code(code: String) -> Result<SecretString, crate::error::AppError> {
    if code.is_empty() {
        return Err(crate::error::AppError::invalid_input(
            "two-factor code must not be empty",
        ));
    }
    Ok(SecretString::from(code))
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CredentialTarget {
    account: String,
    server_url: String,
}

impl CredentialTarget {
    pub fn profile_in_store(name: &str, store_namespace: &str, server_url: String) -> Self {
        Self {
            account: format!("profile:{store_namespace}:{name}"),
            server_url,
        }
    }

    pub fn account(&self) -> &str {
        &self.account
    }

    pub fn server_url(&self) -> &str {
        &self.server_url
    }

    pub(crate) fn server_lock_key(&self) -> String {
        format!("server:{}", self.server_url)
    }

    pub(crate) fn account_lock_key(&self) -> &str {
        &self.account
    }
}

pub trait CredentialStore: Send + Sync {
    fn check_available(&self, target: &CredentialTarget) -> Result<(), CredentialError>;
    /// Checks whether any native-vault entry exists without decoding it.
    fn exists(&self, target: &CredentialTarget) -> Result<bool, CredentialError>;
    fn load(&self, target: &CredentialTarget) -> Result<Option<CredentialRecord>, CredentialError>;
    fn create(
        &self,
        target: &CredentialTarget,
        record: &CredentialRecord,
    ) -> Result<CredentialCreateOutcome, CredentialError>;
    fn delete(&self, target: &CredentialTarget) -> Result<bool, CredentialError>;
    /// Deletes only the expected record. Implementations must serialize this
    /// comparison and deletion with credential saves for the same account.
    fn delete_if_matches(
        &self,
        target: &CredentialTarget,
        expected: &CredentialRecord,
    ) -> Result<CredentialDeleteOutcome, CredentialError>;

    fn lock_mutation(
        &self,
        target: &CredentialTarget,
    ) -> Result<Box<dyn CredentialMutation + Send + '_>, CredentialError> {
        Ok(Box::new(UnlockedCredentialMutation {
            store: self,
            target: target.clone(),
        }))
    }
}

pub trait CredentialMutation: Send {
    fn exists(&self) -> Result<bool, CredentialError>;
    fn load(&self) -> Result<Option<CredentialRecord>, CredentialError>;
    fn create(&self, record: &CredentialRecord)
    -> Result<CredentialCreateOutcome, CredentialError>;
    fn delete(&self) -> Result<bool, CredentialError>;
    fn delete_if_matches(
        &self,
        expected: &CredentialRecord,
    ) -> Result<CredentialDeleteOutcome, CredentialError>;
}

struct UnlockedCredentialMutation<'a, S: CredentialStore + ?Sized> {
    store: &'a S,
    target: CredentialTarget,
}

impl<S: CredentialStore + ?Sized> CredentialMutation for UnlockedCredentialMutation<'_, S> {
    fn exists(&self) -> Result<bool, CredentialError> {
        self.store.exists(&self.target)
    }

    fn load(&self) -> Result<Option<CredentialRecord>, CredentialError> {
        self.store.load(&self.target)
    }

    fn create(
        &self,
        record: &CredentialRecord,
    ) -> Result<CredentialCreateOutcome, CredentialError> {
        self.store.create(&self.target, record)
    }

    fn delete(&self) -> Result<bool, CredentialError> {
        self.store.delete(&self.target)
    }

    fn delete_if_matches(
        &self,
        expected: &CredentialRecord,
    ) -> Result<CredentialDeleteOutcome, CredentialError> {
        self.store.delete_if_matches(&self.target, expected)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CredentialCreateOutcome {
    Created,
    AlreadyExists,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CredentialDeleteOutcome {
    Removed,
    Absent,
    Mismatch,
}

#[derive(Clone, Debug)]
pub struct CredentialRecord {
    server_url: String,
    user_id: String,
    token: SecretString,
    token_expires: OffsetDateTime,
}

impl CredentialRecord {
    pub fn new(
        server_url: String,
        user_id: String,
        token: SecretString,
        token_expires: OffsetDateTime,
    ) -> Self {
        Self {
            server_url,
            user_id,
            token,
            token_expires,
        }
    }

    pub fn server_url(&self) -> &str {
        &self.server_url
    }

    pub fn user_id(&self) -> &str {
        &self.user_id
    }

    pub fn token(&self) -> &SecretString {
        &self.token
    }

    pub const fn token_expires(&self) -> OffsetDateTime {
        self.token_expires
    }

    pub fn matches(&self, other: &Self) -> bool {
        self.server_url == other.server_url
            && self.user_id == other.user_id
            && self.token.expose_secret() == other.token.expose_secret()
            && self.token_expires == other.token_expires
    }

    fn decode(expected_server_url: &str, encoded: &[u8]) -> Result<Self, CredentialError> {
        let stored: StoredCredentialOwned =
            serde_json::from_slice(encoded).map_err(CredentialError::Deserialize)?;
        if stored.version != 1 {
            return Err(CredentialError::UnsupportedVersion(stored.version));
        }
        if stored.server_url != expected_server_url {
            return Err(CredentialError::InvalidRecord(
                "the stored server URL did not match the selected credential target",
            ));
        }
        if stored.user_id.is_empty() {
            return Err(CredentialError::InvalidRecord(
                "the stored user id was empty",
            ));
        }
        if stored.token.is_empty() {
            return Err(CredentialError::InvalidRecord(
                "the stored login token was empty",
            ));
        }
        let token_expires = OffsetDateTime::parse(&stored.token_expires, &Rfc3339)
            .map_err(CredentialError::TimestampParse)?;

        Ok(Self::new(
            stored.server_url,
            stored.user_id,
            SecretString::from(stored.token),
            token_expires,
        ))
    }

    fn encode(&self) -> Result<Vec<u8>, CredentialError> {
        let token_expires = self
            .token_expires
            .format(&Rfc3339)
            .map_err(CredentialError::Timestamp)?;
        let stored = StoredCredential {
            version: 1,
            server_url: &self.server_url,
            user_id: &self.user_id,
            token: self.token.expose_secret(),
            token_expires: &token_expires,
        };
        serde_json::to_vec(&stored).map_err(CredentialError::Serialize)
    }
}

#[derive(Serialize)]
struct StoredCredential<'a> {
    version: u8,
    server_url: &'a str,
    user_id: &'a str,
    token: &'a str,
    token_expires: &'a str,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StoredCredentialOwned {
    version: u8,
    server_url: String,
    user_id: String,
    token: String,
    token_expires: String,
}

#[derive(Debug, Error)]
pub enum CredentialError {
    #[error("the operating-system credential store is unavailable: {0}")]
    Unavailable(String),
    #[error("the credential could not be stored: {0}")]
    Store(String),
    #[error("the credential could not be loaded: {0}")]
    Load(String),
    #[error("the credential could not be deleted: {0}")]
    Delete(String),
    #[error("the credential mutation could not be synchronized: {0}")]
    Lock(String),
    #[error("the credential record could not be serialized")]
    Serialize(#[source] serde_json::Error),
    #[error("the credential record could not be decoded")]
    Deserialize(#[source] serde_json::Error),
    #[error("credential record version {0} is not supported")]
    UnsupportedVersion(u8),
    #[error("the credential record is invalid: {0}")]
    InvalidRecord(&'static str),
    #[error("the credential expiry could not be formatted")]
    Timestamp(#[source] time::error::Format),
    #[error("the stored credential expiry is not RFC 3339")]
    TimestampParse(#[source] time::error::Parse),
}

#[cfg(test)]
mod tests {
    use secrecy::{ExposeSecret, SecretString};
    use time::{OffsetDateTime, format_description::well_known::Rfc3339};

    use super::{
        CredentialError, CredentialRecord, CredentialTarget, PASSWORD_STDIN_GUIDANCE,
        TWO_FACTOR_STDIN_GUIDANCE, validate_password,
    };

    #[test]
    fn namespaced_profile_targets_are_isolated_but_share_a_server_transaction_key() {
        let server = "https://wekan.example/".to_owned();
        let first = CredentialTarget::profile_in_store("work", "store-one", server.clone());
        let second = CredentialTarget::profile_in_store("work", "store-two", server);

        assert_eq!(first.account(), "profile:store-one:work");
        assert_eq!(second.account(), "profile:store-two:work");
        assert_ne!(first.account(), second.account());
        assert_eq!(first.server_lock_key(), second.server_lock_key());
        assert_ne!(first.account_lock_key(), second.account_lock_key());
    }

    #[test]
    fn interactive_confirmation_must_match() {
        let error = validate_password("first".to_owned(), Some("second".to_owned()))
            .expect_err("mismatched confirmation must fail");
        assert_eq!(error.message(), "password and confirmation do not match");
    }

    #[test]
    fn login_password_does_not_require_confirmation() {
        assert!(validate_password("password".to_owned(), None).is_ok());
    }

    #[test]
    fn non_terminal_guidance_distinguishes_two_factor_login() {
        assert_eq!(
            PASSWORD_STDIN_GUIDANCE,
            "pass --password-stdin to read the password from stdin"
        );
        assert_eq!(
            TWO_FACTOR_STDIN_GUIDANCE,
            "replace --code with --password-stdin --code-stdin to read the password and two-factor code from stdin"
        );
    }

    #[test]
    fn encodes_a_version_1_credential_record() {
        let expiry = OffsetDateTime::parse("2030-01-02T03:04:05Z", &Rfc3339).unwrap();
        let record = CredentialRecord::new(
            "https://wekan.example/".to_owned(),
            "user-1".to_owned(),
            SecretString::from("server-token".to_owned()),
            expiry,
        );

        let value: serde_json::Value = serde_json::from_slice(&record.encode().unwrap()).unwrap();
        assert_eq!(value["version"], 1);
        assert_eq!(value["server_url"], "https://wekan.example/");
        assert_eq!(value["user_id"], "user-1");
        assert_eq!(value["token"], "server-token");
        assert_eq!(value["token_expires"], "2030-01-02T03:04:05Z");
        assert!(!format!("{record:?}").contains("server-token"));
    }

    #[test]
    fn decodes_and_validates_a_version_1_credential_record() {
        let encoded = serde_json::to_vec(&serde_json::json!({
            "version": 1,
            "server_url": "https://wekan.example/",
            "user_id": "user-1",
            "token": "server-token",
            "token_expires": "2030-01-02T03:04:05Z"
        }))
        .unwrap();

        let record = CredentialRecord::decode("https://wekan.example/", &encoded).unwrap();

        assert_eq!(record.server_url(), "https://wekan.example/");
        assert_eq!(record.user_id(), "user-1");
        assert_eq!(record.token().expose_secret(), "server-token");
        assert_eq!(
            record.token_expires().format(&Rfc3339).unwrap(),
            "2030-01-02T03:04:05Z"
        );
    }

    #[test]
    fn rejects_malformed_and_non_version_1_credential_records() {
        assert!(matches!(
            CredentialRecord::decode("https://wekan.example/", b"not json"),
            Err(CredentialError::Deserialize(_))
        ));

        let unsupported = serde_json::to_vec(&serde_json::json!({
            "version": 0,
            "server_url": "https://wekan.example/",
            "user_id": "user-1",
            "token": "server-token",
            "token_expires": "2030-01-02T03:04:05Z"
        }))
        .unwrap();
        assert!(matches!(
            CredentialRecord::decode("https://wekan.example/", &unsupported),
            Err(CredentialError::UnsupportedVersion(0))
        ));
    }

    #[test]
    fn rejects_inconsistent_or_incomplete_credential_records() {
        fn encoded(overrides: serde_json::Value) -> Vec<u8> {
            let mut value = serde_json::json!({
                "version": 1,
                "server_url": "https://wekan.example/",
                "user_id": "user-1",
                "token": "server-token",
                "token_expires": "2030-01-02T03:04:05Z"
            });
            for (key, value_override) in overrides.as_object().unwrap() {
                value[key] = value_override.clone();
            }
            serde_json::to_vec(&value).unwrap()
        }

        for invalid in [
            encoded(serde_json::json!({"user_id": ""})),
            encoded(serde_json::json!({"token": ""})),
            encoded(serde_json::json!({"token_expires": "not-a-time"})),
        ] {
            assert!(CredentialRecord::decode("https://wekan.example/", &invalid).is_err());
        }

        let mismatched = encoded(serde_json::json!({}));
        assert!(matches!(
            CredentialRecord::decode("https://other.example/", &mismatched),
            Err(CredentialError::InvalidRecord(_))
        ));
    }
}
