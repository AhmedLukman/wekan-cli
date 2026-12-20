//! Validate numeric custom-field properties separately from the fixed fields.
#![allow(dead_code)]
use super::external_documents::*;
use crate::client::decoding::Object;
use serde::{Deserialize, Deserializer, de::DeserializeOwned};
use serde_json::{Map, Value};

pub(super) type NativeOpenprojectExportEmbeddedElementsItem =
    ProjectRecord<NativeOpenprojectExportEmbeddedElementsItemFixed, OpenProjectValue>;
pub(super) type OpenProjectLinks =
    ProjectRecord<NativeOpenprojectExportEmbeddedElementsItemFixedLinks, OpenProjectSelection>;
pub(super) type NativeJiraExportIssuesItemFields =
    ProjectRecord<NativeJiraExportIssuesItemFieldsFixed, JiraValue>;

#[derive(Deserialize)]
#[serde(untagged)]
pub(super) enum JiraValue {
    Value(AttributeValue),
    Cascade(Object<JiraCascade>),
    Sprints(Vec<Object<JiraSprint>>),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct JiraCascade {
    value: String,
    #[serde(default, deserialize_with = "super::validation::optional")]
    child: Option<Object<JiraCascadeChild>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct JiraCascadeChild {
    value: String,
}

#[derive(Deserialize)]
#[serde(untagged)]
pub(super) enum OpenProjectValue {
    Value(AttributeValue),
    Formattable(Object<NativeOpenprojectExportEmbeddedVersionsItemDescription>),
}

impl ProjectField for JiraValue {
    fn matches(key: &str) -> bool {
        key.strip_prefix("customfield_")
            .is_some_and(|id| !id.is_empty() && id.bytes().all(|c| c.is_ascii_digit()))
    }
}

fn openproject_field(key: &str) -> bool {
    key.strip_prefix("customField")
        .or_else(|| key.strip_prefix("customComment"))
        .is_some_and(|id| {
            !id.is_empty() && !id.starts_with('0') && id.bytes().all(|c| c.is_ascii_digit())
        })
}

impl ProjectField for OpenProjectValue {
    fn matches(key: &str) -> bool {
        openproject_field(key)
    }
}

impl ProjectField for OpenProjectSelection {
    fn matches(key: &str) -> bool {
        openproject_field(key)
    }
}

#[derive(Deserialize, Eq, PartialEq, Ord, PartialOrd)]
#[serde(try_from = "String")]
pub(super) struct OpenProjectFieldName(String);

impl TryFrom<String> for OpenProjectFieldName {
    type Error = &'static str;
    fn try_from(key: String) -> Result<Self, Self::Error> {
        if openproject_field(&key) {
            Ok(Self(key))
        } else {
            Err("invalid OpenProject custom field name")
        }
    }
}

trait ProjectField: DeserializeOwned {
    fn matches(key: &str) -> bool;
}

// Only keys in the formatter's custom-field namespace can bypass the fixed
// DTO. Check every dynamic value before discarding it during file validation.
pub(super) struct ProjectRecord<F, C>(std::marker::PhantomData<(F, C)>);
impl<'de, F: DeserializeOwned, C: ProjectField> Deserialize<'de> for ProjectRecord<F, C> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let properties = Map::<String, Value>::deserialize(d)?;
        let mut fixed = Map::new();
        for (key, value) in properties {
            if C::matches(&key) {
                serde_json::from_value::<C>(value).map_err(serde::de::Error::custom)?;
            } else {
                fixed.insert(key, value);
            }
        }
        serde_json::from_value::<F>(Value::Object(fixed)).map_err(serde::de::Error::custom)?;
        Ok(Self(std::marker::PhantomData))
    }
}
