use serde::{Deserialize, Serialize};

/// Wekan's opaque decimal document revision. Never convert this to a JSON number.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(try_from = "String")]
pub struct Revision(String);

impl TryFrom<String> for Revision {
    type Error = &'static str;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        if !(1..=78).contains(&value.len())
            || value.starts_with('0')
            || !value.bytes().all(|b| b.is_ascii_digit())
        {
            return Err(
                "expected an unquoted Wekan revision (1 to 78 decimal digits, no leading zero)",
            );
        }
        Ok(Self(value))
    }
}

impl std::str::FromStr for Revision {
    type Err = &'static str;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        value.to_owned().try_into()
    }
}

impl Revision {
    pub(crate) fn if_match(&self) -> String {
        format!("\"{}\"", self.0)
    }
}
