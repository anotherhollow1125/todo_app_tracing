#[nutype::nutype(validate(not_empty), derive(Debug, Clone, Deref))]
pub struct NonEmptyString(String);

impl serde::Serialize for NonEmptyString {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self)
    }
}
