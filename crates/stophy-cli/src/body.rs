use std::fs;

use clap::Args;
use serde_json::{Map, Value};

#[derive(Args)]
pub struct Extra {
    #[arg(
        long,
        value_name = "JSON",
        value_parser = object,
        help = "Any other API option, like '{\"timeout\":60000}'"
    )]
    options: Option<Map<String, Value>>,
    #[arg(long, help = "Keep nothing, at Stophy or on this disk")]
    zero_data_retention: bool,
}

impl Extra {
    pub fn with(self, fields: Value) -> Value {
        let mut body = self.options.unwrap_or_default();
        if self.zero_data_retention {
            body.insert("zero_data_retention".to_owned(), Value::Bool(true));
        }
        if let Value::Object(fields) = fields {
            body.extend(fields.into_iter().filter(|(_, value)| given(value)));
        }
        Value::Object(body)
    }
}

fn given(value: &Value) -> bool {
    !value.is_null() && value.as_array().is_none_or(|items| !items.is_empty())
}

pub fn private(body: &Value) -> bool {
    body["zero_data_retention"] == true
}

pub fn object(text: &str) -> Result<Map<String, Value>, String> {
    serde_json::from_str(text).map_err(|error| format!("this is not a JSON object: {error}"))
}

pub fn schema(text: &str) -> Result<Value, String> {
    let text = if text.trim_start().starts_with('{') {
        text.to_owned()
    } else {
        fs::read_to_string(text).map_err(|error| format!("could not read this file: {error}"))?
    };
    object(&text).map(Value::Object)
}
