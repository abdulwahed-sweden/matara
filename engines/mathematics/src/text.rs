//! Bilingual (Swedish/Arabic) student-facing text.

use matara_core::value::Value;

/// Text shown to students, in Swedish and Arabic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Text {
    pub sv: String,
    pub ar: String,
}

/// Creates bilingual text.
pub fn t(sv: impl Into<String>, ar: impl Into<String>) -> Text {
    Text {
        sv: sv.into(),
        ar: ar.into(),
    }
}

/// Text that reads the same in both languages, such as `3/4`.
pub fn same(text: impl Into<String>) -> Text {
    let text = text.into();
    Text {
        sv: text.clone(),
        ar: text,
    }
}

impl Text {
    pub fn value(&self) -> Value {
        Value::object([
            ("sv", Value::from(self.sv.as_str())),
            ("ar", Value::from(self.ar.as_str())),
        ])
    }
}

impl From<&Text> for Value {
    fn from(text: &Text) -> Self {
        text.value()
    }
}

impl From<Text> for Value {
    fn from(text: Text) -> Self {
        text.value()
    }
}
