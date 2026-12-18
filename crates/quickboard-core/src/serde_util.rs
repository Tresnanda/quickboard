//! Small serde helpers for patch types.

use serde::{Deserialize, Deserializer};

/// For `#[serde(default, deserialize_with = "double_option")]` on an
/// `Option<Option<T>>`: a missing key stays `None` (leave alone), an explicit
/// `null` becomes `Some(None)` (clear), a value becomes `Some(Some(v))`.
pub(crate) fn double_option<'de, T, D>(d: D) -> Result<Option<Option<T>>, D::Error>
where
    T: Deserialize<'de>,
    D: Deserializer<'de>,
{
    Option::<T>::deserialize(d).map(Some)
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;

    #[derive(Deserialize)]
    struct P {
        #[serde(default, deserialize_with = "super::double_option")]
        v: Option<Option<String>>,
    }

    #[test]
    fn missing_null_and_value_are_told_apart() {
        let p: P = serde_json::from_str("{}").unwrap();
        assert_eq!(p.v, None);
        let p: P = serde_json::from_str(r#"{"v":null}"#).unwrap();
        assert_eq!(p.v, Some(None));
        let p: P = serde_json::from_str(r#"{"v":"x"}"#).unwrap();
        assert_eq!(p.v, Some(Some("x".into())));
    }
}
